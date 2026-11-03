use crate::{
    AppState,
    database::repository::{client_repository, subscription_repository},
    domain::{
        models::{client_model::Client, client_subscription_model::Subscription},
        payloads::req,
        services::{
            error::ServiceError,
            shared::{run_blocking, validation_error},
        },
    },
    generate_quantum_password, is_password_match, quantum_decrypt,
    utils::cripto::{public_key_from_vec, secret_key_from_vec},
};

const MAX_FREE_REQUESTS: u64 = 10;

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

    let pk = public_key_from_vec(client.public_key)?;

    let pw = payload.password;
    let quantum_password = run_blocking(move || generate_quantum_password!(pw, pk)).await??;

    Ok(quantum_password)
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

    let secret_key_bytes = quantum_decrypt!(client.secret_key)?;
    let secret_key = secret_key_from_vec(secret_key_bytes)?;

    let (pw, enc) = (payload.password, payload.encrypted_password);
    let ok = run_blocking(move || is_password_match!(&pw, &enc, &secret_key)).await?;

    Ok(ok)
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

    let (pw, stored) = (payload.password.clone(), client.password.clone());
    let ok = run_blocking(move || is_password_match!(&pw, &stored)).await?;

    if !ok {
        return Err(ServiceError::invalid_credentials());
    }

    tracing::warn!(
        client_id = %user_id,
        cnpj = %client.cnpj,
        "Chaves exportadas — evento de segurança"
    );

    let secret_keys_bytes = quantum_decrypt!(client.secret_key)?;

    Ok((secret_keys_bytes, client.public_key))
}
