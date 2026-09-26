use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::models::client_model::ClientStatus;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    pub id: String,
    pub cnpj: String,
    pub name: String,
    pub email: String,
    pub password: String,
    pub public_key: Vec<u8>,
    pub secret_key: Vec<u8>,
    pub status: ClientStatus,
    pub created_at: DateTime<Utc>,
}
