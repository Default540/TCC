#[path = "../../common/mod.rs"]
mod common;

use common::spawn_app;
use reqwest::{Client, StatusCode};

#[tokio::test]
async fn test_register_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let response = client
        .post(&format!("{}/register", base_url))
        .json(&serde_json::json!({
            "cnpj": "12345678901234",
            "email": "emailtest1@test.com",
            "name": "Empresa Teste",
            "password": "senhafraca"
        }))
        .send()
        .await
        .expect("Falha ao enviar requisição HTTP");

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

#[tokio::test]
async fn test_register_success_formated() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let response = client
        .post(&format!("{}/register", base_url))
        .json(&serde_json::json!({
            "cnpj": "78.426.823/0001-70",
            "name": "Empresa Teste",
            "email": "emailtest2@test.com",
            "password": "SenhaForte123!"
        }))
        .send()
        .await
        .expect("Falha ao enviar requisição HTTP");

    let status = response.status();
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::CREATED,
        "Esperava status 201 Created: {:?}",
        body.get("error")
    );

    assert_eq!(
        body["status"].as_str().unwrap(),
        "success",
        "Cliente não foi criado: {:?}",
        body.get("error")
    );
}

#[tokio::test]
async fn test_register_success_unformated() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let response = client
        .post(&format!("{}/register", base_url))
        .json(&serde_json::json!({
            "cnpj": "51334792000171",
            "name": "Empresa Teste",
            "email": "emailtest3@test.com",
            "password": "SenhaForte123!"
        }))
        .send()
        .await
        .expect("Falha ao enviar requisição HTTP");

    let status = response.status();
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::CREATED,
        "Esperava status 201 Created: {:?}",
        body.get("error")
    );

    assert_eq!(
        body["status"].as_str().unwrap(),
        "success",
        "Cliente não foi criado: {:?}",
        body.get("error")
    );
}