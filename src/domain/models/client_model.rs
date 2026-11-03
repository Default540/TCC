use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    database::repository::entities::client_entity::Client as ClientEntity,
    domain::shared::{normalize_cnpj, normalize_email},
};

#[derive(sqlx::Type, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[sqlx(type_name = "client_status")]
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

        self.cnpj = normalize_cnpj(&self.cnpj);

        self.email = normalize_email(&self.email);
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
