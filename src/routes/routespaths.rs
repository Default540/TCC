use crate::{
    AppState,
    controller::{client_controller, crypto_controller},
    routes::middlewares::jwt_auth::{client_active, require_auth},
};

use axum::{
    Router, middleware,
    routing::{get, patch, post},
};

pub fn create(state: AppState) -> Router<AppState> {
    let public_routes = Router::new()
        .route("/clients", post(client_controller::register))
        .route("/login", post(client_controller::login))
        .route("/clients/active", get(client_controller::active))
        .route("/login/refresh", post(client_controller::refresh));

    let root_authenticated_routes = Router::new()
        .route(
            "/clients/me",
            patch(client_controller::update).delete(client_controller::delete),
        )
        .route(
            "/clients/me/keys/export",
            post(crypto_controller::export_keys),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let actived_and_authenticated_routes = Router::new()
        .route(
            "/crypto/password/encrypt",
            post(crypto_controller::encrypt_password),
        )
        .route(
            "/crypto/password/validate",
            post(crypto_controller::validate_password),
        )
        .route(
            "/clients/me/subscription/abort",
            post(client_controller::abort),
        )
        .route(
            "/clients/me/subscription",
            post(client_controller::register_subscription),
        )
        .route(
            "/clients/me/subscription/extend",
            post(client_controller::extend_subscription),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), client_active))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    Router::new()
        .merge(actived_and_authenticated_routes)
        .merge(root_authenticated_routes)
        .merge(public_routes)
}
