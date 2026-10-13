use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::database::repository::entities::client_entity::Client as ClientEntity;

#[derive(sqlx::Type, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[sqlx(type_name = "text")]
pub enum ClientStatus {
    #[sqlx(rename = "ACTIVE")]
    ACTIVE,
    #[sqlx(rename = "DISABLED")]
    DISABLED,
}

#[derive(Serialize, Clone, Deserialize, Debug)]
pub struct Client {
    pub id: String,
    pub cnpj: String,
    pub name: String,
    pub password: String,
    pub email: String,
    pub status: ClientStatus,
    pub public_key: Vec<u8>,
    pub secret_key: Vec<u8>,
    pub created_at: DateTime<Utc>,
}
impl Client {
    pub fn normalize(&mut self) -> Result<(), ()> {
        if Uuid::parse_str(&self.id).is_err() {
            return Err(());
        }

        self.cnpj = self
            .cnpj
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_uppercase())
            .collect();

        self.email = self.email.trim().to_lowercase();
        self.name = self.name.trim().to_string();

        if self.name.trim().is_empty() {
            return Err(());
        }
        Ok(())
    }
}

impl From<ClientEntity> for Client {
    fn from(entity: ClientEntity) -> Self {
        Client {
            id: entity.id,
            cnpj: entity.cnpj,
            name: entity.name,
            password: entity.password,
            email: entity.email,
            status: entity.status,
            secret_key: entity.secret_key,
            public_key: entity.public_key,
            created_at: entity.created_at,
        }
    }
}
