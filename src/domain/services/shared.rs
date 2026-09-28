use validator::Validate;

use crate::domain::services::error::ServiceError;

pub fn validation_error<T: Validate>(payload: &T) -> Result<(), ServiceError> {
    payload.validate().map_err(|e| {
        ServiceError::BusinessRule(
            e.field_errors()
                .into_iter()
                .next()
                .and_then(|(_, errs)| errs.first())
                .and_then(|e| e.message.clone())
                .map(String::from)
                .unwrap_or("Dados inválidos".into()),
        )
    })
}

pub(crate) async fn run_blocking<F, T>(f: F) -> Result<T, ServiceError>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ServiceError::Internal(format!("Falha ao executar tarefa CPU-bound: {e}")))
}
