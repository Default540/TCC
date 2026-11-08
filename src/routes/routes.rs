use crate::{
    AppState,
    controller::{client_controller, crypto_controller, subscription_controller},
    routes::middlewares::{jwt_auth, rate_limit},
};

use axum::{
    Router, middleware,
    routing::{get, patch, post, put},
};

pub fn create(state: AppState) -> Router<AppState> {
    let ilimited_routes = Router::new()
        .route(
            "/crypto/password/encrypt",
            post(crypto_controller::encrypt_password),
        )
        .route(
            "/crypto/password/validate",
            post(crypto_controller::validate_password),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            jwt_auth::require_auth,
        ));

    let limited_public_routes = Router::new()
        .route("/clients", post(client_controller::register))
        .route("/login", post(client_controller::login))
        .route("/clients/active", get(client_controller::active))
        .route("/login/refresh", post(client_controller::refresh))
        .route(
            "/clients/me/reset-password",
            post(client_controller::send_reset_password),
        )
        .route(
            "/clients/me/reset-password",
            put(client_controller::reset_password),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::ip_rate_limit,
        ));

    let limited_authenticated_and_actived_routes = Router::new()
        .route(
            "/clients/me/subscription",
            post(subscription_controller::register),
        )
        .route(
            "/clients/me/subscription/extend",
            post(subscription_controller::extend),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            jwt_auth::client_active,
        ))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            jwt_auth::require_auth,
        ))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::ip_rate_limit,
        ));

    let limited_authenticated_routes = Router::new()
        .route(
            "/clients/me/subscription/abort",
            post(client_controller::abort),
        )
        .route(
            "/clients/me",
            patch(client_controller::update).delete(client_controller::delete),
        )
        .route(
            "/clients/me/resend",
            post(client_controller::resend_active_mail),
        )
        .route(
            "/clients/me/keys/export",
            post(crypto_controller::export_keys),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            jwt_auth::require_auth,
        ))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::ip_rate_limit,
        ));

    Router::new()
        .merge(ilimited_routes)
        .merge(limited_authenticated_routes)
        .merge(limited_public_routes)
        .merge(limited_authenticated_and_actived_routes)
}
