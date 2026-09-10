use redis::{RedisResult, aio::MultiplexedConnection};
use sqlx::{Error, Pool, Postgres};

pub async fn connection(server: &str) -> Result<Pool<Postgres>, Error> {
    let connection = Pool::<Postgres>::connect(server).await?;
    Ok(connection)
}

pub async fn cache_connection(server: &str) -> RedisResult<MultiplexedConnection> {
    let client = redis::Client::open(server)?;
    let connection = client.get_multiplexed_async_connection().await?;
    Ok(connection)
}
