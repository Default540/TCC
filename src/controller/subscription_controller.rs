use crate::{
    AppState, domain::{
        payloads::{req, res::ApiResponse}, 
        services::subscription_service
    },
};

use axum::{
    Extension, Json,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
};


pub async fn register(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
    Json(payload): Json<req::SubscriptionRegisterRequest>,
) -> impl IntoResponse {
    match subscription_service::register(user_id, payload, state).await {
        Ok(message) => ApiResponse::Success {
            status: StatusCode::OK,
            message,
        },
        Err(error) => error.into(),
    }
}

pub async fn extend(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
    Json(payload): Json<req::ExtendSubscriptionRequest>,
) -> impl IntoResponse {
    match subscription_service::extend(user_id, payload, state).await {
        Ok(message) => ApiResponse::Success {
            status: StatusCode::OK,
            message,
        },
        Err(error) => error.into(),
    }
}