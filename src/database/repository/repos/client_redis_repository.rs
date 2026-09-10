use crate::{
    database::repository::entities::client_entity::Client as ClientEntity,
    domain::models::client_model::Client as ClientModel, utils::jwt,
};
use chrono::{DateTime, Utc};
use redis::{AsyncCommands, aio::MultiplexedConnection};

const REFRESH_TOKEN_EXPIRE_TIME: u64 = 60 * 60 * 2; //2h
const SEVEN_DAYS_AT_SECONDS: u64 = 7 * 24 * 60 * 60;

pub async fn find(
    mut connection: MultiplexedConnection,
    uuid: &str,
) -> Result<Option<ClientEntity>, String> {
    let key = format!("client:{}", uuid);

    let client_data = connection
        .get::<_, Option<String>>(&key)
        .await
        .map_err(|e| format!("Erro no GET Cliente Dados: {}", e))?;

    let client_data = match client_data {
        Some(data) => data,
        None => return Ok(None),
    };

    let client: ClientEntity = serde_json::from_str(&client_data)
        .map_err(|e| format!("Erro ao processar dados do cliente: {}", e))?;

    refresh_cache_ttl(connection.clone(), SEVEN_DAYS_AT_SECONDS, &key).await?;
    refresh_cache_ttl(
        connection,
        SEVEN_DAYS_AT_SECONDS,
        &format!("client:cnpj:{}", client.cnpj),
    )
    .await?;

    Ok(Some(client))
}

pub async fn find_by_cnpj(
    connection: MultiplexedConnection,
    cnpj: &str,
) -> Result<Option<ClientEntity>, String> {
    let uuid = find_id_by_cnpj(connection.clone(), cnpj).await?;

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
) -> Result<Option<String>, String> {
    let uuid: Option<String> = connection
        .get(format!("client:cnpj:{}", cnpj))
        .await
        .map_err(|e| format!("Erro no GET CNPJ: {}", e))?;

    let uuid = match uuid {
        Some(id) => id,
        None => return Ok(None),
    };

    Ok(Some(uuid))
}

pub async fn find_subscription_datetime(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<Option<DateTime<Utc>>, String> {
    let final_time_path = format!("client:subscription-final-datetime:{}", client_id);

    let result: Option<i64> = redis::cmd("GET")
        .arg(&final_time_path)
        .query_async(&mut connection)
        .await
        .map_err(|err| format!("Erro de I/O no Redis: {}", err))?;

    match result {
        Some(timestamp) => {
            let datetime = DateTime::from_timestamp(timestamp, 0)
                .ok_or_else(|| "Timestamp inválido no Redis".to_string())?
                .with_timezone(&Utc);

            refresh_cache_ttl(connection, SEVEN_DAYS_AT_SECONDS, &final_time_path).await?;
            Ok(Some(datetime))
        }
        None => Ok(None),
    }
}

pub async fn find_id_and_consume_refresh_token(
    mut connection: MultiplexedConnection,
    client_id: &str,
    refresh_token: &str,
) -> Result<Option<String>, String> {
    let token_key = format!("client:refresh-token:{}", refresh_token);
    let index_key = format!("client:sessions:{}", client_id);

    let stored_client_id: Option<String> = redis::cmd("GETDEL")
        .arg(&token_key)
        .query_async(&mut connection)
        .await
        .map_err(|e| format!("Erro ao consumir refresh token: {}", e))?;

    if stored_client_id.is_some() {
        let _: () = connection
            .srem(&index_key, refresh_token)
            .await
            .map_err(|e| format!("Erro ao limpar índice de sessões: {}", e))?;
    }

    Ok(stored_client_id)
}

pub async fn find_blocked_time(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<Option<i64>, String> {
    let key = format!("client:blocklist:{}", client_id);

    let value: Option<String> = connection
        .get(key)
        .await
        .map_err(|e| format!("Erro ao verificar blocklist: {}", e))?;

    Ok(value.and_then(|v| v.parse::<i64>().ok()))
}


pub async fn find_request_use_limite(
    mut connection: MultiplexedConnection, 
    client_id: &str
) -> Result<u8, String> {
    let key = format!("client:requests:{}", client_id);

    let count = redis::cmd("INCR")
        .arg(&key)
        .query_async(&mut connection)
        .await
        .map_err(|e| e.to_string())?;

    if count == 1 {
        refresh_cache_ttl(connection, SEVEN_DAYS_AT_SECONDS, &key).await?;
    }

    Ok(count)
}

async fn save(mut connection: MultiplexedConnection, client: &ClientModel) -> Result<(), String> {
    let client_json =
        serde_json::to_string(client).map_err(|err| format!("Erro ao gerar Json: {}", err))?;

    let uuid_key = format!("client:{}", client.id);
    let _: () = connection
        .set_ex(&uuid_key, client_json, SEVEN_DAYS_AT_SECONDS)
        .await
        .map_err(|err| format!("Erro ao salvar dados do cliente no Redis: {}", err))?;

    Ok(())
}

async fn save_cnpj(
    mut connection: MultiplexedConnection,
    client_id: &str,
    cnpj: &str,
) -> Result<(), String> {
    let cnpj_key = format!("client:cnpj:{}", &cnpj);
    let _: () = connection
        .set_ex(&cnpj_key, client_id, SEVEN_DAYS_AT_SECONDS)
        .await
        .map_err(|err| format!("Erro ao criar índice de CNPJ no Redis: {}", err))?;

    Ok(())
}

pub async fn save_client_and_cnpj(
    connection: MultiplexedConnection,
    client: &ClientModel,
) -> Result<(), String> {
    save(connection.clone(), client).await?;
    save_cnpj(connection, &client.id, &client.cnpj).await?;

    Ok(())
}

async fn save_session(
    mut cache: MultiplexedConnection,
    client_id: &str,
    refresh_token: &str,
) -> Result<(), String> {
    let client_session_path = format!("client:sessions:{}", client_id);

    let mut pipe = redis::pipe();
    pipe.cmd("SADD")
        .arg(&client_session_path)
        .arg(refresh_token);
    pipe.cmd("EXPIRE")
        .arg(&client_session_path)
        .arg(SEVEN_DAYS_AT_SECONDS);

    let _: () = pipe
        .query_async(&mut cache)
        .await
        .map_err(|e| format!("Erro ao salvar sessão do cliente: {}", e))?;

    Ok(())
}

pub async fn save_refresh_token(
    cache: MultiplexedConnection,
    client_id: &str,
    refresh_token: &str,
) -> Result<(), String> {
    let token_key = format!("client:refresh-token:{}", refresh_token);

    let _: () = cache
        .clone()
        .set_ex(&token_key, client_id, REFRESH_TOKEN_EXPIRE_TIME) // fixo, nunca renovado depois
        .await
        .map_err(|e| format!("Erro ao salvar refresh token: {}", e))?;

    save_session(cache, client_id, refresh_token).await?;
    Ok(())
}

pub async fn save_subscription_datetime(
    mut connection: MultiplexedConnection,
    client_id: &str,
    datetime: DateTime<Utc>,
) -> Result<(), String> {
    let subscription_final_time_path = format!("client:subscription-final-datetime:{}", client_id);

    let _: () = connection
        .set_ex(
            subscription_final_time_path,
            datetime.timestamp(),
            SEVEN_DAYS_AT_SECONDS,
        )
        .await
        .map_err(|err| format!("Erro ao salvar o subscription final time: {}", err))?;

    Ok(())
}

pub async fn save_block_time(
    mut connection: MultiplexedConnection,
    client_id: &str,
) -> Result<(), String> {
    let key = format!("client:blocklist:{}", client_id);
    let aborted_at = Utc::now().timestamp().to_string();

    let _: () = connection
        .set_ex(key, aborted_at, jwt::JWT_EXPIRE_TIME)
        .await
        .map_err(|e| format!("Erro ao bloquear cliente: {}", e))?;
    Ok(())
}
async fn remove_cnpj(mut connection: MultiplexedConnection, cnpj: &str) -> Result<(), String> {
    let cnpj_key = format!("client:cnpj:{}", cnpj);

    let _: () = redis::cmd("DEL")
        .arg(&cnpj_key)
        .query_async(&mut connection)
        .await
        .map_err(|err| format!("Erro ao tentar deletar o CNPJ: {}", err))?;

    Ok(())
}

async fn remove_client(mut connection: MultiplexedConnection, client_id: &str) -> Result<(), String> {
    let uuid_key = format!("client:{}", client_id);

    let _: () = redis::cmd("DEL")
        .arg(&uuid_key)
        .query_async(&mut connection)
        .await
        .map_err(|err| format!("Erro ao tentar deletar o cliente: {}", err))?;

    Ok(())
}

pub async fn remove_by_cnpj(
    connection: MultiplexedConnection,
    cnpj: &str,
) -> Result<(), String> {
    let id = find_id_by_cnpj(connection.clone(), cnpj).await?;

    if let Some(client_id) = id {
        remove_client(connection.clone(), &client_id).await?;
    }

    remove_cnpj(connection.clone(), cnpj).await?;

    Ok(())
}

pub async fn remove(
    connection: MultiplexedConnection,
    client_id: &str,
) -> Result<(), String> {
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
) -> Result<(), String> {
    let subscription_final_time_path = format!("client:subscription-final-datetime:{}", client_id);

    let _: () = redis::cmd("DEL")
        .arg(&subscription_final_time_path)
        .query_async(&mut connection)
        .await
        .map_err(|err| format!("Erro ao tentar deletar o subscription final time: {}", err))?;

    Ok(())
}
pub async fn remove_sessions(
    mut cache: MultiplexedConnection,
    client_id: &str,
) -> Result<(), String> {
    let index_key = format!("client:sessions:{}", client_id);

    let tokens: Vec<String> = cache
        .smembers(&index_key)
        .await
        .map_err(|e| format!("Erro ao listar sessões para abort: {}", e))?;

    if !tokens.is_empty() {
        let mut pipe = redis::pipe();
        for token in &tokens {
            let token_key = format!("client:refresh-token:{}", token);
            pipe.cmd("DEL").arg(&token_key);
        }
        let _: () = pipe
            .query_async(&mut cache)
            .await
            .map_err(|e| format!("Erro ao remover tokens no abort: {}", e))?;
    }

    let _: () = redis::cmd("DEL")
        .arg(&index_key)
        .query_async(&mut cache)
        .await
        .map_err(|e| format!("Erro ao remover índice de sessões: {}", e))?;

    Ok(())
}

pub async fn update(
    mut connection: MultiplexedConnection,
    client: &ClientModel,
) -> Result<(), String> {
    let uuid_key = format!("client:{}", client.id);

    let updated_json = serde_json::to_string(client)
        .map_err(|err| format!("Erro ao tentar transformar o cliente em Json: {}", err))?;

    let _: () = connection
        .set_ex(&uuid_key, updated_json, SEVEN_DAYS_AT_SECONDS)
        .await
        .map_err(|err| format!("Erro ao tentar atualizar o cliente: {}", err))?;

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
) -> Result<(), String> {
    if key.is_empty() {
        return Ok(());
    }

    let mut pipe = redis::pipe();

    pipe.cmd("EXPIRE").arg(key).arg(ttl);

    let _: () = pipe
        .query_async(&mut connection)
        .await
        .map_err(|e| format!("Erro no banco redis: {}", e))?;

    Ok(())
}
