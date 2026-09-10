use serde::{Deserialize, Serialize};

use crate::domain::models::client_model::ClientStatus;

#[derive(Serialize, Deserialize)]
pub struct Client {
    pub cnpj: String,
    pub name: String,
    pub status: ClientStatus,
}
