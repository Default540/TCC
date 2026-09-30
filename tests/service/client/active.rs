#[path = "../../common/mod.rs"]
mod common;

use common::{create_unactived_account, generate_valid_cnpj, spawn_app, spawn_app_with_state};
use reqwest::{Client, StatusCode};
use tcc::database::repository::client_repository;

#[tokio::test]
async fn test_active_invalid_token_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let active_response = client
        .get(&format!("{}/clients/active?token=invalid_token", base_url))
        .send()
        .await
        .expect("Falha ao enviar requisição de active");

    let status = active_response.status();
    let body: serde_json::Value = active_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "Esperava status 400. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}

#[tokio::test]
async fn test_active_success() {
    let (base_url, state) = spawn_app_with_state().await;
    let client = Client::new();

    let cnpj: String = generate_valid_cnpj()
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    let password = "SenhaForte123!";

    let account =
        create_unactived_account(Some(cnpj.clone()), None, password, base_url.clone()).await;

    assert_eq!(
        account["client"]["status"], "DISABLED",
        "Conta recém-criada deveria estar DISABLED. Resposta -> {}",
        account
    );

    let client_id =
        client_repository::find_id_by_cnpj(state.cache.clone(), &state.connection, &cnpj)
            .await
            .expect("Falha ao executar a consulta do id no banco")
            .expect("Cliente não encontrado para o CNPJ informado");

    let activation_token = client_repository::find_activation_token_by_id(state.cache, &client_id)
        .await
        .expect("Falha ao buscar token de ativação")
        .expect("Token de ativação não encontrado no Redis");

    let active_response = client
        .get(format!(
            "{}/clients/active?token={}",
            base_url, activation_token
        ))
        .send()
        .await
        .expect("Falha ao enviar requisição de active");

    let active_status = active_response.status();
    let active_body = active_response.text().await.unwrap();

    assert_eq!(
        active_status,
        StatusCode::OK,
        "Esperava status 200 na ativação. Resposta da API -> {}",
        active_body
    );

    let login_response = client
        .post(format!("{}/login", base_url))
        .json(&serde_json::json!({ "cnpj": cnpj, "password": password }))
        .send()
        .await
        .expect("Falha ao enviar requisição de login");

    let login_status = login_response.status();
    let login_body: serde_json::Value = login_response
        .json()
        .await
        .expect("Resposta do login não é um JSON válido");

    assert_eq!(
        login_status,
        StatusCode::OK,
        "Esperava status 200 no login. Resposta da API -> {}",
        login_body
    );

    assert_eq!(
        login_body["client"]["status"], "ACTIVE",
        "Esperava status ACTIVE após ativar. Resposta da API -> {}",
        login_body
    );
}
