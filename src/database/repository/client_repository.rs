use crate::{
    database::repository::{
        entities::{
            client_entity::Client as ClientEntity,
            client_subscription_abort_entity::Abort as AbortEntity,
            client_subscription_entity::Subscription as SubscriptionEntity,
        }, repos::{client_postgres_repository, client_redis_repository, error::RepoError},
    }, domain::models::{
        client_model::Client as ClientModel, client_subscription_abort_model::Abort as AbortModel,
        client_subscription_model::Subscription as SubscriptionModel,
    },
};
use chrono::{DateTime, Utc};
use redis::aio::MultiplexedConnection;
use sqlx::PgPool;

pub async fn find(
    cache: MultiplexedConnection,
    db: &PgPool,
    uuid: &String,
) -> Result<Option<ClientEntity>, RepoError> {

    if let Some(client) = client_redis_repository::find(cache.clone(), uuid).await? {
        return Ok(Some(client));
    }

    let Some(client) = client_postgres_repository::find(db, uuid).await? else {
        return Ok(None);
    };

    client_redis_repository::remove_by_cnpj(cache.clone(), &client.cnpj).await?;
    client_redis_repository::save_client_and_cnpj(cache, &client.clone().into()).await?;

    Ok(Some(client))

    // match client_redis_repository::find(cache.clone(), uuid).await {
    //     Ok(Some(client)) => return Ok(Some(client)),

    //     Ok(None) => match client_postgres_repository::find(db, uuid).await {
    //         Ok(Some(client)) => {
    //             client_redis_repository::remove_by_cnpj(
    //                 cache.clone(),
    //                 &client.cnpj,
    //             )
    //             .await?;
    //             client_redis_repository::save_client_and_cnpj(cache, &client.clone().into())
    //                 .await?;

    //             return Ok(Some(client));
    //         }

    //         Ok(None) => return Ok(None),

    //         Err(err) => return Err(err),
    //     },

    //     Err(err) => return Err(err),
    // }
}

pub async fn find_by_cnpj(
    cache: MultiplexedConnection,
    db: &PgPool,
    cnpj: &str,
) -> Result<Option<ClientEntity>, RepoError> {
    
    if let Some(client) = client_redis_repository::find_by_cnpj(cache.clone(), cnpj).await? {
        return Ok(Some(client));
    }

    // 2. Se não achou no cache, busca no Postgres (propagando erros com ?)
    let Some(client) = client_postgres_repository::find_by_cnpj(db, cnpj).await? else {
        return Ok(None);
    };

    // 3. Se achou no Postgres, atualiza o cache para próximas consultas
    client_redis_repository::remove_by_cnpj(cache.clone(), &client.cnpj).await?;
    client_redis_repository::save_client_and_cnpj(cache, &client.clone().into()).await?;

    Ok(Some(client))
    
    // match client_redis_repository::find_by_cnpj(cache.clone(), cnpj).await {
    //     Ok(Some(client)) => return Ok(Some(client)),

    //     Ok(None) => match client_postgres_repository::find_by_cnpj(db, cnpj).await {
    //         Ok(Some(client)) => {
    //             client_redis_repository::remove_by_cnpj(
    //                 cache.clone(),
    //                 &client.cnpj,
    //             )
    //             .await?;
    //             client_redis_repository::save_client_and_cnpj(cache, &client.clone().into())
    //                 .await?;

    //             return Ok(Some(client));
    //         }

    //         Ok(None) => return Ok(None),

    //         Err(err) => return Err(format!("Erro no Banco Postgres: {:?}", err)),
    //     },

    //     Err(err) => return Err(format!("Erro no cache Redis: {:?}", err)),
    // }
}

pub async fn find_by_email(
    cache: MultiplexedConnection,
    db: &PgPool,
    email: &str,
) -> Result<Option<ClientEntity>, RepoError> {

    return Err(RepoError::NotFound("awdwd".to_string()))
}

pub async fn find_id_by_cnpj(
    cache: MultiplexedConnection,
    db: &PgPool,
    cnpj: &str,
) -> Result<Option<String>, RepoError> {

    if let Some(uuid) = client_redis_repository::find_id_by_cnpj(cache, cnpj).await? {
        return Ok(Some(uuid));
    }

    // 2. Se não achou no cache, retorna diretamente o resultado do Postgres (propagando o erro com ?)
    client_postgres_repository::find_id_by_cnpj(db, cnpj).await
    
    // match client_redis_repository::find_id_by_cnpj(cache.clone(), cnpj).await {
    //     Ok(Some(uuid)) => return Ok(Some(uuid)),

    //     Ok(None) => match client_postgres_repository::find_id_by_cnpj(db, cnpj).await {
    //         Ok(Some(uuid)) => return Ok(Some(uuid)),

    //         Ok(None) => return Ok(None),

    //         Err(err) => return Err(format!("Erro no Banco Postgres: {:?}", err)),
    //     },

    //     Err(err) => return Err(format!("Erro no cache Redis: {:?}", err)),
    // }
}

pub async fn find_subscription(
    db: &PgPool,
    uuid: &str,
) -> Result<Option<SubscriptionEntity>, RepoError> {
    client_postgres_repository::find_subscription(db, uuid).await
}

pub async fn find_active_subscription(
    db: &PgPool,
    uuid: &str
) -> Result<Option<SubscriptionEntity>, RepoError>{
    client_postgres_repository::find_active_subscription(db, uuid).await
}

pub async fn find_subscription_datetime(
    cache: MultiplexedConnection,
    db: &PgPool,
    uuid: &str,
) -> Result<Option<DateTime<Utc>>, RepoError> {
    if let Some(datetime) = client_redis_repository::find_subscription_datetime(cache.clone(), uuid).await? {
        return Ok(Some(datetime));
    }

    // 2. Se não achou no cache, busca no Postgres (propagando o erro automaticamente)
    let Some(datetime) = client_postgres_repository::find_subscription_datetime(db, uuid).await? else {
        return Ok(None);
    };

    // 3. Se achou no Postgres, salva no cache para as próximas consultas e retorna
    client_redis_repository::save_subscription_datetime(cache, uuid, datetime).await?;

    Ok(Some(datetime))
    
    // match client_redis_repository::find_subscription_datetime(cache.clone(), uuid).await {
    //     Ok(Some(datetime)) => {
    //         return Ok(Some(datetime));
    //     }

    //     Ok(None) => match client_postgres_repository::find_subscription_datetime(db, uuid).await {
    //         Ok(Some(datetime)) => {
    //             client_redis_repository::save_subscription_datetime(cache, uuid, datetime).await?;
    //             return Ok(Some(datetime));
    //         }

    //         Ok(None) => return Ok(None),

    //         Err(err) => return Err(format!("Erro no Banco Postgres: {:?}", err)),
    //     },

    //     Err(err) => return Err(format!("Erro no cache Redis: {:?}", err)),
    // }
}

pub async fn find_last_abort(
    db: &PgPool,
    subscription_id: &str,
) -> Result<Option<AbortEntity>, RepoError> {
    client_postgres_repository::find_latest_abort(db, subscription_id).await
}

pub async fn find_id_and_consume_refresh_token(
    cache: MultiplexedConnection,
    uuid: &str,
    refresh_token: &str,
) -> Result<Option<String>, RepoError> {
    client_redis_repository::find_id_and_consume_refresh_token(cache.clone(), uuid, refresh_token).await
}

pub async fn find_blocked_time(
    cache: MultiplexedConnection,
    uuid: &str,
) -> Result<Option<i64>, RepoError> {
    client_redis_repository::find_blocked_time(cache, uuid).await
}

pub async fn find_request_use_limite(
    cache: MultiplexedConnection,
    uuid: &str
) -> Result<u8, RepoError>{
    client_redis_repository::find_request_use_limite(cache, uuid).await
}

pub async fn save(
    cache: MultiplexedConnection,
    db: &PgPool,
    client: ClientModel,
) -> Result<(), RepoError> {
    client_postgres_repository::save(db, client.clone()).await?;
    client_redis_repository::save_client_and_cnpj(cache, &client).await?;

    Ok(())
}

pub async fn save_refresh_token(
    cache: MultiplexedConnection,
    uuid: &str,
    refresh_token: &str,
) -> Result<(), RepoError> {
    client_redis_repository::save_refresh_token(cache, uuid, refresh_token).await?;
    Ok(())
}

pub async fn save_subscription(
    cache: MultiplexedConnection,
    db: &PgPool,
    client_subscription: SubscriptionModel,
) -> Result<(), RepoError> {
    client_postgres_repository::save_subscription(db, client_subscription.clone()).await?;

    client_redis_repository::save_subscription_datetime(
        cache,
        &client_subscription.client_id,
        client_subscription.expires_at,
    )
    .await?;
    Ok(())
}

pub async fn remove_sessions(cache: MultiplexedConnection, uuid: &str) -> Result<(), RepoError> {
    client_redis_repository::remove_sessions(cache, uuid).await?;

    Ok(())
}

pub async fn update(
    cache: MultiplexedConnection,
    db: &PgPool,
    client: &ClientModel,
) -> Result<(), RepoError> {
    client_postgres_repository::update(db, client).await?;
    client_redis_repository::update(cache, client).await?;
    Ok(())
}

pub async fn update_subscription_expires_at(
    db: &PgPool,
    subscription_id: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), RepoError> {
    client_postgres_repository::update_subscription_expires_at(db, subscription_id, expires_at)
        .await?;

    Ok(())
}

pub async fn save_block_time(cache: MultiplexedConnection, uuid: &str) -> Result<(), RepoError> {
    client_redis_repository::save_block_time(cache, uuid).await?;
    Ok(())
}
pub async fn save_abort(db: &PgPool, client_subscription_id: String) -> Result<(), RepoError> {
    let abort = AbortModel::open(client_subscription_id, Utc::now());
    client_postgres_repository::save_abort(db, abort).await
}

pub async fn close_last_abort(
    cache: MultiplexedConnection,
    db: &PgPool,
    client_id: &str,
) -> Result<(), RepoError> {
    client_postgres_repository::close_last_abort(db, client_id, Utc::now()).await?;
    client_redis_repository::remove_subscription_datetime(cache, client_id).await?;

    Ok(())
}

pub async fn remove(
    cache: MultiplexedConnection,
    db: &PgPool,
    client_id: &str
) -> Result<(), RepoError> {

    client_redis_repository::remove_sessions(cache.clone(), client_id).await?;
    client_redis_repository::remove_subscription_datetime(cache.clone(), client_id).await?;
    client_redis_repository::remove(cache, client_id).await?;
    client_postgres_repository::remove(db, client_id).await?;

    Ok(())
}