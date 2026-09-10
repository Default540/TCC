use axum::http::StatusCode;
use oqs::kem::{Kem, PublicKey, SecretKey};
use validator::Validate;

use crate::{
    AppState, database::repository::client_repository, domain::{models::client_model::Client, payloads::req}, encrypt_quantum_password, is_password_match, quantum_decrypt, utils::cripto::{KEM_ALGORITHM, hash_password},
};

const MAX_FREE_REQUESTS: u8 = 10;

pub async fn generate_quantum_password_crypto(
    user_id: &str,
    payload: req::EncryptRequest,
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


    let client: Client = client_repository::find(
        state.cache.clone(),
        &state.connection,
        &user_id.to_string(),
    )
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Erro ao buscar dados do usuário: {}", e),
        )
    })?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Usuário não encontrado".to_string()))?
    .into();

    let total_requests = client_repository::find_request_use_limite(state.cache, &client.id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Erro ao verificar limite de requisições: {}", e),
            )
        })?;

    if total_requests > MAX_FREE_REQUESTS {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            "Limite de requisições atingido".to_string(),
        ));
    }

    let kem = Kem::new(KEM_ALGORITHM).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Erro ao inicializar o algoritmo Kyber: {:?}", e),
        )
    })?;
    let public_key: PublicKey = kem
        .public_key_from_bytes(&client.public_key)
        .ok_or_else(|| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Chave pública do cliente inválida ou corrompida".to_string(),
            )
        })?
        .to_owned();

    let password_hash = hash_password(&payload.password)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let encrypted_password = encrypt_quantum_password!(&password_hash, &public_key).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Erro ao criptografar senha pós-quântica: {:?}", e),
        )
    })?;

    Ok(encrypted_password)
}

pub async fn match_password_crypto(
    user_id: &str,
    payload: req::ValidateRequest,
    state: AppState,
) -> Result<bool, (StatusCode, String)> {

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

    
    let client: Client = client_repository::find(
        state.cache.clone(),
        &state.connection,
        &user_id.to_string(),
    )
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Erro ao buscar dados do usuário: {}", e),
        )
    })?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Usuário não encontrado".to_string()))?
    .into();

    let total_requests = client_repository::find_request_use_limite(state.cache, &client.id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Erro ao verificar limite de requisições: {}", e),
            )
        })?;

    if total_requests > MAX_FREE_REQUESTS {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            "Limite de requisições atingido".to_string(),
        ));
    }

    let kem = Kem::new(KEM_ALGORITHM).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Erro ao inicializar o algoritmo Kyber: {:?}", e),
        )
    })?;

    let secret_key_bytes = quantum_decrypt!(client.secret_key).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Erro ao descriptografar chave pelo sistema: {:?}", e),
        )
    })?;

    let private_key: SecretKey = kem
        .secret_key_from_bytes(&secret_key_bytes)
        .ok_or_else(|| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Chave privada do cliente inválida ou corrompida".to_string(),
            )
        })?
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
) -> Result<(Vec<u8>, Vec<u8>), (StatusCode, String)> {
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

    let client: Client = client_repository::find(
        state.cache, 
        &state.connection, 
        &user_id.to_string()
    )
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Erro ao buscar dados do usuário: {}", e),
        )
    })?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Usuário não encontrado".to_string()))?
    .into();

    if !is_password_match!(&payload.password, &client.password) {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Senha incorreta".to_string(),
        ));
    }

    tracing::warn!(
        client_id = %user_id,
        cnpj = %client.cnpj,
        "Chaves exportadas — evento de segurança"
    );

    let secret_key = quantum_decrypt!(client.secret_key)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((secret_key, client.public_key))
}