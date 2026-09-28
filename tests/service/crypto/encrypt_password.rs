#[path = "../../common/mod.rs"]
mod common;

use common::{create_actived_and_subscripted_account, spawn_app_with_state};
use reqwest::{Client, StatusCode};

#[tokio::test]
pub async fn test_encrypt_password_invalid_body_fail() {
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

    let encrypt_payload = serde_json::json!({
        "invalid_field": "some_invalid_value"
    });

    let encrypt_response = client
        .post(&format!("{}/crypto/password/encrypt", base_url))
        .bearer_auth(token)
        .json(&encrypt_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de encrypt_password");

    assert_eq!(
        encrypt_response.status(),
        StatusCode::UNPROCESSABLE_ENTITY,
        "Esperava status 422. Resposta da API -> status: {:?}",
        encrypt_response.status(),
    );
}

#[tokio::test]
pub async fn test_encrypt_password_success() {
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

    let encrypt_payload = serde_json::json!({
        "password": "Some_Valid_Password!1234"
    });

    let encrypt_response = client
        .post(&format!("{}/crypto/password/encrypt", base_url))
        .bearer_auth(token)
        .json(&encrypt_payload)
        .send()
        .await
        .expect("Falha ao enviar requisição de encrypt_password");

    let status = encrypt_response.status();
    let encrypt_response_body: serde_json::Value = encrypt_response.json().await.unwrap();

    assert_eq!(
        status,
        StatusCode::OK,
        "Esperava status 200 OK no encrypt_password: {:?}",
        encrypt_response_body.get("error")
    );

    let hashed_password = encrypt_response_body["password"]
        .as_str()
        .expect("O campo 'password' deveria estar presente no JSON de resposta");

    assert_ne!(
        "Some_Valid_Password!1234", hashed_password,
        "A senha retornada não deveria ser o texto plano original"
    );

    assert_eq!(
        encrypt_response_body,
        serde_json::json!({
            "password": hashed_password
        }),
        "A estrutura do JSON retornado é diferente da esperada"
    );
}
