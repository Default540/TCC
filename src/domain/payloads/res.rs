use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Serialize};
use crate::domain::{
    payloads::dtos::{client_dto::Client, client_subscription_dto::Subscription},
    services::error::ServiceError,
};

#[derive(Serialize)]
#[serde(untagged)]
pub enum ApiResponse {
    ValidateResponse {
        #[serde(skip_serializing)]
        status: StatusCode,
        valid: bool,
    },
    EncryptResponse {
        #[serde(skip_serializing)]
        status: StatusCode,
        password: String,
    },
    LoginResponse {
        #[serde(skip_serializing)]
        status: StatusCode,
        client: Client,
        token: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        refresh_token: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        subscription: Option<Subscription>,
    },
    RefreshResponse {
        #[serde(skip_serializing)]
        status: StatusCode,
        client: Client,
        token: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        refresh_token: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        subscription: Option<Subscription>,
    },
    UpdateResponse {
        #[serde(skip_serializing)]
        status: StatusCode,
        client: Client,
        token: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        refresh_token: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        subscription: Option<Subscription>,
    },
    ExportKeysResponse {
        #[serde(skip_serializing)]
        status: StatusCode,
        private_key: Vec<u8>,
        public_key: Vec<u8>,
    },
    Success {
        #[serde(skip_serializing)]
        status: StatusCode,
        message: String,
    },
    Error {
        #[serde(skip_serializing)]
        status: StatusCode,
        error: String,
    },
}

impl From<ServiceError> for ApiResponse {
    fn from(err: ServiceError) -> Self {
        match err {
            ServiceError::Database(msg) | ServiceError::Internal(msg) => {
                tracing::error!(msg);
                ApiResponse::Error {
                    status: StatusCode::INTERNAL_SERVER_ERROR,
                    error: "Ops! Algo deu errado".to_string()
                }
            }
            ServiceError::BusinessRule(msg) => ApiResponse::Error {
                status: StatusCode::BAD_REQUEST,
                error: msg,
            },
            ServiceError::InvalidCredentials(msg) => ApiResponse::Error {
                status: StatusCode::UNAUTHORIZED,
                error: msg,
            },
            ServiceError::UnauthorizedAccess(msg) => ApiResponse::Error {
                status: StatusCode::FORBIDDEN,
                error: msg,
            },
            ServiceError::RateLimitExceeded(msg) => ApiResponse::Error {
                status: StatusCode::TOO_MANY_REQUESTS,
                error: msg,
            },
        }
    }
}

impl IntoResponse for ApiResponse {
    fn into_response(self) -> Response {
        let status = match &self {
            ApiResponse::ValidateResponse { status, .. } => *status,
            ApiResponse::EncryptResponse { status, .. } => *status,
            ApiResponse::LoginResponse { status, .. } => *status,
            ApiResponse::RefreshResponse { status, .. } => *status,
            ApiResponse::UpdateResponse { status, .. } => *status,
            ApiResponse::ExportKeysResponse { status, .. } => *status,
            ApiResponse::Success { status, .. } => *status,
            ApiResponse::Error { status, .. } => *status,
        };

        (status, Json(self)).into_response()
    }
}