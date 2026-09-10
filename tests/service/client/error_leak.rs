#[path = "../../common/mod.rs"]
mod common;

use tcc::{AppState, domain::payloads::req, domain::services::client_service};
#[tokio::test]
#[ignore = "Fault-injection: precisa de Redis real + Postgres inacessível de propósito. Rode com `cargo test -- --ignored`."]
async fn test_register_leaks_internal_db_error_today() {
    dotenvy::from_filename(".env.dev").ok();

    let cache_url = std::env::var("REDIS_URL").expect("REDIS_URL não definida no .env.dev");
    let cache = tcc::database::connection::cache_connection(&cache_url)
        .await
        .expect("Não foi possível conectar ao Redis (necessário mesmo para este teste)");

    let broken_connection = sqlx::Pool::<sqlx::Postgres>::connect_lazy(
        "postgres://usuario_invalido:senha_invalida@127.0.0.1:1/banco_inexistente",
    )
    .expect("connect_lazy não deveria falhar na criação do pool (a conexão real só acontece na 1ª query)");

    let state = AppState { connection: broken_connection, cache };

    let payload = req::ClientRegisterRequest {
        name: "Empresa Teste".to_string(),
        cnpj: common::generate_valid_cnpj(),
        password: "SenhaForte123!".to_string(),
    };

    let (status, message) = client_service::register(payload, state)
        .await
        .expect_err("Esperava falha, já que o Postgres é inacessível de propósito");

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    let leaks_internal_details = message.to_lowercase().contains("erro ao conectar no banco");

    assert!(
        leaks_internal_details,
        "Se esta asserção falhar, o vazamento pode já ter sido corrigido — nesse caso, \
         inverta para `!leaks_internal_details` e remova o #[ignore]."
    );
}