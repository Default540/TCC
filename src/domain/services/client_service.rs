use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    AppState, database::repository::*, domain::{
        dtos::{
            client_dto::Client as ClientDto, client_subscription_dto::Subscription as SubscriptionDto,
        }, models::{
            client_model::{Client as ClientModel, ClientStatus},
            client_subscription_abort_model::Abort,
            client_subscription_model::Subscription as SubscriptionModel,
        }, 
        payloads::req, 
        services::error::ServiceError,

    }, encrypt_quantum_password, is_password_match, quantum_encrypt, utils::{
        cripto::{generate_quantum_keys, hash_password, process_external_keys}, jwt::generate_jwt_token,
    },
};

/*
    Paths
*/

pub async fn register(
    payload: req::ClientRegisterRequest,
    state: AppState,
) -> Result<String, ServiceError> {

    payload.validate().map_err(|error| {
        let message = error
            .field_errors()
            .into_iter()
            .next()
            .and_then(|(_, errors)| errors.first())
            .and_then(|err| err.message.clone())
            .map(|msg| msg.to_string())
            .unwrap_or("Dados inválidos".to_string());

        ServiceError::BusinessRule(message)
    })?;

    let cnpj_clean: String = payload.cnpj.chars().filter(|c| c.is_ascii_digit()).collect();

    let (public_key, secret_key) = generate_quantum_keys()?;

    let password_hash = hash_password(&payload.password)?;

    let password = encrypt_quantum_password!(&password_hash)?;

    let secret_key_bytes = secret_key.into_vec();

    let encrypted_secret_key = quantum_encrypt!(secret_key_bytes)?;

    let public_key = public_key.into_vec();

    let client: ClientModel = ClientModel {
        id: Uuid::new_v4().to_string(),
        cnpj: cnpj_clean,
        name: payload.name,
        password,
        email: payload.email,
        public_key,
        secret_key: encrypted_secret_key,
        status: ClientStatus::DISABLED,
        created_at: Utc::now(),
    };

    client.validate().map_err(|_| {
        ServiceError::BusinessRule("Dados inválidos".to_string())
    })?;

    client_repository::save(state.cache.clone(), &state.connection, client.clone()).await?;

    Ok("Cliente criado com sucesso".to_string())
}

pub async fn login(
    payload: req::LoginRequest,
    state: AppState,
) -> Result<
    (
        ClientDto,
        String,
        Option<String>,
        Option<SubscriptionDto>,
    ),
    ServiceError,
> {
    payload.validate().map_err(|error| {
        let message = error
            .field_errors()
            .into_iter()
            .next()
            .and_then(|(_, errors)| errors.first())
            .and_then(|err| err.message.clone())
            .map(|msg| msg.to_string())
            .unwrap_or_else(|| "Dados inválidos".to_string());

        ServiceError::BusinessRule(message)
    })?;

    let mut client: ClientModel = match (&payload.cnpj, &payload.email) {
        (Some(cnpj), _) => {
            let cnpj_clean: String = cnpj.chars().filter(|c| c.is_ascii_digit()).collect();
            client_repository::find_by_cnpj(state.cache.clone(), &state.connection, &cnpj_clean)
                .await?
                .ok_or_else(|| ServiceError::invalid_credentials())?
                .into()
        },
        (None, Some(email)) => {
            client_repository::find_by_email(state.cache.clone(), &state.connection, email)
            .await?
            .ok_or_else(|| ServiceError::invalid_credentials())?
            .into()
        },
        (None, None) => return Err(ServiceError::BusinessRule("CNPJ ou e-mail devem ser fornecidos".to_string())),
    };

    
    if !is_password_match!(&payload.password, &client.password) {
        return Err(ServiceError::invalid_credentials());
    }

    if let Some(abort) = client_repository::find_last_abort(&state.connection, &client.id)
        .await?
        .map(Into::<Abort>::into)
    {
        if abort.closed_at.is_none() {
            client_repository::close_last_abort(
                state.cache.clone(),
                &state.connection,
                &client.id,
            )
            .await?;

            client_repository::update_subscription_expires_at(
                &state.connection,
                &client.id,
                Utc::now(),
            )
            .await?;
        }
    }

    generate_client_session(&mut client, state).await
}

pub async fn refresh(
    payload: req::RefreshRequest,
    state: AppState,
) -> Result<
    (
        ClientDto,
        String,
        Option<String>,
        Option<SubscriptionDto>,
    ),
    ServiceError,
> {
    payload.validate().map_err(|error| {
        let message = error
            .field_errors()
            .into_iter()
            .next()
            .and_then(|(_, errors)| errors.first())
            .and_then(|err| err.message.clone())
            .map(|msg| msg.to_string())
            .unwrap_or_else(|| "Dados inválidos".to_string());

        ServiceError::BusinessRule(message)
    })?;

    let cnpj_clean: String = payload.cnpj.chars().filter(|c| c.is_ascii_digit()).collect();

    let mut client: ClientModel = client_repository::find_by_cnpj(state.cache.clone(), &state.connection, &cnpj_clean,
    )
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
        Some(stored_id) if stored_id == client.id => generate_client_session(&mut client, state).await,
        Some(_) => Err(ServiceError::unauthorized_access()),
        None => Err(ServiceError::invalid_credentials()),
    }
}

pub async fn abort(
    client_id: String,
    state: AppState,
) -> Result<String, ServiceError> {

    client_repository::remove_sessions(state.cache.clone(), &client_id).await?;
    client_repository::save_block_time(state.cache, &client_id).await?;

    Ok("Abort realizado com sucesso!".to_string())
}

pub async fn active(
    client_id: String,
    state: AppState,
) -> Result<String, ServiceError> {
    let mut client: ClientModel = client_repository::find(
        state.cache.clone(),
        &state.connection,
        &client_id,
    )
    .await?
    .ok_or(ServiceError::BusinessRule("Cliente não encontrado".to_string()))?
    .into();

    client.status = ClientStatus::ACTIVE;

    client_repository::update(state.cache, &state.connection, &client)
        .await?;

    Ok("Cliente ativado com sucesso.".to_string())
}

pub async fn register_subscription(
    client_id: String,
    payload: req::SubscriptionRegisterRequest,
    state: AppState,
) -> Result<String, ServiceError> {
    payload.validate().map_err(|error| {
        let message = error
            .field_errors()
            .into_iter()
            .next()
            .and_then(|(_, errors)| errors.first())
            .and_then(|err| err.message.clone())
            .map(|msg| msg.to_string())
            .unwrap_or_else(|| "Dados inválidos".to_string());

        ServiceError::BusinessRule(message)
    })?;

    client_repository::find(state.cache.clone(), &state.connection, &client_id)
        .await?
        .ok_or(ServiceError::invalid_credentials())?;

    client_repository::find_subscription(&state.connection, &client_id)
        .await?
        .map_or(Ok(()), |_| {
            Err(ServiceError::BusinessRule("Cliete já possui assinatura".to_string()))
        })?;

    let subscription = SubscriptionModel {
        client_id,
        starts_at: payload.starts_at,
        expires_at: payload.expires_at,
    };

    client_repository::save_subscription(state.cache, &state.connection, subscription)
        .await?;

    Ok("Assinatura criada com sucesso!".to_string())
}

pub async fn extend_subscription(
    client_id: String,
    payload: req::ExtendSubscriptionRequest,
    state: AppState,
) -> Result<String, ServiceError> {
    payload.validate().map_err(|error| {
        let message = error
            .field_errors()
            .into_iter()
            .next()
            .and_then(|(_, errors)| errors.first())
            .and_then(|err| err.message.clone())
            .map(|msg| msg.to_string())
            .unwrap_or_else(|| "Dados inválidos".to_string());

        ServiceError::BusinessRule(message)
    })?;

    client_repository::find(state.cache.clone(), &state.connection, &client_id)
        .await?
        .ok_or(ServiceError::invalid_credentials())?;

    let mut subscription: SubscriptionModel =
        client_repository::find_subscription(&state.connection, &client_id)
            .await?
            .ok_or(ServiceError::InvalidCredentials("Inscrição não encontrada".to_string()))?
            .into();

    if subscription.expires_at >= payload.expires_at {
        return Err(ServiceError::InvalidCredentials("Data invalida".to_string()));
    }

    subscription.expires_at = payload.expires_at;

    client_repository::update_subscription_expires_at(
        &state.connection,
        &subscription.client_id,
        subscription.expires_at,
    )
    .await?;

    Ok("Assinatura extendida".to_string())
}

pub async fn update(
    client_id: String,
    payload: req::UpdateRequest,
    state: AppState,
) -> Result<
    (
        ClientDto,
        String,
        Option<String>,
        Option<SubscriptionDto>,
    ),
    ServiceError,
> {
    payload.validate().map_err(|error| {
        let message = error
            .field_errors()
            .into_iter()
            .next()
            .and_then(|(_, errors)| errors.first())
            .and_then(|err| err.message.clone())
            .map(|msg| msg.to_string())
            .unwrap_or_else(|| "Dados inválidos".to_string());

        ServiceError::BusinessRule(message)
    })?;

    let mut client: ClientModel = client_repository::find(
        state.cache.clone(),
        &state.connection,
        &client_id,
    )
    .await?
    .ok_or(ServiceError::invalid_credentials())?
    .into();

    if !is_password_match!(&payload.password, &client.password) {
        return Err(ServiceError::invalid_credentials());
    }

    client.name = payload.name.unwrap_or_else(|| client.name.clone());

    if let Some(new_pass) = payload.new_password {
        let password_hash = hash_password(&new_pass)?;
        client.password = encrypt_quantum_password!(&password_hash)?;
    }

    if let Some((p, s)) = payload.keys {

        let (public_key, secret_key) = process_external_keys(&p, &s)?;

        client.public_key = public_key;
        client.secret_key = secret_key;
    }

    client.validate().map_err(|_| {
        ServiceError::InvalidCredentials("Dados de atualização inválidos".to_string())
    })?;

    client_repository::update(state.cache.clone(), &state.connection, &client)
        .await?;

    generate_client_session(&mut client, state).await
}

pub async fn delete(
    client_id: String,
    state: AppState,
) -> Result<String, ServiceError> {
   
    let client: ClientModel = client_repository::find(
        state.cache.clone(),
        &state.connection,
        &client_id,
    )
    .await?
    .ok_or(ServiceError::invalid_credentials())?
    .into();

    let _ = client_repository::remove(state.cache, &state.connection, &client.id).await;

    Ok("Cliente deletado".to_string())
}

/*
    Aux Functions
*/

async fn generate_client_session(
    client: &mut ClientModel,
    state: AppState,
) -> Result<
    (
        ClientDto,
        String,
        Option<String>,
        Option<SubscriptionDto>,
    ),
    ServiceError,
> {
    let client_dto = ClientDto {
        cnpj: client.cnpj.clone(),
        name: client.name.clone(),
        status: client.status.clone(),
    };

    let jwt_token = generate_jwt_token(client.id.clone())
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    let subscription = client_repository::find_active_subscription(&state.connection, &client.id)
        .await?
        .map(|entity| {
            let sig: SubscriptionModel = entity.into();
            sig
        });

    if client.status == ClientStatus::DISABLED || subscription.is_none() {
        return Ok((client_dto, jwt_token, None, None));
    }

    let refresh_token = Uuid::new_v4().to_string();

    client_repository::save_refresh_token(state.cache, &client.id, &refresh_token)
        .await?;

    let subscription_dto: Option<SubscriptionDto> = subscription.map(|sig| sig.into());

    Ok((
        client_dto,
        jwt_token,
        Some(refresh_token),
        subscription_dto,
    ))
}