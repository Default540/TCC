use chrono::{DateTime, Utc};
use redis::aio::MultiplexedConnection;

use crate::database::repository::repos::{
    error::RepoError, redis::{keys, shared::{SEVEN_DAYS_AT_SECONDS, del, get_opt, refresh_ttl, set_ttl}},
};


pub async fn find_datetime_by_client_id(
    connection: MultiplexedConnection,
    client_id: &str,
) -> Result<Option<DateTime<Utc>>, RepoError> {
    let key = keys::subscription_final_datetime(client_id);
    
    let Some(value) = get_opt(connection.clone(), &key).await? else {
        return Ok(None);
    };
 
    let datetime = value
        .parse::<i64>()
        .ok()
        .and_then(|timestamp| DateTime::from_timestamp(timestamp, 0))
        .ok_or_else(|| RepoError::Other("Timestamp inválido".to_string()))?;
 
    refresh_ttl(connection, SEVEN_DAYS_AT_SECONDS, &key).await?;
 
    Ok(Some(datetime))
}

pub async fn save_datetime(
    connection: MultiplexedConnection,
    client_id: &str,
    datetime: DateTime<Utc>,
) -> Result<(), RepoError> {
    set_ttl(
        connection,
        &keys::subscription_final_datetime(client_id),
        &datetime.timestamp().to_string(),
        SEVEN_DAYS_AT_SECONDS,
    )
    .await
}

pub async fn remove_subscription_datetime(
    connection: MultiplexedConnection,
    client_id: &str,
) -> Result<(), RepoError> {
    del(
        connection,
        &keys::subscription_final_datetime(client_id),
    )
    .await
}
