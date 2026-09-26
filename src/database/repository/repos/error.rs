#[derive(Debug)]
pub enum RepoError {
    UniqueViolation(UniqueField),
    NotFound(String),
    Database(String),
    Other(String),
}

#[derive(Debug)]
pub enum UniqueField {
    Cnpj,
    Email,
    Unknown(String),
}

impl UniqueField {
    pub fn as_str(&self) -> &str {
        match self {
            UniqueField::Cnpj => "CNPJ",
            UniqueField::Email => "E-mail",
            UniqueField::Unknown(s) => s.as_str(),
        }
    }
}

impl RepoError {
    pub fn message(&self) -> &str {
        match self {
            RepoError::UniqueViolation(field) => field.as_str(),
            RepoError::NotFound(msg) => msg,
            RepoError::Database(msg) => msg,
            RepoError::Other(msg) => msg,
        }
    }
}

impl From<redis::RedisError> for RepoError {
    fn from(err: redis::RedisError) -> Self {
        RepoError::Other(format!("Redis error: {}", err))
    }
}

impl From<sqlx::Error> for RepoError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => {
                RepoError::NotFound("Registro não encontrado no banco de dados".to_string())
            }

            sqlx::Error::Database(db_err) => {
                if db_err.is_unique_violation() {
                    let constraint = db_err.constraint().unwrap_or_default();
                    
                    let field = if constraint.contains("cnpj") {
                        UniqueField::Cnpj
                    } else if constraint.contains("email") {
                        UniqueField::Email
                    } else {
                        UniqueField::Unknown(constraint.to_string())
                    };

                    return RepoError::UniqueViolation(field);
                }
                RepoError::Database(db_err.message().to_string())
            }

            other => RepoError::Database(other.to_string()),
        }
    }
}

impl From<serde_json::Error> for RepoError {
    fn from(err: serde_json::Error) -> Self {
        RepoError::Other(format!("Erro de serialização JSON: {}", err))
    }
}