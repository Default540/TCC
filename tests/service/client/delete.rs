#[path = "../../common/mod.rs"]
mod common;

use common::{create_unactived_account, spawn_app};
use reqwest::{Client, StatusCode};

use crate::service::client::delete::common::generate_valid_cnpj;

#[tokio::test]
async fn test_delete_invalid_token_fail() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let delete_response = client
        .delete(&format!("{}/clients/me", base_url))
        .bearer_auth("invalid_token")
        .send()
        .await
        .expect("Falha ao enviar requisição de delete");

    let status = delete_response.status();
    let body: serde_json::Value = delete_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "Esperava status 401. Resposta da API -> status: {:?}, error: {:?}",
        body.get("status"),
        body.get("error")
    );
}

#[tokio::test]
async fn test_delete_success() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let cnpj = generate_valid_cnpj();
    let password = "SenhaForte123!";

    let jwt = create_unactived_account(Some(cnpj.clone()), None, password, base_url.clone()).await;

    let token = jwt["token"]
        .as_str()
        .expect("Token não encontrado na resposta de login");

    let delete_response = client
        .delete(&format!("{}/clients/me", base_url))
        .bearer_auth(token)
        .send()
        .await
        .expect("Falha ao enviar requisição de delete");

    let status = delete_response.status();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200. Status recebido: {:?}",
        status
    );

    let login_payload = serde_json::json!({
        "cnpj": cnpj,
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
        StatusCode::UNAUTHORIZED,
        "Esperava status 401 OK no login. Resposta da API -> {}",
        body_text
    );
}
