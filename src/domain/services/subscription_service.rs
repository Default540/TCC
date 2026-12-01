use crate::{
    AppState,
    database::repository::*,
    domain::{
        models::subscription_model::Subscription as SubscriptionModel,
        payloads::req,
        services::{error::ServiceError, shared::validation_error},
    },
};

pub async fn register(
    client_id: String,
    payload: req::SubscriptionRegisterRequest,
    state: AppState,
) -> Result<String, ServiceError> {
    validation_error(&payload)?;

    client_repository::find(state.cache.clone(), &state.connection, &client_id)
        .await?
        .ok_or(ServiceError::invalid_credentials())?;

    let starts_at = match payload.starts_at {
        Some(date) => date,
        None => chrono::Utc::now(),
    };

    let subscription = SubscriptionModel {
        client_id,
        starts_at: starts_at,
        expires_at: payload.expires_at,
    };

    subscription_repository::save(state.cache, &state.connection, subscription).await?;

    Ok("Assinatura criada com sucesso!".to_string())
}

pub async fn extend(
    client_id: String,
    payload: req::ExtendSubscriptionRequest,
    state: AppState,
) -> Result<String, ServiceError> {
    validation_error(&payload)?;

    client_repository::find(state.cache.clone(), &state.connection, &client_id)
        .await?
        .ok_or(ServiceError::invalid_credentials())?;

    let mut subscription: SubscriptionModel =
        subscription_repository::find_by_client_id(&state.connection, &client_id)
            .await?
            .ok_or(ServiceError::InvalidCredentials(
                "Inscrição não encontrada".to_string(),
            ))?
            .into();

    if subscription.expires_at >= payload.expires_at {
        return Err(ServiceError::InvalidCredentials(
            "Data invalida".to_string(),
        ));
    }

    subscription.expires_at = payload.expires_at;

    subscription_repository::update_expires_at_by_client_id(
        &state.connection,
        &subscription.client_id,
        subscription.expires_at,
    )
    .await?;

    Ok("Assinatura extendida".to_string())
}
