use crate::{
    database::repository::{
        entities::{
            client_entity::Client as ClientEntity,
            client_abort_entity::Abort as AbortEntity,
        },
        repos::error::RepoError,
    },
    domain::models::{
        client_model::{Client as ClientModel, ClientStatus},
        client_abort_model::Abort as AbortModel,
    },
};

use chrono::{DateTime, Utc};
use sqlx::postgres::PgPool;

pub async fn find(db: &PgPool, client_id: &str) -> Result<Option<ClientEntity>, RepoError> {
    let client = sqlx::query_as!(
        ClientEntity,
        r#"
        SELECT 
            id, 
            cnpj, 
            name, 
            password, 
            email,
            public_key, 
            secret_key, 
            status AS "status!: ClientStatus", 
            created_at AS "created_at!"
        FROM clients 
        WHERE id = $1
        "#,
        client_id
    )
    .fetch_optional(db)
    .await?;

    Ok(client)
}

pub async fn find_by_cnpj(db: &PgPool, cnpj: &str) -> Result<Option<ClientEntity>, RepoError> {
    let client = sqlx::query_as!(
        ClientEntity,
        r#"
        SELECT 
            id, 
            cnpj, 
            name, 
            password, 
            email,
            public_key, 
            secret_key, 
            status AS "status!: ClientStatus", 
            created_at AS "created_at!"
        FROM clients 
        WHERE cnpj = $1
        "#,
        cnpj
    )
    .fetch_optional(db)
    .await?;

    Ok(client)
}

pub async fn find_by_email(db: &PgPool, email: &str) -> Result<Option<ClientEntity>, RepoError> {
    let client = sqlx::query_as!(
        ClientEntity,
        r#"
        SELECT 
            id, 
            cnpj, 
            name, 
            password, 
            email,
            public_key, 
            secret_key, 
            status AS "status!: ClientStatus", 
            created_at AS "created_at!"
        FROM clients 
        WHERE email = $1
        "#,
        email
    )
    .fetch_optional(db)
    .await?;

    Ok(client)
}

pub async fn find_id_by_cnpj(db: &PgPool, cnpj: &str) -> Result<Option<String>, RepoError> {
    let result = sqlx::query_scalar!(
        r#"
        SELECT id 
        FROM clients 
        WHERE cnpj = $1
        "#,
        cnpj
    )
    .fetch_optional(db)
    .await?;

    Ok(result)
}

pub async fn find_latest_abort(
    db: &PgPool,
    client_id: &str,
) -> Result<Option<AbortEntity>, RepoError> {
    let result = sqlx::query_as!(
        AbortEntity,
        r#"
        SELECT 
            id, 
            client_id, 
            abort_at, 
            closed_at, 
            created_at
        FROM client_abort
        WHERE client_id = $1
        ORDER BY abort_at DESC
        LIMIT 1
        "#,
        client_id
    )
    .fetch_optional(db)
    .await?;

    Ok(result)
}

pub async fn save(db: &PgPool, client: ClientModel) -> Result<(), RepoError> {
    sqlx::query!(
        r#"
        INSERT INTO clients (id, cnpj, name, email, password, public_key, secret_key, status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
        &client.id,
        &client.cnpj,
        &client.name,
        &client.email,
        &client.password,
        &client.public_key,
        &client.secret_key,
        client.status as ClientStatus
    )
    .execute(db)
    .await?;

    Ok(())
}



pub async fn save_abort(db: &PgPool, abort: AbortModel) -> Result<(), RepoError> {
    sqlx::query!(
        r#"
        INSERT INTO client_abort (client_id, abort_at)
        VALUES ($1, $2)
        "#,
        abort.client_id,
        abort.abort_at
    )
    .execute(db)
    .await?;

    Ok(())
}

pub async fn close_last_abort(
    db: &PgPool,
    client_id: &str,
    closed_at: DateTime<Utc>,
) -> Result<(), RepoError> {
    sqlx::query!(
        r#"
        WITH target_abort AS (
            SELECT a.client_id, a.abort_at
            FROM client_abort a
            JOIN clients c ON c.id = a.client_id
            WHERE c.id = $2 AND a.closed_at IS NULL
            ORDER BY a.abort_at DESC
            LIMIT 1
        )
        UPDATE client_abort
        SET closed_at = $1
        FROM target_abort
        WHERE client_abort.client_id = target_abort.client_id
          AND client_abort.abort_at = target_abort.abort_at
          AND client_abort.closed_at IS NULL
        "#,
        closed_at,
        client_id
    )
    .execute(db)
    .await?;

    Ok(())
}

pub async fn update(db: &PgPool, client: &ClientModel) -> Result<(), RepoError> {
    sqlx::query!(
        r#"
        UPDATE clients 
            SET 
                name = $1, 
                password = $2, 
                public_key = $3, 
                secret_key = $4, 
                status = $5
            WHERE id = $6
        "#,
        client.name,
        client.password,
        client.public_key,
        client.secret_key,
        client.status.clone() as ClientStatus,
        client.id
    )
    .execute(db)
    .await?;

    Ok(())
}

pub async fn remove(db: &PgPool, client_id: &str) -> Result<(), RepoError> {
    sqlx::query!(
        r#"
        DELETE FROM clients
        WHERE id = $1
        "#,
        client_id
    )
    .execute(db)
    .await?;

    Ok(())
}
