use chrono::{DateTime, Utc};
use redis::aio::MultiplexedConnection;
use sqlx::PgPool;


use crate::{
    database::repository::{
        entities::client_subscription_entity::Subscription as SubscriptionEntity,

        repos::{
            postgres::client_subscription as client_subscription_postgres,
            redis::client_subscription as client_subscription_redis, 
            error::RepoError
        },
    },
    domain::models::client_subscription_model::Subscription as SubscriptionModel,

};

pub async fn find_by_client_id(
    db: &PgPool,
    client_id: &str,
) -> Result<Option<SubscriptionEntity>, RepoError> {
    client_subscription_postgres::find_by_client_id(db, client_id).await
}

pub async fn find_only_active_by_client_id(
    db: &PgPool,
    client_id: &str,
) -> Result<Option<SubscriptionEntity>, RepoError> {
    client_subscription_postgres::find_only_active_by_client_id(db, client_id).await
}

pub async fn find_datetime_by_client_id(
    cache: MultiplexedConnection,
    db: &PgPool,
    client_id: &str,
) -> Result<Option<DateTime<Utc>>, RepoError> {
    if let Some(datetime) =
        client_subscription_redis::find_datetime_by_client_id(cache.clone(), client_id).await?
    {
        return Ok(Some(datetime));
    }

    let Some(datetime) = client_subscription_postgres::find_datetime_by_client_id(db, client_id).await?
    else {
        return Ok(None);
    };

    client_subscription_redis::save_datetime(cache, client_id, datetime).await?;

    Ok(Some(datetime))
}
pub async fn save(
    cache: MultiplexedConnection,
    db: &PgPool,
    client_subscription: SubscriptionModel,
) -> Result<(), RepoError> {
    client_subscription_postgres::save(db, client_subscription.clone()).await?;

    client_subscription_redis::save_datetime(
        cache,
        &client_subscription.client_id,
        client_subscription.expires_at,
    )
    .await?;
    Ok(())
}

pub async fn update_expires_at_by_client_id(
    db: &PgPool,
    client_id: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), RepoError> {
    client_subscription_postgres::update_expires_at_by_client_id(db, client_id, expires_at)
        .await?;

    Ok(())
}