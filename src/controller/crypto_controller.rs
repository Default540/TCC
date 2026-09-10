use axum::{Extension, Json, extract::State, http::StatusCode, response::IntoResponse};

use crate::{
    AppState,
    domain::{
        payloads::{req, res},
        services::crypto_service::{
            export_keys_crypto, generate_quantum_password_crypto, match_password_crypto,
        },
    },
};

pub async fn encrypt_password(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
    Json(payload): Json<req::EncryptRequest>,
) -> impl IntoResponse {
    match generate_quantum_password_crypto(&user_id, payload, state).await {
        Ok(password) => res::EncryptResponse {
            status: StatusCode::OK,
            password,
        },

        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}

pub async fn validate_password(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
    Json(payload): Json<req::ValidateRequest>,
) -> impl IntoResponse {
    match match_password_crypto(&user_id, payload, state).await {
        Ok(valid) => res::ValidateResponse {
            status: StatusCode::OK,
            valid,
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}

pub async fn export_keys(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
    Json(payload): Json<req::ExportRequest>,
) -> impl IntoResponse {
    match export_keys_crypto(&user_id, state, payload).await {
        Ok((private_key, public_key)) => res::ExportKeysResponse {
            status: StatusCode::OK,
            private_key,
            public_key,
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}
