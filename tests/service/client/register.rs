#[path = "../../common/mod.rs"]
mod common;

use common::{spawn_app, generate_valid_email, generate_valid_cnpj};
use reqwest::{Client, StatusCode};

#[tokio::test]
async fn test_register_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let response = client
        .post(&format!("{}/clients", base_url))
        .json(&serde_json::json!({
            "cnpj": "12345678901234",
            "email": "emailinvalido",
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
        .post(&format!("{}/clients", base_url))
        .json(&serde_json::json!({
            "cnpj": generate_valid_cnpj(),
            "name": "Empresa Teste",
            "email": generate_valid_email(),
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

    let cnpj: String = generate_valid_cnpj().chars().filter(|c| c.is_ascii_digit()).collect();

    let response = client
        .post(&format!("{}/clients", base_url))
        .json(&serde_json::json!({
            "cnpj": cnpj,
            "name": "Empresa Teste",
            "email": generate_valid_email(),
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
