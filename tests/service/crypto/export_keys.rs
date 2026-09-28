#[path = "../../common/mod.rs"]
mod common;

use common::{create_unactived_account, spawn_app};
use reqwest::{Client, StatusCode};

#[tokio::test]
pub async fn export_keys_success() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let jwt = create_unactived_account(None, None, "SenhaForte123!", base_url.clone()).await;
    let token = jwt["token"]
        .as_str()
        .expect("Token não encontrado na resposta de login");

    let export_keys_payload = serde_json::json!({
        "password": "SenhaForte123!"
    });

    let export_keys_response = client
        .post(&format!("{}/clients/me/keys/export", base_url))
        .bearer_auth(token)
        .json(&export_keys_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de export_keys");

    let status = export_keys_response.status();
    let export_keys_body: serde_json::Value = export_keys_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200 OK na exportação de chaves: {:?}",
        export_keys_body.get("error")
    );

    assert!(
        export_keys_body.get("private_key").is_some(),
        "Chave privada não encontrada na resposta"
    );
    assert!(
        export_keys_body.get("public_key").is_some(),
        "Chave pública não encontrada na resposta"
    );
}

#[tokio::test]
pub async fn export_keys_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let jwt = create_unactived_account(None, None, "SenhaForte123!", base_url.clone()).await;
    let token = jwt["token"]
        .as_str()
        .expect("Token não encontrado na resposta de login");

    let export_keys_payload = serde_json::json!({
        "password": "Foo"
    });

    let export_keys_response = client
        .post(&format!("{}/clients/me/keys/export", base_url))
        .bearer_auth(token)
        .json(&export_keys_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de export_keys");

    let status = export_keys_response.status();
    let body: serde_json::Value = export_keys_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "Esperava status 400. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}
