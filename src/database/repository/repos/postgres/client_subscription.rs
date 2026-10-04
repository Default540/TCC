use crate::{
    database::repository::{
        entities::client_subscription_entity::Subscription as SubscriptionEntity,
        repos::error::RepoError,
    },
    domain::models::client_subscription_model::Subscription as SubscriptionModel,
};
use chrono::{DateTime, Utc};
use sqlx::postgres::PgPool;


pub async fn find_by_client_id(
    db: &PgPool,
    client_id: &str,
) -> Result<Option<SubscriptionEntity>, RepoError> {
    let result = sqlx::query_as!(
        SubscriptionEntity,
        r#"
        SELECT
            client_id,
            starts_at,
            expires_at,
            created_at
        FROM client_subscription
        WHERE client_id = $1
        "#,
        client_id
    )
    .fetch_optional(db)
    .await?;

    Ok(result)
}

pub async fn find_only_active_by_client_id(
    db: &PgPool,
    client_id: &str,
) -> Result<Option<SubscriptionEntity>, RepoError> {
    let result = sqlx::query_as!(
        SubscriptionEntity,
        r#"
        SELECT
            client_id,
            starts_at,
            expires_at,
            created_at
        FROM client_subscription
        WHERE client_id = $1 AND expires_at > Now()
        "#,
        client_id
    )
    .fetch_optional(db)
    .await?;

    Ok(result)
}

pub async fn find_datetime_by_client_id(
    db: &PgPool,
    client_id: &str,
) -> Result<Option<DateTime<Utc>>, RepoError> {
    let result = sqlx::query_scalar!(
        r#"
        SELECT expires_at
        FROM client_subscription
        WHERE client_id = $1
        LIMIT 1
        "#,
        client_id
    )
    .fetch_optional(db)
    .await?;

    Ok(result)
}

pub async fn save(
    db: &PgPool,
    subscription: SubscriptionModel,
) -> Result<(), RepoError> {
    sqlx::query!(
        r#"
        INSERT INTO client_subscription (client_id, starts_at, expires_at)
        VALUES ($1, $2, $3)
        "#,
        subscription.client_id,
        subscription.starts_at,
        subscription.expires_at
    )
    .execute(db)
    .await?;

    Ok(())
}


pub async fn update_expires_at_by_client_id(
    db: &PgPool,
    client_id: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), RepoError> {
    sqlx::query!(
        r#"
        UPDATE client_subscription
        SET expires_at = $1
        WHERE client_id = $2
        "#,
        expires_at,
        client_id
    )
    .execute(db)
    .await?;

    Ok(())
}