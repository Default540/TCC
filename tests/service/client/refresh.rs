#[path = "../../common/mod.rs"]
mod common;

use common::{create_actived_and_subscripted_account, spawn_app_with_state};
use reqwest::{Client, StatusCode};

#[tokio::test]
async fn test_refresh_invalid_cnpj_fail() {
    let (base_url, state) = spawn_app_with_state().await;
    let client = Client::new();

    let jwt: serde_json::Value = create_actived_and_subscripted_account(
        None,
        None,
        "SenhaForte123!",
        base_url.clone(),
        state,
    )
    .await;

    let refresh_payload = serde_json::json!({
        "cnpj": "0000000000000",
        "refresh_token": jwt["refresh_token"]
    });

    let refresh_response = client
        .post(&format!("{}/login/refresh", base_url))
        .json(&refresh_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de refresh");

    let status = refresh_response.status();
    let body: serde_json::Value = refresh_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "Esperava status 401. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}

#[tokio::test]
async fn test_refresh_invalid_token_fail() {
    let (base_url, state) = spawn_app_with_state().await;
    let client = Client::new();

    let jwt = create_actived_and_subscripted_account(
        None,
        None,
        "SenhaForte123!",
        base_url.clone(),
        state,
    )
    .await;

    let refresh_payload = serde_json::json!({
        "cnpj": jwt["client"]["cnpj"],
        "refresh_token": "invalid_refresh_token"
    });

    let refresh_response = client
        .post(&format!("{}/login/refresh", base_url))
        .json(&refresh_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de refresh");

    let status = refresh_response.status();
    let body: serde_json::Value = refresh_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "Esperava status 401. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}

#[tokio::test]
async fn test_refresh_success() {
    let (base_url, state) = spawn_app_with_state().await;
    let client = Client::new();

    let jwt: serde_json::Value = create_actived_and_subscripted_account(
        None,
        None,
        "SenhaForte123!",
        base_url.clone(),
        state,
    )
    .await;

    let refresh_payload = serde_json::json!({
        "cnpj": jwt["client"]["cnpj"],
        "refresh_token": jwt["refresh_token"]
    });

    let refresh_response = client
        .post(&format!("{}/login/refresh", base_url))
        .json(&refresh_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de refresh");

    let status = refresh_response.status();
    let body_text = refresh_response.text().await.unwrap();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200. Resposta da API -> {}",
        body_text
    );
}
