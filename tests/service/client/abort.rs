#[path = "../../common/mod.rs"]
mod common;
use common::{create_actived_and_subscripted_account, create_unactived_account, spawn_app};
use reqwest::{Client, StatusCode};

#[tokio::test]
pub async fn test_abort_unactivated_client_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let jwt: serde_json::Value =
        create_unactived_account(None, None, "SenhaForte123!", base_url.clone()).await;

    let token = jwt["token"]
        .as_str()
        .expect("Token não encontrado na resposta de login");

    let response = client
        .post(&format!("{}/api/abort", base_url))
        .bearer_auth(token)
        .send()
        .await
        .expect("Falha ao enviar requisição de abort");

    let status = response.status();
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(
        status, 
        StatusCode::FORBIDDEN,
        "Esperava status 403. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}

#[tokio::test]
pub async fn test_abort_invalid_token_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let response = client
        .post(&format!("{}/api/abort", base_url))
        .bearer_auth("invalid_token")
        .send()
        .await
        .expect("Falha ao enviar requisição de abort");

    let status = response.status();
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(
        status, 
        StatusCode::UNAUTHORIZED,
        "Esperava status 401. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}

#[tokio::test]
pub async fn test_abort_success() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let jwt = create_actived_and_subscripted_account(None, None, "SenhaForte123!", base_url.clone()).await;
    
    let token = jwt["token"]
        .as_str()
        .expect("Token não encontrado na resposta de login");

    let response = client
        .post(&format!("{}/api/abort", base_url))
        .bearer_auth(token)
        .send()
        .await
        .expect("Falha ao enviar requisição de abort");

    let status = response.status();
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(
        status, 
        StatusCode::OK,
        "Esperava status 200. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}
