use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::domain::{
    dtos::{client_dto::Client, client_subscription_dto::Subscription},
    services::error::ServiceError,
};

pub enum ApiResponse {
    ValidateResponse {
        status: StatusCode,
        valid: bool,
    },
    EncryptResponse {
        status: StatusCode,
        password: String,
    },
    LoginResponse {
        status: StatusCode,
        client: Client,
        token: String,
        refresh_token: Option<String>,
        subscription: Option<Subscription>,
    },
    RefreshResponse {
        status: StatusCode,
        client: Client,
        token: String,
        refresh_token: Option<String>,
        subscription: Option<Subscription>,
    },
    UpdateResponse {
        status: StatusCode,
        client: Client,
        token: String,
        refresh_token: Option<String>,
        subscription: Option<Subscription>,
    },
    ExportKeysResponse {
        status: StatusCode,
        private_key: Vec<u8>,
        public_key: Vec<u8>,
    },
    Success {
        status: StatusCode,
        message: String,
    },
    Error {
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
                    error: "Ops! Algo deu errado".to_string(),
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
        match self {
            ApiResponse::ValidateResponse { valid, status } => {
                let body = serde_json::json!({ "valid": valid });
                (status, Json(body)).into_response()
            }
            ApiResponse::EncryptResponse { password, status } => {
                let body = serde_json::json!({ "password": password });
                (status, Json(body)).into_response()
            }
            ApiResponse::LoginResponse {
                status,
                client,
                token,
                refresh_token,
                subscription,
            }
            | ApiResponse::UpdateResponse {
                status,
                client,
                token,
                refresh_token,
                subscription,
            }
            | ApiResponse::RefreshResponse {
                status,
                client,
                token,
                refresh_token,
                subscription,
            } => {
                let body = serde_json::json!({ "client": client, "token": token, "refresh_token": refresh_token, "subscription": subscription });
                (status, Json(body)).into_response()
            }
            ApiResponse::ExportKeysResponse {
                status,
                private_key,
                public_key,
            } => {
                let body =
                    serde_json::json!({"private_key": private_key, "public_key": public_key});
                (status, Json(body)).into_response()
            }
            ApiResponse::Success { status, message } => {
                let body = serde_json::json!({"status": "success", "message": message});
                (status, Json(body)).into_response()
            }
            ApiResponse::Error { status, error } => {
                let body = serde_json::json!({"status": "error", "error": error });
                (status, Json(body)).into_response()
            }
        }
    }
}
