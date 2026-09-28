#[path = "../../common/mod.rs"]
mod common;

use common::{create_actived_and_subscripted_account, spawn_app_with_state};
use reqwest::{Client, StatusCode};

#[tokio::test]
pub async fn test_match_password_success() {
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

    let token = jwt["token"]
        .as_str()
        .expect("Token não encontrado na resposta de login");

    let encrypt_password_payload = serde_json::json!({
        "password": "FooBar123!"
    });

    let encrypt_response = client
        .post(&format!("{}/crypto/password/encrypt", base_url))
        .bearer_auth(token)
        .json(&encrypt_password_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de encrypt_password");

    let status = encrypt_response.status();
    let encrypt_password_body: serde_json::Value = encrypt_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200 OK no encrypt_password: {:?}",
        encrypt_password_body.get("error")
    );

    let encrypted_password = encrypt_password_body["password"]
        .as_str()
        .expect("O campo 'password' deveria estar presente no JSON de resposta");

    let match_password_payload = serde_json::json!({
        "password": "FooBar123!",
        "encrypted_password": encrypted_password
    });

    let match_response = client
        .post(&format!("{}/crypto/password/validate", base_url))
        .bearer_auth(token)
        .json(&match_password_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de match_password");

    let match_status = match_response.status();
    let match_response_body: serde_json::Value = match_response.json().await.unwrap();

    assert_eq!(
        match_status,
        StatusCode::OK,
        "Esperava status 200 OK no match_password: {:?}",
        match_response_body.get("error")
    );

    let is_valid = match_response_body["valid"]
        .as_bool()
        .expect("O campo 'valid' deveria estar presente no JSON de resposta");

    assert_eq!(is_valid, true, "Esperava que a senha correspondesse");
}

#[tokio::test]
pub async fn test_encrypt_password_invalid_password_fail() {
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

    let token = jwt["token"]
        .as_str()
        .expect("Token não encontrado na resposta de login");

    let encrypt_payload = serde_json::json!({
        "password": "FooBar123!"
    });

    let encrypt_response = client
        .post(&format!("{}/crypto/password/encrypt", base_url))
        .bearer_auth(token)
        .json(&encrypt_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de encrypt_password");

    let status = encrypt_response.status();
    let encrypt_password_body: serde_json::Value = encrypt_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200 OK no encrypt_password: {:?}",
        encrypt_password_body.get("error")
    );

    let encrypt_password = encrypt_password_body["password"]
        .as_str()
        .expect("O campo 'password' deveria estar presente no JSON de resposta");

    let match_password_payload = serde_json::json!({
        "password": "Foo______Bar123!",
        "encrypted_password": encrypt_password
    });

    let match_response = client
        .post(&format!("{}/crypto/password/validate", base_url))
        .bearer_auth(token)
        .json(&match_password_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de match_password");

    let match_status = match_response.status();
    let match_response_body: serde_json::Value = match_response.json().await.unwrap();

    assert_eq!(
        match_status,
        StatusCode::OK,
        "Esperava status 200 OK no match_password: {:?}",
        match_response_body.get("error")
    );

    assert_eq!(
        match_response_body["valid"]
            .as_bool()
            .expect("Campo valid não encontrado"),
        false,
        "Esperava que a senha não correspondesse"
    );
}

#[tokio::test]
pub async fn test_encrypt_password_invalid_encrypted_password_fail() {
    let (base_url, state) = spawn_app_with_state().await;
    let client = Client::new();

    let password = "SenhaForte123!";

    let jwt: serde_json::Value =
        create_actived_and_subscripted_account(None, None, password, base_url.clone(), state).await;

    let token = jwt["token"]
        .as_str()
        .expect("Token não encontrado na resposta de login");

    let match_password_payload = serde_json::json!({
        "password": "FooBar123!",
        "encrypted_password": "fake_encrypted_password_that_does_not_match"
    });

    let match_response = client
        .post(&format!("{}/crypto/password/validate", base_url))
        .bearer_auth(token)
        .json(&match_password_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de match_password");

    let match_status = match_response.status();
    let match_response_body: serde_json::Value = match_response.json().await.unwrap();

    assert_eq!(
        match_status,
        StatusCode::BAD_REQUEST,
        "Esperava status 400 OK no match_password: {:?}",
        match_response_body.get("error")
    );
}
