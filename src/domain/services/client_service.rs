use axum::http::StatusCode;
use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    AppState, database::repository::*, domain::{
        dtos::{
            client_dto::Client as ClientDto, client_subscription_dto::Subscription as SubscriptionDto,
        },
        models::{
            client_model::{Client as ClientModel, ClientStatus},
            client_subscription_abort_model::Abort,
            client_subscription_model::Subscription as SubscriptionModel,
        },
        payloads::req,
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
) -> Result<String, (StatusCode, String)> {
    payload.validate().map_err(|error| {
        let message = error
            .field_errors()
            .into_iter()
            .next()
            .and_then(|(_, errors)| errors.first())
            .and_then(|err| err.message.clone())
            .map(|msg| msg.to_string())
            .unwrap_or_else(|| "Dados inválidos".to_string());

        (StatusCode::BAD_REQUEST, message)
    })?;

    let cnpj_clean: String = payload.cnpj.chars().filter(|c| c.is_ascii_digit()).collect();

    let cnpj_already_exists = match client_repository::find_id_by_cnpj(
        state.cache.clone(),
        &state.connection,
        &cnpj_clean,
    )
    .await
    {
        Ok(Some(_)) => true,
        Ok(None) => false,
        Err(err) => {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Erro ao conectar no banco: {:?}", err),
            ))
        }
    };

    if cnpj_already_exists {
        return Err((
            StatusCode::BAD_REQUEST,
            "Este CNPJ já está cadastrado no sistema".to_string(),
        ));
    }

    let (public_key, secret_key) = generate_quantum_keys()
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, format!("Erro ao gerar as chaves: {:?}", error)))?;

    let password_hash = hash_password(&payload.password)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let password = encrypt_quantum_password!(&password_hash)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let secret_key_bytes = secret_key.into_vec();
    let encrypted_secret_key = quantum_encrypt!(secret_key_bytes).map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Erro ao criptografar a chave privada: {:?}", error),
        )
    })?;

    let public_key = public_key.into_vec();

    let client: ClientModel = ClientModel {
        id: Uuid::new_v4().to_string(),
        cnpj: cnpj_clean,
        name: payload.name,
        password,
        public_key,
        secret_key: encrypted_secret_key,
        status: ClientStatus::DISABLED,
        created_at: Utc::now(),
    };

    client.validate().map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            "Dados do cliente inválidos".to_string(),
        )
    })?;

    client_repository::save(state.cache.clone(), &state.connection, client.clone())
        .await
        .map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Erro ao criar o cliente no banco de dados: {}", error),
            )
        })?;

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
    (StatusCode, String),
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

        (StatusCode::BAD_REQUEST, message)
    })?;

    let cnpj_clean: String = payload.cnpj.chars().filter(|c| c.is_ascii_digit()).collect();

    let mut client: ClientModel = client_repository::find_by_cnpj(
        state.cache.clone(),
        &state.connection,
        &cnpj_clean,
    )
    .await
    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Cliente não encontrado".to_string()))?
    .into();

    if !is_password_match!(&payload.password, &client.password) {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Credenciais inválidas ou senha incorreta".to_string(),
        ));
    }

    if let Some(sub) = client_repository::find_active_subscription(&state.connection, &client.id)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
        .map(Into::<SubscriptionModel>::into)
    {
        if let Some(abort) = client_repository::find_last_abort(&state.connection, &sub.client_id)
            .await
            .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
            .map(Into::<Abort>::into)
        {
            if abort.closed_at.is_none() {
                client_repository::close_last_abort(
                    state.cache.clone(),
                    &state.connection,
                    &client.id,
                )
                .await
                .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?;
                client_repository::update_subscription_expires_at(
                    &state.connection,
                    &sub.client_id,
                    Utc::now(),
                )
                .await
                .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?;
            }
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
    (StatusCode, String),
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

        (StatusCode::BAD_REQUEST, message)
    })?;

    let cnpj_clean: String = payload.cnpj.chars().filter(|c| c.is_ascii_digit()).collect();

    let mut client: ClientModel = client_repository::find_by_cnpj(
        state.cache.clone(),
        &state.connection,
        &cnpj_clean,
    )
    .await
    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Cliente não encontrado".to_string()))?
    .into();

    if client.status == ClientStatus::DISABLED {
        return Err((
            StatusCode::FORBIDDEN,
            "Acesso negado: Cliente invalido.".to_string(),
        ));
    }

    let stored_client_id = client_repository::find_id_and_consume_refresh_token(
        state.cache.clone(),
        &client.id,
        &payload.refresh_token,
    )
    .await
    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?;

    match stored_client_id {
        Some(stored_id) if stored_id == client.id => generate_client_session(&mut client, state).await,
        Some(_) => Err((
            StatusCode::FORBIDDEN,
            "Acesso negado: Token não pertence a este cliente".to_string(),
        )),
        None => Err((
            StatusCode::UNAUTHORIZED,
            "Acesso negado: Token inválido ou expirado".to_string(),
        )),
    }
}

pub async fn abort(
    client_id: String,
    state: AppState,
) -> Result<String, (StatusCode, String)> {
    client_repository::remove_sessions(state.cache.clone(), &client_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Erro ao destruir sessão ativa no abort: {}", e),
            )
        })?;

    client_repository::save_block_time(state.cache, &client_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Erro ao bloquear cliente: {}", e),
            )
        })?;

    Ok("Abort realizado com sucesso!".to_string())
}

pub async fn active(
    client_id: String,
    state: AppState,
) -> Result<String, (StatusCode, String)> {
    let mut client: ClientModel = client_repository::find(
        state.cache.clone(),
        &state.connection,
        &client_id,
    )
    .await
    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Cliente não encontrado".to_string()))?
    .into();

    client.status = ClientStatus::ACTIVE;

    client_repository::update(state.cache, &state.connection, &client)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?;

    Ok("Cliente ativado com sucesso.".to_string())
}

pub async fn register_subscription(
    client_id: String,
    payload: req::SubscriptionRegisterRequest,
    state: AppState,
) -> Result<String, (StatusCode, String)> {
    payload.validate().map_err(|error| {
        let message = error
            .field_errors()
            .into_iter()
            .next()
            .and_then(|(_, errors)| errors.first())
            .and_then(|err| err.message.clone())
            .map(|msg| msg.to_string())
            .unwrap_or_else(|| "Dados inválidos".to_string());

        (StatusCode::BAD_REQUEST, message)
    })?;

    client_repository::find(state.cache.clone(), &state.connection, &client_id)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Cliente não encontrado".to_string()))?;

    client_repository::find_subscription(&state.connection, &client_id)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
        .map_or(Ok(()), |_| {
            Err((
                StatusCode::BAD_REQUEST,
                "Cliente já possui assinatura".to_string(),
            ))
        })?;

    let subscription = SubscriptionModel {
        client_id,
        starts_at: payload.starts_at,
        expires_at: payload.expires_at,
    };

    client_repository::save_subscription(state.cache, &state.connection, subscription)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?;

    Ok("Assinatura criada com sucesso!".to_string())
}

pub async fn extend_subscription(
    client_id: String,
    payload: req::ExtendSubscriptionRequest,
    state: AppState,
) -> Result<String, (StatusCode, String)> {
    payload.validate().map_err(|error| {
        let message = error
            .field_errors()
            .into_iter()
            .next()
            .and_then(|(_, errors)| errors.first())
            .and_then(|err| err.message.clone())
            .map(|msg| msg.to_string())
            .unwrap_or_else(|| "Dados inválidos".to_string());

        (StatusCode::BAD_REQUEST, message)
    })?;

    client_repository::find(state.cache.clone(), &state.connection, &client_id)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Erro ao buscar cliente".to_string(),
            )
        })?
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Cliente não encontrado".to_string()))?;

    let mut subscription: SubscriptionModel =
        client_repository::find_subscription(&state.connection, &client_id)
            .await
            .map_err(|_| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Erro ao buscar inscrição".to_string(),
                )
            })?
            .ok_or_else(|| (StatusCode::NOT_FOUND, "Inscrição não encontrada".to_string()))?
            .into();

    if subscription.expires_at >= payload.expires_at {
        return Err((StatusCode::BAD_REQUEST, "Data invalida".to_string()));
    }

    subscription.expires_at = payload.expires_at;

    client_repository::update_subscription_expires_at(
        &state.connection,
        &subscription.client_id,
        subscription.expires_at,
    )
    .await
    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?;

    Ok("Assinatura extendida".to_string())
}

/**
 *
 * Deve ser implementado a possibilidade de adicionar uma chave propria para o cliente.
 *
 */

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
    (StatusCode, String),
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

        (StatusCode::BAD_REQUEST, message)
    })?;

    let mut client: ClientModel = client_repository::find(
        state.cache.clone(),
        &state.connection,
        &client_id,
    )
    .await
    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Cliente não encontrado".to_string()))?
    .into();

    if !is_password_match!(&payload.password, &client.password) {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Senha atual incorreta".to_string(),
        ));
    }

    client.name = payload.name.unwrap_or_else(|| client.name.clone());

    if let Some(new_pass) = payload.new_password {
        let password_hash = hash_password(&new_pass)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        client.password = encrypt_quantum_password!(&password_hash)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    }

    if let Some((p, s)) = payload.keys {

        let (public_key, secret_key) = process_external_keys(&p, &s)
            .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

        client.public_key = public_key;
        client.secret_key = secret_key;
    }

    client.validate().map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            "Dados de atualização inválidos".to_string(),
        )
    })?;

    client_repository::update(state.cache.clone(), &state.connection, &client)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    generate_client_session(&mut client, state).await
}

pub async fn delete(
    client_id: String,
    state: AppState,
) -> Result<String, (StatusCode, String)> {
   
    let client: ClientModel = client_repository::find(
        state.cache.clone(),
        &state.connection,
        &client_id,
    )
    .await
    .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Cliente não encontrado".to_string()))?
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
    (StatusCode, String),
> {
    let client_dto = ClientDto {
        cnpj: client.cnpj.clone(),
        name: client.name.clone(),
        status: client.status.clone(),
    };

    let jwt_token = generate_jwt_token(client.id.clone())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let subscription = client_repository::find_active_subscription(&state.connection, &client.id)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?
        .map(|entity| {
            let sig: SubscriptionModel = entity.into();
            sig
        });

    if client.status == ClientStatus::DISABLED || subscription.is_none() {
        return Ok((client_dto, jwt_token, None, None));
    }

    let refresh_token = Uuid::new_v4().to_string();

    client_repository::save_refresh_token(state.cache, &client.id, &refresh_token)
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err))?;

    let subscription_dto: Option<SubscriptionDto> = subscription.map(|sig| sig.into());

    Ok((
        client_dto,
        jwt_token,
        Some(refresh_token),
        subscription_dto,
    ))
}