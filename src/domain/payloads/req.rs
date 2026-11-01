use crate::domain::payloads::{
    normalizations::{
        deserialize_normalized_cnpj, deserialize_normalized_email, deserialize_normalized_opt_cnpj,
        deserialize_normalized_opt_email,
    },
    validations::{
        client::{validate_cnpj, validate_email, validate_keys, validate_login, validate_password},
        client_subscription::{
            client_extend_subscription_datetime_validator, client_subscription_datetime_validator,
        },
        crypt::validate_hex,
    },
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize, Validate)]
#[validate(schema(function = "validate_login"))]
pub struct LoginRequest {
    #[serde(default, deserialize_with = "deserialize_normalized_opt_cnpj")]
    #[validate(custom(function = "validate_cnpj"))]
    pub cnpj: Option<String>,
    #[serde(default, deserialize_with = "deserialize_normalized_opt_email")]
    #[validate(custom(function = "validate_email"))]
    pub email: Option<String>,
    #[validate(custom(function = "validate_password"))]
    pub password: String,
}

#[derive(Deserialize)]
pub struct ActivateQueryRequest {
    pub token: String,
}

#[derive(Deserialize, Validate)]
pub struct ValidateRequest {
    pub password: String,
    #[validate(custom(function = "validate_hex"))]
    pub encrypted_password: String,
}

#[derive(Deserialize, Validate)]
pub struct EncryptRequest {
    #[validate(custom(function = "validate_password"))]
    pub password: String,
}

#[derive(Deserialize, Validate)]
pub struct ClientRegisterRequest {
    #[validate(length(min = 2, max = 200, message = "Nome inválido"))]
    pub name: String,
    #[serde(deserialize_with = "deserialize_normalized_cnpj")]
    #[validate(custom(function = "validate_cnpj"))]
    pub cnpj: String,
    #[serde(deserialize_with = "deserialize_normalized_email")]
    #[validate(custom(function = "validate_email"))]
    pub email: String,
    #[validate(custom(function = "validate_password"))]
    pub password: String,
}

#[derive(Deserialize, Validate)]
pub struct ResetMailPasswordRequest {
    #[validate(custom(function = "validate_email"))]
    pub email: String,
}

#[derive(Deserialize, Validate)]
pub struct ResetPasswordRequest {
    #[validate(custom(function = "validate_password"))]
    pub new_password: String,
}

#[derive(Deserialize)]
pub struct ResetPasswordQuery {
    pub token: String,
}

#[derive(Deserialize, Validate)]
pub struct UpdateRequest {
    #[validate(length(min = 2, max = 200, message = "Nome inválido"))]
    pub name: Option<String>,
    #[validate(custom(function = "validate_password"))]
    pub password: String,
    #[validate(custom(function = "validate_password"))]
    pub new_password: Option<String>,
    #[serde(default, deserialize_with = "deserialize_normalized_opt_email")]
    #[validate(custom(function = "validate_email"))]
    pub email: Option<String>,
    #[validate(custom(function = "validate_keys"))]
    pub keys: Option<(String, String)>,
}

#[derive(Deserialize, Validate)]
pub struct RefreshRequest {
    #[serde(default, deserialize_with = "deserialize_normalized_cnpj")]
    #[validate(custom(function = "validate_cnpj"))]
    pub cnpj: String,
    pub refresh_token: String,
}

#[derive(Deserialize, Validate)]
#[validate(schema(function = "client_extend_subscription_datetime_validator"))]
pub struct ExtendSubscriptionRequest {
    pub expires_at: DateTime<Utc>,
}

#[derive(Deserialize, Validate)]
#[validate(schema(function = "client_subscription_datetime_validator"))]
pub struct SubscriptionRegisterRequest {
    pub starts_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Deserialize, Validate)]
pub struct ExportRequest {
    #[validate(custom(function = "validate_password"))]
    pub password: String,
}
