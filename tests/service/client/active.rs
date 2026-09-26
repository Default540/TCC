#[path = "../../common/mod.rs"]
mod common;

use common::{create_unactived_account, spawn_app};
use reqwest::{Client, StatusCode};

#[tokio::test]
async fn test_active_invalid_token_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let active_response = client
        .patch(&format!("{}/active", base_url))
        .bearer_auth("invalid_token")
        .send()
        .await
        .expect("Falha ao enviar requisição de active");

    let status = active_response.status();
    let body: serde_json::Value = active_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "Esperava status 401. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}

#[tokio::test]
async fn test_active_success() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let jwt = create_unactived_account(None, None, "SenhaForte123!", base_url.clone()).await;

    let token = jwt["token"]
        .as_str()
        .expect("Token não encontrado na resposta de login");

    let active_response = client
        .patch(&format!("{}/active", base_url))
        .bearer_auth(token)
        .send()
        .await
        .expect("Falha ao enviar requisição de active");

    let status = active_response.status();
    let body_text = active_response.text().await.unwrap();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200. Resposta da API -> {}",
        body_text
    );
}