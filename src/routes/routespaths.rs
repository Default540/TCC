use crate::{
    AppState,
    controller::{client_controller, crypto_controller},
    routes::middlewares::jwt_auth::{client_active, require_auth},
};

use axum::{
    Router, middleware,
    routing::{post, delete, patch},
};

pub fn create(state: AppState) -> Router<AppState> {
    let public_routes = Router::new()
        .route("/login", post(client_controller::login))
        .route("/register", post(client_controller::register))
        .route("/refresh", post(client_controller::refresh));

    let root_authenticated_routes = Router::new()
        .route("/update", patch(client_controller::update))
        .route("/active", patch(client_controller::active))
        .route("/export-keys", post(crypto_controller::export_keys))
        .route("/delete", delete(client_controller::delete))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let api_routes = Router::new()
        .route("/encrypt", post(crypto_controller::encrypt_password))
        .route("/validate", post(crypto_controller::validate_password))
        .route("/abort", post(client_controller::abort))
        .route("/subscribe", post(client_controller::register_subscription))
        .route("/extend-subscription", post(client_controller::extend_subscription))
        .route_layer(middleware::from_fn_with_state(state.clone(), client_active))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    Router::new()
        .nest("/api", api_routes)
        .merge(root_authenticated_routes)
        .merge(public_routes)
}
