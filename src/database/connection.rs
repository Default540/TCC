use std::time::Duration;

use redis::{RedisResult, aio::MultiplexedConnection};
use sqlx::{Error, Pool, Postgres, postgres::PgPoolOptions};

pub async fn connection(server: &str) -> Result<Pool<Postgres>, Error> {
    let connection = PgPoolOptions::new()
        .max_connections(20)
        .min_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(server)
        .await?;

    Ok(connection)
}

pub async fn run_migrations(pool: &Pool<Postgres>) -> Result<(), Error> {
    sqlx::migrate!("./src/database/migrations").run(pool).await?;
    Ok(())
}

pub async fn cache_connection(server: &str) -> RedisResult<MultiplexedConnection> {
    let client = redis::Client::open(server)?;
    let connection = client.get_multiplexed_async_connection().await?;
    Ok(connection)
}
