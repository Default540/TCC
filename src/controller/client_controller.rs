use crate::{
    AppState,
    domain::{
        payloads::{
            req::{self, ResetPasswordQuery},
            res::ApiResponse,
        },
        services::client_service,
    },
};

use axum::{
    Extension, Json,
    extract::{Query, State},
    http::StatusCode,
    response::IntoResponse,
};

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<req::ClientRegisterRequest>,
) -> impl IntoResponse {
    match client_service::register(payload, state).await {
        Ok(message) => ApiResponse::Success {
            status: StatusCode::CREATED,
            message,
        },
        Err(error) => error.into(),
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<req::LoginRequest>,
) -> impl IntoResponse {
    match client_service::login(payload, state).await {
        Ok((client, token, refresh_token, subscription)) => ApiResponse::LoginResponse {
            status: StatusCode::OK,
            client,
            token,
            refresh_token,
            subscription,
        },
        Err(error) => error.into(),
    }
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(payload): Json<req::RefreshRequest>,
) -> impl IntoResponse {
    match client_service::refresh(payload, state).await {
        Ok((client, token, refresh_token, subscription)) => ApiResponse::RefreshResponse {
            status: StatusCode::OK,
            client,
            token,
            refresh_token,
            subscription,
        },
        Err(error) => error.into(),
    }
}

pub async fn resend_active_mail(
    State(state): State<AppState>,
    Extension(user_id): Extension<String>,
) -> impl IntoResponse {
    match client_service::resend_mail(user_id, state).await {
        Ok(message) => ApiResponse::Success {
            status: StatusCode::OK,
            message,
        },
        Err(error) => error.into(),
    }
}

pub async fn active(
    Query(params): Query<req::ActivateQueryRequest>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    match client_service::active(params, state).await {
        Ok(message) => ApiResponse::Success {
            status: StatusCode::OK,
            message,
        },
        Err(error) => error.into(),
    }
}

pub async fn send_reset_password(
    State(state): State<AppState>,
    Json(payload): Json<req::ResetMailPasswordRequest>,
) -> impl IntoResponse {
    match client_service::send_reset_password(payload, state).await {
        Ok(message) => ApiResponse::Success {
            status: StatusCode::OK,
            message,
        },
        Err(error) => error.into(),
    }
}

pub async fn reset_password(
    State(state): State<AppState>,
    Query(query): Query<ResetPasswordQuery>,
    Json(payload): Json<req::ResetPasswordRequest>,
) -> impl IntoResponse {
    match client_service::reset_password(payload, query, state).await {
        Ok(message) => ApiResponse::Success {
            status: StatusCode::OK,
            message,
        },
        Err(error) => error.into(),
    }
}

pub async fn update(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
    Json(payload): Json<req::UpdateRequest>,
) -> impl IntoResponse {
    match client_service::update(user_id, payload, state).await {
        Ok((client, token, refresh_token, subscription)) => ApiResponse::UpdateResponse {
            status: StatusCode::OK,
            client,
            token,
            refresh_token,
            subscription,
        },
        Err(error) => error.into(),
    }
}

pub async fn abort(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    match client_service::abort(user_id, state).await {
        Ok(message) => ApiResponse::Success {
            status: StatusCode::OK,
            message,
        },
        Err(error) => error.into(),
    }
}

pub async fn delete(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    match client_service::delete(user_id, state).await {
        Ok(message) => ApiResponse::Success {
            status: StatusCode::OK,
            message,
        },
        Err(error) => error.into(),
    }
}
