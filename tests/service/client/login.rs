#[path = "../../common/mod.rs"]
mod common;

use common::{create_unactived_account, spawn_app, generate_valid_cnpj};
use reqwest::{Client, StatusCode};

use crate::service::client::login::common::generate_valid_email;

#[tokio::test]
async fn test_login_success() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let password = "SenhaForte123!";

    let jwt = create_unactived_account(None, None, password, base_url.clone()).await;

    let login_payload = serde_json::json!({
        "cnpj": jwt["client"]["cnpj"],
        "password": password
    });

    let login_response = client
        .post(&format!("{}/login", base_url))
        .json(&login_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de login");

    let status = login_response.status();
    let body_text = login_response.text().await.unwrap();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200 OK no login. Resposta da API -> {}",
        body_text
    );
}


#[tokio::test]
async fn test_login_by_email_success() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let email = generate_valid_email();
    let password = "SenhaForte123!";

    create_unactived_account(None, Some(email.clone()), password, base_url.clone()).await;

    let login_payload = serde_json::json!({
        "email": email,
        "password": password
    });

    let login_response = client
        .post(&format!("{}/login", base_url))
        .json(&login_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de login");

    let status = login_response.status();
    let body_text = login_response.text().await.unwrap();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200 OK no login. Resposta da API -> {}",
        body_text
    );
}


#[tokio::test]
async fn test_login_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let login_payload = serde_json::json!({
        "cnpj": "00000000000000",
        "password": "senhainvalida"
    });

    let login_response = client
        .post(&format!("{}/login", base_url))
        .json(&login_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição HTTP");

    let status = login_response.status();
    let body: serde_json::Value = login_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "Esperava status 401. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}


#[tokio::test]
async fn test_login_with_only_invalid_cnpj_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let login_payload = serde_json::json!({
        "cnpj": "00000000000000",
        "password": "@SenhaValida123!"
    });

    let login_response = client
        .post(&format!("{}/login", base_url))
        .json(&login_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição HTTP");

    let status = login_response.status();
    let body: serde_json::Value = login_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "Esperava status 401. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}

#[tokio::test]
async fn test_login_with_only_invalid_password_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let login_payload = serde_json::json!({
        "cnpj": &generate_valid_cnpj(),
        "password": "senhainvalida"
    });

    let login_response = client
        .post(&format!("{}/login", base_url))
        .json(&login_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição HTTP");

    let status = login_response.status();
    let body: serde_json::Value = login_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "Esperava status 401. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}
