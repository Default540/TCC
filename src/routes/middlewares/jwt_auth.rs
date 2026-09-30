// use axum::{
//     Extension,
//     extract::{Request, State},
//     http::{StatusCode, header},
//     middleware::Next,
//     response::{IntoResponse, Response},
//     Json,
// };

// use crate::{
//     AppState, database::repository::client_repository, domain::models::client_model::{Client, ClientStatus}, utils::jwt,
// };

// pub async fn require_auth(
//     State(state): State<AppState>,
//     mut req: Request,
//     next: Next,
// ) -> Result<Response, Response> {

//     let auth_header = req
//         .headers()
//         .get(header::AUTHORIZATION)
//         .and_then(|value| value.to_str().ok())
//         .ok_or_else(|| {
//             tracing::warn!("Cabeçalho Authorization ausente");

//             (
//                 StatusCode::UNAUTHORIZED,
//                 Json(serde_json::json!({ "error": "Token de autorização ausente" })),
//             )
//                 .into_response()
//         })?;

//     if !auth_header.starts_with("Bearer ") {
//         tracing::warn!("Formato de Token inválido");
//         return Err(
//             (
//                 StatusCode::UNAUTHORIZED,
//                 Json(serde_json::json!({ "error": "Formato de token inválido" })),
//             )
//                 .into_response()
//         );
//     }

//     let token = &auth_header[7..];

//     let claims = jwt::validate_pqc_jwt(token).map_err(|e| {
//         tracing::warn!(error = ?e, "Falha na validação do JWT PQC");

//         (
//             StatusCode::UNAUTHORIZED,
//             Json(serde_json::json!({ "error": "Token inválido ou expirado" })),
//         )
//             .into_response()
//     })?;

//     let aborted_at = client_repository::find_blocked_time(state.cache, &claims.sub)
//         .await
//         .unwrap_or(None);

//     if let Some(aborted_timestamp) = aborted_at {
//         if claims.iat <= aborted_timestamp {
//             tracing::warn!(
//                 client_id = %claims.sub,
//                 jwt_iat = claims.iat,
//                 aborted_at = aborted_timestamp,
//                 "JWT gerado antes do abort — bloqueado"
//             );
//             return Err(
//                 (
//                     StatusCode::UNAUTHORIZED,
//                     Json(serde_json::json!({ "error": "Sessão revogada. Faça login novamente." })),
//                 )
//                     .into_response()
//             );
//         }
//     }

//     req.extensions_mut().insert(claims.sub);

//     Ok(next.run(req).await)
// }

// pub async fn client_active(
//     Extension(client_id): Extension<String>,
//     State(state): State<AppState>,
//     req: Request,
//     next: Next,
// ) -> Result<Response, Response> {
//     let client: Client =
//         match client_repository::find(state.cache, &state.connection, &client_id).await {
//             Ok(Some(client)) => client,
//             Ok(None) => {
//                 return Err(
//                     (
//                         StatusCode::UNAUTHORIZED,
//                         Json(serde_json::json!({ "error": "Cliente não encontrado" })),
//                     )
//                         .into_response()
//                 );
//             }
//             Err(_) => {
//                 return Err(
//                     (
//                         StatusCode::INTERNAL_SERVER_ERROR,
//                         Json(serde_json::json!({ "error": "Ops! Algo deu errado" })),
//                     )
//                         .into_response()
//                 );
//             }
//         }
//         .into();

//     if client.status != ClientStatus::ACTIVE {
//         return Err(
//             (
//                 StatusCode::FORBIDDEN,
//                 Json(serde_json::json!({ "error": "Acesso negado: conta não está ativa" })),
//             )
//                 .into_response()
//         );
//     }

//     Ok(next.run(req).await)
// }
use axum::{
    Extension,
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{
    AppState, database::repository::client_repository, domain::{models::client_model::{Client, ClientStatus}, payloads::res::ApiResponse}, utils::jwt,
};

pub async fn require_auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, Response> {

    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| {
            tracing::warn!("Cabeçalho Authorization ausente");

            ApiResponse::Error { 
                status: StatusCode::UNAUTHORIZED, 
                error: "Token de autorização ausente".to_string() 
            }.into_response()
        })?;

    if !auth_header.starts_with("Bearer ") {
        tracing::warn!("Formato de Token inválido");
        return Err(
            ApiResponse::Error { 
                status: StatusCode::UNAUTHORIZED, 
                error: "Formato de token inválido".to_string() 
            }.into_response()
        )
    }

    let token = &auth_header[7..];

    let claims = jwt::validate_pqc_jwt(token).map_err(|e| {
        tracing::warn!(error = ?e, "Falha na validação do JWT PQC");

        ApiResponse::Error { 
            status: StatusCode::UNAUTHORIZED, 
            error: "Token inválido ou expirado".to_string() 
        }.into_response()
    })?;

    let aborted_at = client_repository::find_blocked_time(state.cache, &claims.sub)
        .await
        .unwrap_or(None);

    if let Some(aborted_timestamp) = aborted_at {
        if claims.iat <= aborted_timestamp {
            tracing::warn!(
                client_id = %claims.sub,
                jwt_iat = claims.iat,
                aborted_at = aborted_timestamp,
                "JWT gerado antes do abort — bloqueado"
            );
            return Err(
                ApiResponse::Error { 
                    status: StatusCode::UNAUTHORIZED, 
                    error: "Sessão revogada. Faça login novamente.".to_string() 
                }.into_response()
            )
        }
    }

    req.extensions_mut().insert(claims.sub);

    Ok(next.run(req).await)
}

pub async fn client_active(
    Extension(client_id): Extension<String>,
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, Response> {
    let client: Client =
        match client_repository::find(state.cache, &state.connection, &client_id).await {
            Ok(Some(client)) => client,
            Ok(None) => {
                return Err(
                    ApiResponse::Error { 
                        status: StatusCode::UNAUTHORIZED, 
                        error: "Cliente não encontrado".to_string() 
                    }.into_response()
                )
            }
            Err(_) => {
                return Err(
                    ApiResponse::Error { 
                        status: StatusCode::INTERNAL_SERVER_ERROR, 
                        error: "Ops! Algo deu errado".to_string() 
                    }.into_response()
                )
            }
        }
        .into();

    if client.status != ClientStatus::ACTIVE {
        return Err(
            ApiResponse::Error { 
                status: StatusCode::FORBIDDEN, 
                error: "Acesso negado: conta não está ativa".to_string() 
            }.into_response()
        )
    }

    Ok(next.run(req).await)
}
