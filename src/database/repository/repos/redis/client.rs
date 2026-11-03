use crate::{
    database::repository::{
        entities::client_entity::Client as ClientEntity,
        repos::{
            error::RepoError,
            redis::{
                keys,
                shared::{
                    SEVEN_DAYS_AT_SECONDS, consume_token_pair, del, get_del, get_opt, refresh_ttl,
                    refresh_ttl_many, revoke_token_pair, save_token_pair, set_ttl,
                },
            },
        },
    },
    domain::models::client_model::Client as ClientModel,
    utils::jwt,
};
use chrono::Utc;
use redis::{AsyncCommands, aio::MultiplexedConnection};

pub const REFRESH_TOKEN_EXPIRE_TIME: u64 = 60 * 60 * 2; //2h
pub const RESET_TOKEN_EXPIRE_TIME: u64 = 60 * 60; //1h

// ---------------------------------------------------------------------
// Tokens
// ---------------------------------------------------------------------

pub async fn find_activation_token(
    connection: MultiplexedConnection,
    client_id: &str,
) -> Result<Option<String>, RepoError> {
    get_opt(connection, &keys::id_by_activation_token(client_id)).await
}

pub async fn find_id_and_consume_activation_token(
    connection: MultiplexedConnection,
    token: &str,
) -> Result<Option<String>, RepoError> {
    consume_token_pair(
        connection,
        keys::activation_token,
        keys::id_by_activation_token,
        token,
    )
    .await
}

pub async fn find_id_and_consume_refresh_token(
    mut connection: MultiplexedConnection,
    client_id: &str,
    refresh_token: &str,
) -> Result<Option<String>, RepoError> {
    let stored_client_id = get_del(
        connection.clone(),
        &keys::id_by_refresh_token(refresh_token),
    )
    .await?;

    if stored_client_id.is_some() {
        let _: () = connection
            .srem(keys::sessions(client_id), refresh_token)
            .await?;
    }

    Ok(stored_client_id)
}

pub async fn find_id_and_consume_reset_token(
    connection: MultiplexedConnection,
    token: &str,
) -> Result<Option<String>, RepoError> {
    consume_token_pair(
        connection,
        keys::reset_token,
        keys::id_by_reset_token,
        token,
    )
    .await
}

pub async fn save_activation_token(
    connection: MultiplexedConnection,
    token: &str,
    client_id: &str,
) -> Result<(), RepoError> {
    save_token_pair(
        connection,
        keys::activation_token,
        keys::id_by_activation_token(client_id),
        token,
        client_id,
        SEVEN_DAYS_AT_SECONDS,
    )
    .await
}

pub async fn save_reset_token(
    connection: MultiplexedConnection,
    token: &str,
    client_id: &str,
) -> Result<(), RepoError> {
    save_token_pair(
        connection,
        keys::reset_token,
        keys::id_by_reset_token(client_id),
        token,
        client_id,
        RESET_TOKEN_EXPIRE_TIME,
    )
    .await
}

// ---------------------------------------------------------------------
// Sessões e bloqueio
// ---------------------------------------------------------------------

pub async fn find_blocked_time(
    connection: MultiplexedConnection,
    client_id: &str,
) -> Result<Option<i64>, RepoError> {
    let value = get_opt(connection, &keys::blocklist(client_id)).await?;

    Ok(value.and_then(|v| v.parse::<i64>().ok()))
}

pub async fn find_request_use_limit(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<u64, RepoError> {
    let key = keys::requests(client_id);

    let count: u64 = redis::cmd("INCR")
        .arg(&key)
        .query_async(&mut connection)
        .await?;

    if count == 1 {
        refresh_ttl(connection, SEVEN_DAYS_AT_SECONDS, &key).await?;
    }

    Ok(count)
}

async fn save_session(
    mut connection: MultiplexedConnection,
    client_id: &str,
    refresh_token: &str,
) -> Result<(), RepoError> {
    let sessions_key = keys::sessions(client_id);

    let mut pipe = redis::pipe();
    pipe.cmd("SADD").arg(&sessions_key).arg(refresh_token);
    pipe.cmd("EXPIRE")
        .arg(&sessions_key)
        .arg(SEVEN_DAYS_AT_SECONDS);
    let _: () = pipe.query_async(&mut connection).await?;

    Ok(())
}

pub async fn save_refresh_token(
    connection: MultiplexedConnection,
    client_id: &str,
    refresh_token: &str,
) -> Result<(), RepoError> {
    set_ttl(
        connection.clone(),
        &keys::id_by_refresh_token(refresh_token),
        client_id,
        REFRESH_TOKEN_EXPIRE_TIME,
    )
    .await?;

    save_session(connection, client_id, refresh_token).await
}

pub async fn save_block_time(
    connection: MultiplexedConnection,
    client_id: &str,
) -> Result<(), RepoError> {
    let aborted_at = Utc::now().timestamp().to_string();

    set_ttl(
        connection,
        &keys::blocklist(client_id),
        &aborted_at,
        jwt::JWT_EXPIRE_TIME,
    )
    .await
}

pub async fn remove_sessions(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<(), RepoError> {
    let sessions_key = keys::sessions(client_id);

    let tokens: Vec<String> = connection.smembers(&sessions_key).await?;

    if !tokens.is_empty() {
        let mut pipe = redis::pipe();
        for token in &tokens {
            pipe.cmd("DEL").arg(keys::id_by_refresh_token(token));
        }
        let _: () = pipe.query_async(&mut connection).await?;
    }

    del(connection, &sessions_key).await
}

// ---------------------------------------------------------------------
// cliente
// ---------------------------------------------------------------------

async fn find_by_index(
    c: MultiplexedConnection,
    index_key: String,
) -> Result<Option<ClientEntity>, RepoError> {
    match get_opt(c.clone(), &index_key).await? {
        Some(id) => find(c, &id).await,
        None => Ok(None),
    }
}

pub async fn find(
    connection: MultiplexedConnection,
    uuid: &str,
) -> Result<Option<ClientEntity>, RepoError> {
    let key = keys::client(uuid);

    let Some(data) = get_opt(connection.clone(), &key).await? else {
        return Ok(None);
    };

    let client: ClientEntity = serde_json::from_str(&data)?;

    refresh_ttl_many(
        connection,
        SEVEN_DAYS_AT_SECONDS,
        &[
            key,
            keys::id_by_cnpj(&client.cnpj),
            keys::id_by_email(&client.email),
        ],
    )
    .await?;

    Ok(Some(client))
}

pub async fn find_by_cnpj(
    connection: MultiplexedConnection,
    cnpj: &str,
) -> Result<Option<ClientEntity>, RepoError> {
    find_by_index(connection, keys::id_by_cnpj(cnpj)).await
}

pub async fn find_by_email(
    connection: MultiplexedConnection,
    email: &str,
) -> Result<Option<ClientEntity>, RepoError> {
    find_by_index(connection, keys::id_by_email(email)).await
}

pub async fn find_id_by_cnpj(
    connection: MultiplexedConnection,
    cnpj: &str,
) -> Result<Option<String>, RepoError> {
    get_opt(connection, &keys::id_by_cnpj(cnpj)).await
}

pub async fn find_id_by_email(
    connection: MultiplexedConnection,
    email: &str,
) -> Result<Option<String>, RepoError> {
    get_opt(connection, &keys::id_by_email(email)).await
}

pub async fn save(
    mut connection: MultiplexedConnection,
    client: &ClientModel,
) -> Result<(), RepoError> {
    let client_json = serde_json::to_string(client)?;

    let mut pipe = redis::pipe();
    pipe.atomic()
        .cmd("SET")
        .arg(keys::client(&client.id))
        .arg(client_json)
        .arg("EX")
        .arg(SEVEN_DAYS_AT_SECONDS)
        .ignore()
        .cmd("SET")
        .arg(keys::id_by_cnpj(&client.cnpj))
        .arg(&client.id)
        .arg("EX")
        .arg(SEVEN_DAYS_AT_SECONDS)
        .ignore()
        .cmd("SET")
        .arg(keys::id_by_email(&client.email))
        .arg(&client.id)
        .arg("EX")
        .arg(SEVEN_DAYS_AT_SECONDS)
        .ignore();
    let _: () = pipe.query_async(&mut connection).await?;

    Ok(())
}

pub async fn remove(connection: MultiplexedConnection, client_id: &str) -> Result<(), RepoError> {
    if let Some(client) = find(connection.clone(), client_id).await? {
        del(connection.clone(), &keys::id_by_cnpj(&client.cnpj)).await?;
        del(connection.clone(), &keys::id_by_email(&client.email)).await?;
    }

    del(connection.clone(), &keys::client(client_id)).await?;

    revoke_token_pair(
        connection.clone(),
        keys::activation_token,
        &keys::id_by_activation_token(client_id),
    )
    .await?;
    revoke_token_pair(
        connection.clone(),
        keys::reset_token,
        &keys::id_by_reset_token(client_id),
    )
    .await?;

    remove_sessions(connection, client_id).await
}
