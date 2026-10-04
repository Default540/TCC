use chrono::{DateTime, Utc};
use redis::{AsyncCommands, aio::MultiplexedConnection};

use crate::database::repository::repos::{
    error::RepoError,
    redis::shared::{SEVEN_DAYS_AT_SECONDS, refresh_cache_ttl},
};

pub async fn find_datetime_by_client_id(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<Option<DateTime<Utc>>, RepoError> {
    let final_time_path = format!("client:subscription-final-datetime:{}", client_id);

    let result: Option<i64> = redis::cmd("GET")
        .arg(&final_time_path)
        .query_async(&mut connection)
        .await?;

    match result {
        Some(timestamp) => {
            let datetime = DateTime::from_timestamp(timestamp, 0)
                .ok_or(RepoError::Other(format!("Timestamp inválido")))?
                .with_timezone(&Utc);

            refresh_cache_ttl(connection, SEVEN_DAYS_AT_SECONDS, &final_time_path).await?;
            Ok(Some(datetime))
        }
        None => Ok(None),
    }
}

pub async fn save_datetime(
    mut connection: MultiplexedConnection,
    client_id: &str,
    datetime: DateTime<Utc>,
) -> Result<(), RepoError> {
    let subscription_final_time_path = format!("client:subscription-final-datetime:{}", client_id);

    let _: () = connection
        .set_ex(
            subscription_final_time_path,
            datetime.timestamp(),
            SEVEN_DAYS_AT_SECONDS,
        )
        .await?;

    Ok(())
}

pub async fn remove_subscription_datetime(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<(), RepoError> {
    let subscription_final_time_path = format!("client:subscription-final-datetime:{}", client_id);

    let _: () = redis::cmd("DEL")
        .arg(&subscription_final_time_path)
        .query_async(&mut connection)
        .await?;

    Ok(())
}
