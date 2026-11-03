use redis::{AsyncCommands, aio::MultiplexedConnection};

use crate::database::repository::repos::error::RepoError;
pub const SEVEN_DAYS_AT_SECONDS: u64 = 7 * 24 * 60 * 60;

pub async fn refresh_ttl(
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

pub async fn refresh_ttl_many(
    mut connection: MultiplexedConnection,
    ttl: u64,
    keys: &[String],
) -> Result<(), RepoError> {
    if keys.is_empty() {
        return Ok(());
    }

    let mut pipe = redis::pipe();
    for key in keys {
        pipe.cmd("EXPIRE").arg(key).arg(ttl);
    }
    let _: () = pipe.query_async(&mut connection).await?;

    Ok(())
}

pub async fn get_opt(mut c: MultiplexedConnection, key: &str) -> Result<Option<String>, RepoError> {
    Ok(c.get(key).await?)
}

pub async fn set_ttl(
    mut c: MultiplexedConnection,
    key: &str,
    val: &str,
    ttl: u64,
) -> Result<(), RepoError> {
    let _: () = c.set_ex(key, val, ttl).await?;
    Ok(())
}

pub async fn del(mut c: MultiplexedConnection, key: &str) -> Result<(), RepoError> {
    let _: () = c.del(key).await?;
    Ok(())
}

pub async fn get_del(mut c: MultiplexedConnection, key: &str) -> Result<Option<String>, RepoError> {
    Ok(redis::cmd("GETDEL").arg(key).query_async(&mut c).await?)
}

pub async fn save_token_pair(
    c: MultiplexedConnection,
    token_key: fn(&str) -> String,
    by_client_key: String,
    token: &str,
    client_id: &str,
    ttl: u64,
) -> Result<(), RepoError> {
    if let Some(old) = get_del(c.clone(), &by_client_key).await? {
        del(c.clone(), &token_key(&old)).await?;
    }

    let mut conn = c;
    redis::pipe()
        .atomic()
        .set_ex(token_key(token), client_id, ttl)
        .ignore()
        .set_ex(&by_client_key, token, ttl)
        .ignore()
        .query_async::<()>(&mut conn)
        .await?;
    Ok(())
}

pub async fn revoke_token_pair(
    connection: MultiplexedConnection,
    token_key: fn(&str) -> String,
    by_client_key: &str,
) -> Result<(), RepoError> {
    if let Some(old) = get_del(connection.clone(), by_client_key).await? {
        del(connection, &token_key(&old)).await?;
    }
    Ok(())
}

pub async fn consume_token_pair(
    c: MultiplexedConnection,
    token_key: fn(&str) -> String,
    by_client_key: fn(&str) -> String,
    token: &str,
) -> Result<Option<String>, RepoError> {
    let id = get_del(c.clone(), &token_key(token)).await?;
    if let Some(ref id) = id {
        del(c, &by_client_key(id)).await?;
    }
    Ok(id)
}
