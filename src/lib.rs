pub mod controller;
pub mod database;
pub mod domain;
pub mod routes;
pub mod utils;

#[derive(Clone)]
pub struct AppState {
    pub connection: sqlx::Pool<sqlx::Postgres>,
    pub cache: redis::aio::MultiplexedConnection,
}
