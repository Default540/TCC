use crate::{
    database::repository::{
        entities::client_entity::Client as ClientEntity, repos::error::RepoError,
    },
    domain::models::client_model::Client as ClientModel,
    utils::jwt,
};
use chrono::{DateTime, Utc};
use redis::{AsyncCommands, aio::MultiplexedConnection};

const REFRESH_TOKEN_EXPIRE_TIME: u64 = 60 * 60 * 2; //2h
const SEVEN_DAYS_AT_SECONDS: u64 = 7 * 24 * 60 * 60;

pub async fn find(
    mut connection: MultiplexedConnection,
    uuid: &str,
) -> Result<Option<ClientEntity>, RepoError> {
    let key = format!("client:{}", uuid);

    let client_data = connection.get::<_, Option<String>>(&key).await?;

    let client_data = match client_data {
        Some(data) => data,
        None => return Ok(None),
    };

    let client: ClientEntity = serde_json::from_str(&client_data)?;

    let mut pipe = redis::pipe();
    pipe.cmd("EXPIRE").arg(&key).arg(SEVEN_DAYS_AT_SECONDS);
    pipe.cmd("EXPIRE")
        .arg(format!("client:cnpj:{}", client.cnpj))
        .arg(SEVEN_DAYS_AT_SECONDS);
    let _: () = pipe.query_async(&mut connection).await?;

    Ok(Some(client))
}

pub async fn find_by_cnpj(
    connection: MultiplexedConnection,
    cnpj: &str,
) -> Result<Option<ClientEntity>, RepoError> {
    let uuid = find_id_by_cnpj(connection.clone(), cnpj).await?;

    match uuid {
        Some(id) => {
            let client = find(connection, &id).await?;

            Ok(client)
        }

        None => Ok(None),
    }
}

pub async fn find_by_email(
    connection: MultiplexedConnection,
    email: &str,
) -> Result<Option<ClientEntity>, RepoError> {
    let uuid = find_id_by_email(connection.clone(), email).await?;

    match uuid {
        Some(id) => {
            let client = find(connection, &id).await?;

            Ok(client)
        }

        None => Ok(None),
    }
}

pub async fn find_id_by_cnpj(
    mut connection: MultiplexedConnection,
    cnpj: &str,
) -> Result<Option<String>, RepoError> {
    let uuid: Option<String> = connection.get(format!("client:cnpj:{}", cnpj)).await?;

    let uuid = match uuid {
        Some(id) => id,
        None => return Ok(None),
    };

    Ok(Some(uuid))
}

pub async fn find_id_by_email(
    mut connection: MultiplexedConnection,
    email: &str,
) -> Result<Option<String>, RepoError> {
    let uuid: Option<String> = connection.get(format!("client:email:{}", email)).await?;

    let uuid = match uuid {
        Some(id) => id,
        None => return Ok(None),
    };

    Ok(Some(uuid))
}

pub async fn find_subscription_datetime(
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

pub async fn find_activation_token_by_id(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<Option<String>, RepoError> {
    let key = format!("client:activation-token-by-client:{}", client_id);
    let token: Option<String> = connection.get(&key).await?;

    Ok(token)
}

pub async fn find_id_and_consume_activation_token(
    mut connection: MultiplexedConnection,
    token: &str,
) -> Result<Option<String>, RepoError> {
    let key = format!("client:activation-token:{}", token);

    let client_id: Option<String> = redis::cmd("GETDEL")
        .arg(&key)
        .query_async(&mut connection)
        .await?;

    if let Some(ref id) = client_id {
        let by_client_key = format!("client:activation-token-by-client:{}", id);
        let _: () = connection.del(&by_client_key).await?;
    }

    Ok(client_id)
}

pub async fn find_id_and_consume_refresh_token(
    mut connection: MultiplexedConnection,
    client_id: &str,
    refresh_token: &str,
) -> Result<Option<String>, RepoError> {
    let token_key = format!("client:refresh-token:{}", refresh_token);
    let index_key = format!("client:sessions:{}", client_id);

    let stored_client_id: Option<String> = redis::cmd("GETDEL")
        .arg(&token_key)
        .query_async(&mut connection)
        .await?;

    if stored_client_id.is_some() {
        let _: () = connection.srem(&index_key, refresh_token).await?;
    }

    Ok(stored_client_id)
}

pub async fn find_blocked_time(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<Option<i64>, RepoError> {
    let key = format!("client:blocklist:{}", client_id);

    let value: Option<String> = connection.get(key).await?;

    Ok(value.and_then(|v| v.parse::<i64>().ok()))
}

pub async fn find_request_use_limite(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<u8, RepoError> {
    let key = format!("client:requests:{}", client_id);

    let count = redis::cmd("INCR")
        .arg(&key)
        .query_async(&mut connection)
        .await?;

    if count == 1 {
        refresh_cache_ttl(connection, SEVEN_DAYS_AT_SECONDS, &key).await?;
    }

    Ok(count)
}

async fn save(
    mut connection: MultiplexedConnection,
    client: &ClientModel,
) -> Result<(), RepoError> {
    let client_json = serde_json::to_string(client)?;

    let uuid_key = format!("client:{}", client.id);
    let _: () = connection
        .set_ex(&uuid_key, client_json, SEVEN_DAYS_AT_SECONDS)
        .await?;

    Ok(())
}

async fn save_cnpj(
    mut connection: MultiplexedConnection,
    client_id: &str,
    cnpj: &str,
) -> Result<(), RepoError> {
    let cnpj_key = format!("client:cnpj:{}", &cnpj);
    let _: () = connection
        .set_ex(&cnpj_key, client_id, SEVEN_DAYS_AT_SECONDS)
        .await?;

    Ok(())
}


async fn save_email(
    mut connection: MultiplexedConnection,
    client_id: &str,
    email: &str,
) -> Result<(), RepoError> {
    let email_key = format!("client:email:{}", &email);
    let _: () = connection
        .set_ex(&email_key, client_id, SEVEN_DAYS_AT_SECONDS)
        .await?;

    Ok(())
}


pub async fn save_client_with_email_and_cnpj(
    connection: MultiplexedConnection,
    client: &ClientModel,
) -> Result<(), RepoError> {
    save(connection.clone(), client).await?;
    save_cnpj(connection.clone(), &client.id, &client.cnpj).await?;
    save_email(connection, &client.id, &client.email).await?;
    Ok(())
}

pub async fn save_client_and_cnpj(
    connection: MultiplexedConnection,
    client: &ClientModel,
) -> Result<(), RepoError> {
    save(connection.clone(), client).await?;
    save_cnpj(connection, &client.id, &client.cnpj).await?;

    Ok(())
}

pub async fn save_client_and_email(
    connection: MultiplexedConnection,
    client: &ClientModel,
) -> Result<(), RepoError> {
    save(connection.clone(), client).await?;
    save_email(connection, &client.id, &client.email).await?;

    Ok(())
}

async fn save_session(
    mut cache: MultiplexedConnection,
    client_id: &str,
    refresh_token: &str,
) -> Result<(), RepoError> {
    let client_session_path = format!("client:sessions:{}", client_id);

    let mut pipe = redis::pipe();
    pipe.cmd("SADD")
        .arg(&client_session_path)
        .arg(refresh_token);
    pipe.cmd("EXPIRE")
        .arg(&client_session_path)
        .arg(SEVEN_DAYS_AT_SECONDS);

    let _: () = pipe.query_async(&mut cache).await?;

    Ok(())
}

pub async fn save_refresh_token(
    cache: MultiplexedConnection,
    client_id: &str,
    refresh_token: &str,
) -> Result<(), RepoError> {
    let token_key = format!("client:refresh-token:{}", refresh_token);

    let _: () = cache
        .clone()
        .set_ex(&token_key, client_id, REFRESH_TOKEN_EXPIRE_TIME)
        .await?;

    save_session(cache, client_id, refresh_token).await?;
    Ok(())
}

pub async fn save_subscription_datetime(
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

pub async fn save_id_by_active_token(
    mut connection: MultiplexedConnection,
    token: &str,
    client_id: &str,
) -> Result<(), RepoError> {
    let key = format!("client:activation-token:{}", token);

    let _: () = connection
        .set_ex(key, client_id, SEVEN_DAYS_AT_SECONDS)
        .await?;

    Ok(())
}

pub async fn save_active_token_by_id(
    mut connection: MultiplexedConnection,
    token: &str,
    client_id: &str,
) -> Result<(), RepoError> {
    let key = format!("client:activation-token-by-client:{}", client_id);

    let _: () = connection.set_ex(key, token, SEVEN_DAYS_AT_SECONDS).await?;

    Ok(())
}

pub async fn save_block_time(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<(), RepoError> {
    let key = format!("client:blocklist:{}", client_id);
    let aborted_at = Utc::now().timestamp().to_string();

    let _: () = connection
        .set_ex(key, aborted_at, jwt::JWT_EXPIRE_TIME)
        .await?;
    Ok(())
}
async fn remove_cnpj(mut connection: MultiplexedConnection, cnpj: &str) -> Result<(), RepoError> {
    let cnpj_key = format!("client:cnpj:{}", cnpj);

    let _: () = redis::cmd("DEL")
        .arg(&cnpj_key)
        .query_async(&mut connection)
        .await?;

    Ok(())
}

async fn remove_email(mut connection: MultiplexedConnection, email: &str) -> Result<(), RepoError> {
    let email_key = format!("client:email:{}", email);

    let _: () = redis::cmd("DEL")
        .arg(&email_key)
        .query_async(&mut connection)
        .await?;

    Ok(())
}

async fn remove_client(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<(), RepoError> {
    let uuid_key = format!("client:{}", client_id);

    let _: () = redis::cmd("DEL")
        .arg(&uuid_key)
        .query_async(&mut connection)
        .await?;

    Ok(())
}

pub async fn remove_by_cnpj(
    connection: MultiplexedConnection,
    cnpj: &str,
) -> Result<(), RepoError> {
    let id = find_id_by_cnpj(connection.clone(), cnpj).await?;

    if let Some(client_id) = id {
        remove_client(connection.clone(), &client_id).await?;
    }

    remove_cnpj(connection.clone(), cnpj).await?;

    Ok(())
}

pub async fn remove_by_email(
    connection: MultiplexedConnection,
    email: &str,
) -> Result<(), RepoError> {
    let id = find_id_by_email(connection.clone(), email).await?;

    if let Some(client_id) = id {
        remove_client(connection.clone(), &client_id).await?;
    }

    remove_email(connection.clone(), email).await?;

    Ok(())
}

pub async fn remove(connection: MultiplexedConnection, client_id: &str) -> Result<(), RepoError> {
    let Some(client) = find(connection.clone(), &client_id.to_string()).await? else {
        return Ok(());
    };

    remove_client(connection.clone(), client_id).await?;
    remove_cnpj(connection.clone(), &client.cnpj).await?;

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
pub async fn remove_sessions(
    mut cache: MultiplexedConnection,
    client_id: &str,
) -> Result<(), RepoError> {
    let index_key = format!("client:sessions:{}", client_id);

    let tokens: Vec<String> = cache.smembers(&index_key).await?;

    if !tokens.is_empty() {
        let mut pipe = redis::pipe();
        for token in &tokens {
            let token_key = format!("client:refresh-token:{}", token);
            pipe.cmd("DEL").arg(&token_key);
        }
        let _: () = pipe.query_async(&mut cache).await?;
    }

    let _: () = redis::cmd("DEL")
        .arg(&index_key)
        .query_async(&mut cache)
        .await?;

    Ok(())
}

pub async fn update(
    mut connection: MultiplexedConnection,
    client: &ClientModel,
) -> Result<(), RepoError> {
    let uuid_key = format!("client:{}", client.id);

    let updated_json = serde_json::to_string(client)?;

    let _: () = connection
        .set_ex(&uuid_key, updated_json, SEVEN_DAYS_AT_SECONDS)
        .await?;

    refresh_cache_ttl(
        connection,
        SEVEN_DAYS_AT_SECONDS,
        &format!("client:cnpj:{}", client.cnpj),
    )
    .await?;

    Ok(())
}

async fn refresh_cache_ttl(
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
