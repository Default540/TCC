use crate::{
    AppState,
    domain::{
        payloads::{req, res},
        services::client_service,
    },
};

use axum::{Extension, Json, extract::State, http::StatusCode, response::IntoResponse};

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<req::ClientRegisterRequest>,
) -> impl IntoResponse {
    match client_service::register(payload, state).await {
        Ok(message) => res::Success {
            status: StatusCode::CREATED,
            message,
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<req::LoginRequest>,
) -> impl IntoResponse {
    match client_service::login(payload, state).await {
        Ok((client, token, refresh_token, subscription)) => res::LoginResponse {
            status: StatusCode::OK,
            client,
            token,
            refresh_token,
            subscription,
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(payload): Json<req::RefreshRequest>,
) -> impl IntoResponse {
    match client_service::refresh(payload, state).await {
        Ok((client, token, refresh_token, subscription)) => res::RefreshResponse {
            status: StatusCode::OK,
            client,
            token,
            refresh_token,
            subscription,
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}

pub async fn active(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    match client_service::active(user_id, state).await {
        Ok(message) => res::Success {
            status: StatusCode::OK,
            message,
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}

pub async fn register_subscription(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
    Json(payload): Json<req::SubscriptionRegisterRequest>,
) -> impl IntoResponse {
    match client_service::register_subscription(user_id, payload, state).await {
        Ok(message) => res::Success {
            status: StatusCode::OK,
            message
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}


pub async fn extend_subscription(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
    Json(payload): Json<req::ExtendSubscriptionRequest>,
)-> impl IntoResponse {
    match client_service::extend_subscription(user_id, payload, state).await {
        Ok(message) => res::Success {
            status: StatusCode::OK,
            message
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}


pub async fn update(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
    Json(payload): Json<req::UpdateRequest>,
) -> impl IntoResponse {
    match client_service::update(user_id, payload, state).await {
        Ok((client, token, refresh_token, subscription)) => res::UpdateResponse {
            status: StatusCode::OK,
            client,
            token,
            refresh_token,
            subscription,
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}

pub async fn abort(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    match client_service::abort(user_id, state).await {
        Ok(message) => res::Success {
            status: StatusCode::OK,
            message,
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}

pub async fn delete(
    Extension(user_id): Extension<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    match client_service::delete(user_id, state).await {
        Ok(message) => res::Success {
            status: StatusCode::OK,
            message,
        },
        Err((status, error)) => res::Error {
            status,
            error,
        },
    }
}