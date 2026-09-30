#[path = "../../common/mod.rs"]
mod common;

use common::{generate_valid_cnpj, generate_valid_email, spawn_app};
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
        "Esperava status 400 Created: {:?}",
        body.get("error")
    );
}

#[tokio::test]
async fn test_register_success_formated() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let cnpj = generate_valid_cnpj();

    let email = generate_valid_email();

    let register_payload = serde_json::json!({
        "cnpj": &cnpj,
        "name": "Empresa Teste",
        "email": &email,
        "password": "@SenhaValida123!"
    });

    let response = client
        .post(&format!("{}/clients", base_url))
        .json(&register_payload)
        .send()
        .await
        .expect("Falha ao registrar empresa");

    let status = response.status();
    let body: serde_json::Value = response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::CREATED,
        "Esperava status 201 Created: {:?}",
        body.get("error")
    );
}

#[tokio::test]
async fn test_register_success_unformated() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let cnpj: String = generate_valid_cnpj()
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();

    let register_payload = serde_json::json!({
        "cnpj": cnpj,
        "name": "Empresa Teste",
        "email": generate_valid_email(),
        "password": "@SenhaValida123!"
    });

    let response = client
        .post(&format!("{}/clients", base_url))
        .json(&register_payload)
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
}
