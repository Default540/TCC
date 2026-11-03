use chrono::Utc;
use uuid::Uuid;

use crate::{
    AppState,
    database::repository::*,
    domain::{
        models::{
            client_abort_model::Abort,
            client_model::{Client as ClientModel, ClientStatus},
            client_subscription_model::Subscription as SubscriptionModel,
        },
        payloads::{
            dtos::{
                client_dto::Client as ClientDto,
                client_subscription_dto::Subscription as SubscriptionDto,
            },
            req,
        },
        services::{
            error::ServiceError,
            shared::{run_blocking, validation_error},
        },
    },
    generate_quantum_password, is_password_match, quantum_encrypt,
    utils::{
        cripto::{generate_quantum_keys, process_external_keys},
        jwt::generate_jwt_token,
        mail,
    },
};

/*
    Paths
*/

pub async fn register(
    payload: req::ClientRegisterRequest,
    state: AppState,
) -> Result<String, ServiceError> {
    validation_error(&payload)?;

    let existing_cnpj =
        client_repository::find_by_cnpj(state.cache.clone(), &state.connection, &payload.cnpj)
            .await?;

    if existing_cnpj.is_some() {
        return Err(ServiceError::duplicate_registration());
    }

    let existing_email =
        client_repository::find_by_email(state.cache.clone(), &state.connection, &payload.email)
            .await?;

    if existing_email.is_some() {
        return Err(ServiceError::duplicate_registration());
    }
    let (public_key, secret_key) = generate_quantum_keys()?;

    let encrypted_password =
        run_blocking(move || generate_quantum_password!(payload.password)).await??;

    let secret_key_bytes = secret_key.into_vec();
    let encrypted_secret_key = quantum_encrypt!(secret_key_bytes)?;

    let client_id = Uuid::new_v4().to_string();

    let mut client: ClientModel = ClientModel {
        id: client_id.clone(),
        cnpj: payload.cnpj,
        name: payload.name,
        password: encrypted_password,
        email: payload.email,
        public_key: public_key.into_vec(),
        secret_key: encrypted_secret_key,
        status: ClientStatus::DISABLED,
        created_at: Utc::now(),
    };

    client
        .normalize()
        .map_err(|_| ServiceError::BusinessRule("Dados inválidos".to_string()))?;

    client_repository::save(state.cache.clone(), &state.connection, client.clone()).await?;

    let active_token = Uuid::new_v4().to_string();

    client_repository::save_active_token(state.cache, &active_token, &client_id).await?;

    if let Err(e) = mail::send_mail(
        client.email.clone(),
        "Ative sua conta".to_string(),
        mail::activation_body(mail::activation_link(active_token)),
    )
    .await
    {
        tracing::error!(
            client_id = %client_id,
            error = ?e,
            "Falha ao enviar e-mail de ativação — conta criada mesmo assim"
        );
    }

    Ok("Cliente criado com sucesso".to_string())
}

pub async fn login(
    payload: req::LoginRequest,
    state: AppState,
) -> Result<(ClientDto, String, Option<String>, Option<SubscriptionDto>), ServiceError> {
    validation_error(&payload)?;

    let mut client: ClientModel = match (&payload.cnpj, &payload.email) {
        (Some(cnpj), _) => {
            client_repository::find_by_cnpj(state.cache.clone(), &state.connection, &cnpj)
                .await?
                .ok_or(ServiceError::invalid_credentials())?
                .into()
        }
        (None, Some(email)) => {
            client_repository::find_by_email(state.cache.clone(), &state.connection, &email)
                .await?
                .ok_or(ServiceError::invalid_credentials())?
                .into()
        }
        (None, None) => {
            return Err(ServiceError::BusinessRule(
                "CNPJ ou e-mail devem ser fornecidos".to_string(),
            ));
        }
    };

    let password_is_valid = run_blocking({
        let password = payload.password.clone();
        let stored = client.password.clone();
        move || is_password_match!(&password, &stored)
    })
    .await?;

    if !password_is_valid {
        return Err(ServiceError::invalid_credentials());
    }

    if let Some(abort) = client_repository::find_last_abort(&state.connection, &client.id)
        .await?
        .map(Into::<Abort>::into)
    {
        if abort.closed_at.is_none() {
            client_repository::close_last_abort(state.cache.clone(), &state.connection, &client.id)
                .await?;

            subscription_repository::update_expires_at_by_client_id(
                &state.connection,
                &client.id,
                Utc::now(),
            )
            .await?;
        }
    }

    generate_client_session(&mut client, state).await
}

pub async fn resend_mail(client_id: String, state: AppState) -> Result<String, ServiceError> {
    let client: ClientModel =
        client_repository::find(state.cache.clone(), &state.connection, &client_id)
            .await?
            .ok_or(ServiceError::invalid_credentials())?
            .into();

    if client.status == ClientStatus::ACTIVE {
        return Err(ServiceError::BusinessRule(
            "Cliente já esta ativado".to_string(),
        ));
    }

    let active_token =
        match client_repository::find_activation_token(state.cache.clone(), &client_id)
            .await?
        {
            Some(token) => token,
            None => {
                let token = Uuid::new_v4().to_string();

                client_repository::save_active_token(state.cache, &token, &client_id).await?;

                token
            }
        };

    mail::send_mail(
        client.email,
        "Ative sua conta".to_string(),
        mail::activation_body(mail::activation_link(active_token)),
    )
    .await?;

    Ok("Email reenviado".to_string())
}

pub async fn send_reset_password(
    payload: req::ResetMailPasswordRequest,
    state: AppState,
) -> Result<String, ServiceError> {
    validation_error(&payload)?;

    let client: Option<ClientModel> = client_repository::find_by_email(state.cache.clone(), &state.connection, &payload.email)
        .await?
        .map(Into::into);

    if let Some(client) = client {

        if client.status == ClientStatus::ACTIVE {

            let reset_token = Uuid::new_v4().to_string();

            client_repository::save_reset_token(state.cache.clone(), &reset_token, &client.id).await?;

            if let Err(e) = mail::send_mail(
                client.email.clone(),
                "Redefinição de senha".to_string(),
                mail::reset_password_body(reset_token),
            )
            .await
            {
                tracing::error!(
                    client_id = %client.id,
                    error = ?e,
                    "Falha ao enviar e-mail de redefinição de senha"
                );
            }

        }
        
    }

    Ok("O e-mail de redefinição de senha foi enviado.".to_string())
}

pub async fn reset_password(
    payload: req::ResetPasswordRequest,
    state: AppState,
) -> Result<String, ServiceError> {
    validation_error(&payload)?;

    let client_id =
        client_repository::find_id_and_consume_reset_token(state.cache.clone(), &payload.token)
            .await?
            .ok_or(ServiceError::invalid_credentials())?;

    let mut client: ClientModel =
        client_repository::find(state.cache.clone(), &state.connection, &client_id)
            .await?
            .ok_or(ServiceError::BusinessRule(
                "Cliente não encontrado".to_string(),
            ))?
            .into();

    let encrypted =
        run_blocking(move || generate_quantum_password!(payload.new_password)).await??;

    client.password = encrypted;

    client_repository::update(state.cache, &state.connection, &client).await?;

    Ok(format!("Senha redefinida com sucesso"))
}

pub async fn refresh(
    payload: req::RefreshRequest,
    state: AppState,
) -> Result<(ClientDto, String, Option<String>, Option<SubscriptionDto>), ServiceError> {
    validation_error(&payload)?;

    let mut client: ClientModel =
        client_repository::find_by_cnpj(state.cache.clone(), &state.connection, &payload.cnpj)
            .await?
            .ok_or_else(|| ServiceError::invalid_credentials())?
            .into();

    if client.status == ClientStatus::DISABLED {
        return Err(ServiceError::unauthorized_access());
    }

    let stored_client_id = client_repository::find_id_and_consume_refresh_token(
        state.cache.clone(),
        &client.id,
        &payload.refresh_token,
    )
    .await?;

    match stored_client_id {
        Some(stored_id) if stored_id == client.id => {
            generate_client_session(&mut client, state).await
        }
        Some(_) => Err(ServiceError::unauthorized_access()),
        None => Err(ServiceError::invalid_credentials()),
    }
}

pub async fn abort(client_id: String, state: AppState) -> Result<String, ServiceError> {
    if let Some(abort) = client_repository::find_last_abort(&state.connection, &client_id)
        .await?
        .map(Into::<Abort>::into)
    {
        if abort.closed_at.is_none() {
            return Ok("Abort já realizado".to_string());
        }
    }

    client_repository::remove_sessions(state.cache.clone(), &client_id).await?;
    client_repository::save_block_time(state.cache.clone(), &client_id).await?;
    client_repository::save_abort(&state.connection, &client_id).await?;

    Ok("Abort realizado com sucesso!".to_string())
}

pub async fn active(
    params: req::ActivateQueryRequest,
    state: AppState,
) -> Result<String, ServiceError> {
    let client_id =
        client_repository::find_id_and_consume_activation_token(state.cache.clone(), &params.token)
            .await?
            .ok_or(ServiceError::invalid_credentials())?;

    let mut client: ClientModel =
        client_repository::find(state.cache.clone(), &state.connection, &client_id)
            .await?
            .ok_or(ServiceError::BusinessRule(
                "Cliente não encontrado".to_string(),
            ))?
            .into();

    client.status = ClientStatus::ACTIVE;

    client_repository::update(state.cache, &state.connection, &client).await?;

    Ok("Cliente ativado com sucesso.".to_string())
}

pub async fn update(
    client_id: String,
    payload: req::UpdateRequest,
    state: AppState,
) -> Result<(ClientDto, String, Option<String>, Option<SubscriptionDto>), ServiceError> {
    validation_error(&payload)?;

    let mut client: ClientModel =
        client_repository::find(state.cache.clone(), &state.connection, &client_id)
            .await?
            .ok_or(ServiceError::invalid_credentials())?
            .into();

    let client_password = client.password.clone();

    if !run_blocking(move || is_password_match!(&payload.password, &client_password)).await? {
        return Err(ServiceError::invalid_credentials());
    }

    client.name = payload.name.unwrap_or_else(|| client.name.clone());

    if let Some(new_pass) = payload.new_password {
        let encrypted = run_blocking(move || generate_quantum_password!(new_pass)).await??;
        client.password = encrypted;
    }

    if let Some((p, s)) = payload.keys {
        let (public_key, secret_key) = process_external_keys(&p, &s)?;

        client.public_key = public_key;
        client.secret_key = secret_key;
    }

    client.normalize().map_err(|_| {
        ServiceError::InvalidCredentials("Dados de atualização inválidos".to_string())
    })?;

    client_repository::update(state.cache.clone(), &state.connection, &client).await?;

    generate_client_session(&mut client, state).await
}

pub async fn delete(client_id: String, state: AppState) -> Result<String, ServiceError> {
    let client: ClientModel =
        client_repository::find(state.cache.clone(), &state.connection, &client_id)
            .await?
            .ok_or(ServiceError::invalid_credentials())?
            .into();

    client_repository::remove(state.cache, &state.connection, &client.id).await?;

    Ok("Cliente deletado".to_string())
}

/*
    Aux Functions
*/

async fn generate_client_session(
    client: &mut ClientModel,
    state: AppState,
) -> Result<(ClientDto, String, Option<String>, Option<SubscriptionDto>), ServiceError> {
    let client_dto = ClientDto {
        cnpj: client.cnpj.clone(),
        name: client.name.clone(),
        status: client.status.clone(),
    };

    let jwt_token = generate_jwt_token(client.id.clone())
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    let subscription =
        subscription_repository::find_only_active_by_client_id(&state.connection, &client.id)
            .await?
            .map(|entity| {
                let sig: SubscriptionModel = entity.into();
                sig
            });

    if client.status == ClientStatus::DISABLED || subscription.is_none() {
        return Ok((client_dto, jwt_token, None, None));
    }

    let refresh_token = Uuid::new_v4().to_string();

    client_repository::save_refresh_token(state.cache, &client.id, &refresh_token).await?;

    let subscription_dto: Option<SubscriptionDto> = subscription.map(|sig| sig.into());

    Ok((client_dto, jwt_token, Some(refresh_token), subscription_dto))
}
