#[path = "../../common/mod.rs"]
mod common;

use common::{create_actived_account, spawn_app_with_state};
use reqwest::{Client, StatusCode};

#[tokio::test]
async fn test_register_subscription_success() {
    let (base_url, state) = spawn_app_with_state().await;
    let client = Client::new();

    let password = "SenhaForte123!";

    let body = create_actived_account(None, None, password, base_url.clone(), state).await;
    let token = body["token"].as_str().unwrap_or_default();

    let subscription_payload = serde_json::json!({
        "starts_at": "2030-06-01T00:00:00Z",
        "expires_at": "2060-06-01T00:00:00Z"
    });

    let response = client
        .post(&format!("{}/clients/me/subscription", base_url))
        .bearer_auth(token)
        .json(&subscription_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de registro de assinatura");

    let status = response.status();
    let body_text = response.text().await.unwrap();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200. Resposta da API -> {}",
        body_text
    );
}

#[tokio::test]
async fn test_register_subscription_invalid_payload_fail() {
    let (base_url, state) = spawn_app_with_state().await;
    let client = Client::new();

    let password = "SenhaForte123!";
    let account = create_actived_account(None, None, password, base_url.clone(), state).await;
    let token = account["token"].as_str().unwrap_or_default();

    let invalid_subscription_payload = serde_json::json!({
        "starts_at": "2027-06-01T00:00:00Z",
        "expires_at": "2026-06-01T00:00:00Z"
    });

    let response = client
        .post(&format!("{}/clients/me/subscription", base_url))
        .bearer_auth(token)
        .json(&invalid_subscription_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição");

    let status = response.status();
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "Esperava status 400. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}
