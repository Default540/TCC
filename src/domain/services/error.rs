use crate::{
    database::repository::repos::error::RepoError,
    utils::{cripto::CryptoError, mail::MailError},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("Credencial inválida")]
    InvalidCredentials(String),
    #[error("Regra de negócio: {0}")]
    BusinessRule(String),
    #[error("Erro de banco de dados: {0}")]
    Database(String),
    #[error("Acesso não autorizado: {0}")]
    UnauthorizedAccess(String),
    #[error("Erro interno do servidor: {0}")]
    Internal(String),
    #[error("Limite de requisições atingido: {0}")]
    RateLimitExceeded(String),
}

impl From<RepoError> for ServiceError {
    fn from(err: RepoError) -> Self {
        match err {
            RepoError::NotFound(msg) => ServiceError::InvalidCredentials(msg),

            RepoError::UniqueViolation(_) => ServiceError::duplicate_registration(),

            RepoError::Database(msg) | RepoError::Other(msg) => ServiceError::Database(msg),
        }
    }
}

impl From<CryptoError> for ServiceError {
    fn from(err: CryptoError) -> Self {
        ServiceError::BusinessRule(err.to_string())
    }
}

impl From<MailError> for ServiceError {
    fn from(err: MailError) -> Self {
        ServiceError::Internal(err.to_string())
    }
}

impl ServiceError {
    pub fn invalid_credentials() -> Self {
        Self::InvalidCredentials("Credenciais inválidas".to_string())
    }

    pub fn database() -> Self {
        Self::Database(format!("Erro no database"))
    }

    pub fn unauthorized_access() -> Self {
        Self::UnauthorizedAccess(format!("Acesso negado"))
    }

    pub fn rate_limit_exceeded() -> Self {
        Self::RateLimitExceeded(format!("Limite de requisições atingido"))
    }

    pub fn business_rule(msg: &str) -> Self {
        Self::BusinessRule(msg.to_string())
    }

    pub fn duplicate_registration() -> Self {
        Self::business_rule("Não foi possível concluir o cadastro")
    }
}
