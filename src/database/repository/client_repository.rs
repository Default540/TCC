use crate::{
    database::repository::{
        entities::{
            client_abort_entity::Abort as AbortEntity, client_entity::Client as ClientEntity,
        },
        repos::{
            error::RepoError, postgres::client as client_postgres, redis::client as client_redis,
            redis::client_subscription as client_subscription_redis,
        },
    },
    domain::models::{
        client_abort_model::Abort as AbortModel, client_model::Client as ClientModel,
    },
};
use chrono::Utc;
use redis::aio::MultiplexedConnection;
use sqlx::PgPool;

pub async fn find(
    cache: MultiplexedConnection,
    db: &PgPool,
    uuid: &String,
) -> Result<Option<ClientEntity>, RepoError> {
    if let Some(client) = client_redis::find(cache.clone(), uuid).await? {
        return Ok(Some(client));
    }

    let Some(client) = client_postgres::find(db, uuid).await? else {
        return Ok(None);
    };

    client_redis::remove_by_cnpj(cache.clone(), &client.cnpj).await?;
    client_redis::save_client_and_cnpj(cache, &client.clone().into()).await?;

    Ok(Some(client))
}

pub async fn find_by_cnpj(
    cache: MultiplexedConnection,
    db: &PgPool,
    cnpj: &str,
) -> Result<Option<ClientEntity>, RepoError> {
    if let Some(client) = client_redis::find_by_cnpj(cache.clone(), cnpj).await? {
        return Ok(Some(client));
    }

    let Some(client) = client_postgres::find_by_cnpj(db, cnpj).await? else {
        return Ok(None);
    };

    client_redis::remove_by_cnpj(cache.clone(), &client.cnpj).await?;
    client_redis::save_client_and_cnpj(cache, &client.clone().into()).await?;

    Ok(Some(client))
}

pub async fn find_by_email(
    cache: MultiplexedConnection,
    db: &PgPool,
    email: &str,
) -> Result<Option<ClientEntity>, RepoError> {
    if let Some(client) = client_redis::find_by_email(cache.clone(), email).await? {
        return Ok(Some(client));
    }

    let Some(client) = client_postgres::find_by_email(db, email).await? else {
        return Ok(None);
    };

    client_redis::remove_by_email(cache.clone(), &client.email).await?;
    client_redis::save_client_and_email(cache, &client.clone().into()).await?;

    Ok(Some(client))
}

pub async fn find_id_by_cnpj(
    cache: MultiplexedConnection,
    db: &PgPool,
    cnpj: &str,
) -> Result<Option<String>, RepoError> {
    if let Some(uuid) = client_redis::find_id_by_cnpj(cache, cnpj).await? {
        return Ok(Some(uuid));
    }

    client_postgres::find_id_by_cnpj(db, cnpj).await
}

pub async fn find_id_and_consume_active_token(
    cache: MultiplexedConnection,
    token: &str,
) -> Result<Option<String>, RepoError> {
    client_redis::find_id_and_consume_activation_token(cache, token).await
}

pub async fn find_activation_token_by_id(
    cache: MultiplexedConnection,
    client_id: &str,
) -> Result<Option<String>, RepoError> {
    client_redis::find_activation_token_by_id(cache, client_id).await
}

pub async fn find_last_abort(db: &PgPool, uuid: &str) -> Result<Option<AbortEntity>, RepoError> {
    client_postgres::find_latest_abort(db, uuid).await
}

pub async fn find_id_and_consume_refresh_token(
    cache: MultiplexedConnection,
    uuid: &str,
    refresh_token: &str,
) -> Result<Option<String>, RepoError> {
    client_redis::find_id_and_consume_refresh_token(cache.clone(), uuid, refresh_token).await
}

pub async fn find_id_and_consume_reset_token(
    cache: MultiplexedConnection,
    uuid: &str,
) -> Result<Option<String>, RepoError> {
    client_redis::find_id_and_consume_reset_token(cache, uuid).await
}

pub async fn find_blocked_time(
    cache: MultiplexedConnection,
    uuid: &str,
) -> Result<Option<i64>, RepoError> {
    client_redis::find_blocked_time(cache, uuid).await
}

pub async fn find_request_use_limit(
    cache: MultiplexedConnection,
    uuid: &str,
) -> Result<u8, RepoError> {
    client_redis::find_request_use_limit(cache, uuid).await
}

pub async fn save(
    cache: MultiplexedConnection,
    db: &PgPool,
    client: ClientModel,
) -> Result<(), RepoError> {
    client_postgres::save(db, client.clone()).await?;
    client_redis::save_client_with_email_and_cnpj(cache, &client).await?;

    Ok(())
}

pub async fn save_refresh_token(
    cache: MultiplexedConnection,
    uuid: &str,
    refresh_token: &str,
) -> Result<(), RepoError> {
    client_redis::save_refresh_token(cache, uuid, refresh_token).await?;
    Ok(())
}

pub async fn save_active_token(
    cache: MultiplexedConnection,
    token: &str,
    client_id: &str,
) -> Result<(), RepoError> {
    client_redis::save_id_by_active_token(cache.clone(), token, client_id).await?;
    client_redis::save_active_token_by_id(cache, token, client_id).await?;
    Ok(())
}

pub async fn save_reset_token(
    cache: MultiplexedConnection,
    token: &str,
    client_id: &str,
) -> Result<(), RepoError> {
    client_redis::save_id_by_reset_token(cache.clone(), token, client_id).await?;
    client_redis::save_reset_token_by_id(cache, token, client_id).await?;
    Ok(())
}

pub async fn save_block_time(cache: MultiplexedConnection, uuid: &str) -> Result<(), RepoError> {
    client_redis::save_block_time(cache, uuid).await?;
    Ok(())
}
pub async fn save_abort(db: &PgPool, client_subscription_id: &str) -> Result<(), RepoError> {
    let abort = AbortModel::open(client_subscription_id.to_string(), Utc::now());
    client_postgres::save_abort(db, abort).await
}

pub async fn update(
    cache: MultiplexedConnection,
    db: &PgPool,
    client: &ClientModel,
) -> Result<(), RepoError> {
    client_postgres::update(db, client).await?;
    client_redis::update(cache, client).await?;
    Ok(())
}

pub async fn close_last_abort(
    cache: MultiplexedConnection,
    db: &PgPool,
    client_id: &str,
) -> Result<(), RepoError> {
    client_postgres::close_last_abort(db, client_id, Utc::now()).await?;
    client_subscription_redis::remove_subscription_datetime(cache, client_id).await?;

    Ok(())
}

pub async fn remove(
    cache: MultiplexedConnection,
    db: &PgPool,
    client_id: &str,
) -> Result<(), RepoError> {
    client_redis::remove_sessions(cache.clone(), client_id).await?;
    client_subscription_redis::remove_subscription_datetime(cache.clone(), client_id).await?;
    client_redis::remove(cache, client_id).await?;
    client_postgres::remove(db, client_id).await?;

    Ok(())
}

pub async fn remove_sessions(cache: MultiplexedConnection, uuid: &str) -> Result<(), RepoError> {
    client_redis::remove_sessions(cache, uuid).await?;
    Ok(())
}
