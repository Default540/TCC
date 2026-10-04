use oqs::kem::{PublicKey, SecretKey};

use crate::{
    AppState,
    database::repository::{client_repository, subscription_repository},
    domain::{
        models::{client_model::Client, client_subscription_model::Subscription},
        payloads::req,
        services::{error::ServiceError, shared::validation_error},
    },
    encrypt_quantum_password, is_password_match, quantum_decrypt,
    utils::cripto::{hash_password, kem_ctx},
};

const MAX_FREE_REQUESTS: u8 = 10;

pub async fn generate_quantum_password_crypto(
    user_id: &str,
    payload: req::EncryptRequest,
    state: AppState,
) -> Result<String, ServiceError> {
    validation_error(&payload)?;

    let client: Client =
        client_repository::find(state.cache.clone(), &state.connection, &user_id.to_string())
            .await?
            .ok_or(ServiceError::invalid_credentials())?
            .into();

    let subscription: Option<Subscription> =
        match subscription_repository::find_only_active_by_client_id(&state.connection, &user_id)
            .await?
        {
            Some(sub) => Some(sub.into()),
            None => None,
        };

    if subscription.is_none() {
        let total_requests =
            client_repository::find_request_use_limit(state.cache, &client.id).await?;

        if total_requests > MAX_FREE_REQUESTS {
            return Err(ServiceError::rate_limit_exceeded());
        }
    }

    let kem = kem_ctx()?;

    let public_key: PublicKey = kem
        .public_key_from_bytes(&client.public_key)
        .ok_or(ServiceError::Internal(
            "Chave pública do cliente inválida ou corrompida".to_string(),
        ))?
        .to_owned();

    let password_hash = hash_password(&payload.password)?;

    let encrypted_password = encrypt_quantum_password!(&password_hash, &public_key)?;

    Ok(encrypted_password)
}

pub async fn match_password_crypto(
    user_id: &str,
    payload: req::ValidateRequest,
    state: AppState,
) -> Result<bool, ServiceError> {
    validation_error(&payload)?;

    let client: Client =
        client_repository::find(state.cache.clone(), &state.connection, &user_id.to_string())
            .await?
            .ok_or(ServiceError::invalid_credentials())?
            .into();

    let subscription: Option<Subscription> =
        match subscription_repository::find_only_active_by_client_id(&state.connection, &user_id)
            .await?
        {
            Some(sub) => Some(sub.into()),
            None => None,
        };

    if subscription.is_none() {
        let total_requests =
            client_repository::find_request_use_limit(state.cache, &client.id).await?;

        if total_requests > MAX_FREE_REQUESTS {
            return Err(ServiceError::rate_limit_exceeded());
        }
    }
    let kem = kem_ctx()?;

    let secret_key_bytes = quantum_decrypt!(client.secret_key)?;

    let private_key: SecretKey = kem
        .secret_key_from_bytes(&secret_key_bytes)
        .ok_or(ServiceError::Internal(
            "Chave privada do cliente inválida ou corrompida".to_string(),
        ))?
        .to_owned();

    Ok(is_password_match!(
        &payload.password,
        &payload.encrypted_password,
        &private_key
    ))
}

pub async fn export_keys_crypto(
    user_id: &str,
    state: AppState,
    payload: req::ExportRequest,
) -> Result<(Vec<u8>, Vec<u8>), ServiceError> {
    validation_error(&payload)?;

    let client: Client =
        client_repository::find(state.cache, &state.connection, &user_id.to_string())
            .await?
            .ok_or(ServiceError::invalid_credentials())?
            .into();

    if !is_password_match!(&payload.password, &client.password) {
        return Err(ServiceError::invalid_credentials());
    }

    tracing::warn!(
        client_id = %user_id,
        cnpj = %client.cnpj,
        "Chaves exportadas — evento de segurança"
    );

    let secret_key = quantum_decrypt!(client.secret_key)?;

    Ok((secret_key, client.public_key))
}
