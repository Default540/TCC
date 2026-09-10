use crate::domain::payloads::validations::{
    client::{
        is_valid_cnpj, 
        validate_password,
        validate_keys
    },
    client_subscription::{
        client_subscription_datetime_validator,
        client_extend_subscription_datetime_validator
    },

    crypt::is_valid_hex
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(custom(function = "is_valid_cnpj"))]
    pub cnpj: String,
    #[validate(custom(function = "validate_password"))]
    pub password: String,
}

#[derive(Deserialize, Validate)]
pub struct ValidateRequest {
    pub password: String,
    #[validate(custom(function = "is_valid_hex"))]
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
    #[validate(custom(function = "is_valid_cnpj"))]
    pub cnpj: String,
    #[validate(custom(function = "validate_password"))]
    pub password: String,
}

#[derive(Deserialize, Validate)]
pub struct UpdateRequest {
    #[validate(length(min = 2, max = 200, message = "Nome inválido"))]
    pub name: Option<String>,
    #[validate(custom(function = "validate_password"))]
    pub password: String,
    #[validate(custom(function = "validate_password"))]
    pub new_password: Option<String>,

    #[validate(custom(function = "validate_keys"))]
    pub keys: Option<(String, String)>,
}

#[derive(Deserialize, Validate)]
pub struct RefreshRequest {
    #[validate(custom(function = "is_valid_cnpj"))]
    pub cnpj: String,
    pub refresh_token: String,
}

#[derive(Deserialize, Validate)]
#[validate(schema(function = "client_extend_subscription_datetime_validator"))]
pub struct ExtendSubscriptionRequest {
    pub expires_at: DateTime<Utc>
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
