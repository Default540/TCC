#[path = "../../common/mod.rs"]
mod common;

use common::{create_unactived_account, spawn_app, test_keys_string};
use reqwest::{Client, StatusCode};

#[tokio::test]
pub async fn test_update_only_name_keeps_password_valid() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let original_password = "SenhaForte123!";
    let jwt = create_unactived_account(None, None, original_password, base_url.clone()).await;
    let token = jwt["token"].as_str().unwrap();
    let cnpj = jwt["client"]["cnpj"].as_str().unwrap();

    let update_payload = serde_json::json!({
        "name": "Novo Nome Ltda",
        "password": original_password
    });

    let update_response = client
        .patch(&format!("{}/clients/me", base_url))
        .bearer_auth(token)
        .json(&update_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(update_response.status(), StatusCode::OK);

    let login_payload = serde_json::json!({
        "cnpj": cnpj,
        "password": original_password
    });

    let login_response = client
        .post(&format!("{}/login", base_url))
        .json(&login_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(
        login_response.status(),
        StatusCode::OK,
        "Login com a senha anterior deveria continuar válido após update apenas do nome"
    );
}

#[tokio::test]
pub async fn test_update_only_password_valid() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let original_password = "SenhaForte123!";
    let new_password = "NewPassword123!";

    let jwt = create_unactived_account(None, None, original_password, base_url.clone()).await;
    let token = jwt["token"].as_str().unwrap();
    let cnpj = jwt["client"]["cnpj"].as_str().unwrap();

    let update_payload = serde_json::json!({
        "password": original_password,
        "new_password": new_password
    });

    let update_response = client
        .patch(&format!("{}/clients/me", base_url))
        .bearer_auth(token)
        .json(&update_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(update_response.status(), StatusCode::OK);

    let login_payload = serde_json::json!({
        "cnpj": cnpj,
        "password": new_password
    });

    let login_response = client
        .post(&format!("{}/login", base_url))
        .json(&login_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(
        login_response.status(),
        StatusCode::OK,
        "Login com a nova senha não é valido"
    );


    let login_payload = serde_json::json!({
        "cnpj": cnpj,
        "password": original_password
    });

    let login_response = client
        .post(&format!("{}/login", base_url))
        .json(&login_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(
        login_response.status(),
        StatusCode::UNAUTHORIZED,
        "Login com a velha senha deve ser invalido"
    );
}

#[tokio::test]
pub async fn test_update_secret_and_public_keys_password_valid() {
    let base_url = spawn_app().await;
    let client = Client::new();

    let original_password = "SenhaForte123!";

    let jwt = create_unactived_account(None, None, original_password, base_url.clone()).await;
    let token = jwt["token"].as_str().unwrap();

    let (pk, sk) = test_keys_string();

    let update_payload = serde_json::json!({
        "password": original_password,
        "secret_key": sk,
        "public_key": pk
    });

    let update_response = client
        .patch(&format!("{}/clients/me", base_url))
        .bearer_auth(token)
        .json(&update_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(update_response.status(), StatusCode::OK);
}
