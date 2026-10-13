use validator::Validate;

use crate::domain::services::error::ServiceError;

use std::{sync::OnceLock, time::Duration};
use tokio::sync::Semaphore;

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

fn cpu_permits() -> &'static Semaphore {
    static S: OnceLock<Semaphore> = OnceLock::new();
    S.get_or_init(|| {
        let n = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2);
        Semaphore::new(n)
    })
}

pub(crate) async fn run_blocking<F, T>(f: F) -> Result<T, ServiceError>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let _p = tokio::time::timeout(Duration::from_millis(500), cpu_permits().acquire())
        .await
        .map_err(|_| ServiceError::rate_limit_exceeded())? // 429 em vez de fila infinita
        .map_err(|e| ServiceError::Internal(e.to_string()))?;
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ServiceError::Internal(format!("Falha CPU-bound: {e}")))
}
