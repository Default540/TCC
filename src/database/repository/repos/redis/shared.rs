use redis::aio::MultiplexedConnection;

use crate::database::repository::repos::error::RepoError;
pub const SEVEN_DAYS_AT_SECONDS: u64 = 7 * 24 * 60 * 60;

pub async fn refresh_cache_ttl(
    mut connection: MultiplexedConnection,
    ttl: u64,
    key: &str,
) -> Result<(), RepoError> {
    if key.is_empty() {
        return Ok(());
    }

    let mut pipe = redis::pipe();

    pipe.cmd("EXPIRE").arg(key).arg(ttl);

    let _: () = pipe.query_async(&mut connection).await?;

    Ok(())
}
