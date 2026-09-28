#[path = "../../common/mod.rs"]
mod common;

use tcc::{
    AppState,
    domain::{
        payloads::{req, res::ApiResponse},
        services::client_service,
    },
};
#[tokio::test]
//#[ignore = "Fault-injection: precisa de Redis real + Postgres inacessível de propósito. Rode com `cargo test -- --ignored`."]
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

    let state = AppState {
        connection: broken_connection,
        cache,
    };

    let payload = req::ClientRegisterRequest {
        name: "Empresa Teste".to_string(),
        cnpj: common::generate_valid_cnpj(),
        email: common::generate_valid_email(),
        password: "SenhaForte123!".to_string(),
    };

    let error = client_service::register(payload, state)
        .await
        .expect_err("Esperava falha, já que o Postgres é inacessível de propósito");

    let api_response: ApiResponse = error.into();

    let (status, message) = match api_response {
        ApiResponse::Error { status, error: msg } => (status, msg),
        _ => panic!("Esperava uma resposta de erro (ApiResponse::Error)"),
    };

    println!(">>> MENSAGEM RETORNADA PELA API: [{}]", message);

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    let leaks_internal_details = message.to_lowercase().contains("erro ao conectar no banco");

    assert!(
        !leaks_internal_details,
        "Atenção: A aplicação está vazando detalhes internos do banco de dados na mensagem de erro!"
    );
}
