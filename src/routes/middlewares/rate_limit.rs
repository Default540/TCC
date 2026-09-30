use axum::{
    extract::{ConnectInfo, State},
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response}
};
use redis::AsyncCommands;
use std::net::SocketAddr;

use crate::{AppState, domain::payloads::res::ApiResponse};

const WINDOW_BLOCK_TIME_AT_SECONDS: u64 = 60;

pub async fn ip_rate_limit(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<AppState>,
    req: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, Response> {

    let max_requests_env = std::env::var("RATE_LIMIT_MAX_REQUESTS").unwrap_or_default();

    if max_requests_env.is_empty() {
        return Ok(next.run(req).await);
    }

    let max_requests_per_window: i64 = match max_requests_env.parse() {
        Ok(val) => val,
        Err(_) => {
            return Err(
                ApiResponse::Error { 
                    status: StatusCode::INTERNAL_SERVER_ERROR, 
                    error: "Ops! Algo deu errado".to_string() 
                }.into_response()
            );
        }
    };

    let mut cache = state.cache;
    let key = format!("rate-limit:{}:{}", addr.ip(), req.uri().path());

    let count: i64 = cache
        .incr(&key, 1)
        .await
        .map_err(|_| 
            ApiResponse::Error { 
                status: StatusCode::INTERNAL_SERVER_ERROR, 
                error: "Ops! Algo deu errado".to_string()
            }.into_response()
        )?;

    if count == 1 {
        let _: () = cache
            .expire(&key, WINDOW_BLOCK_TIME_AT_SECONDS as i64)
            .await
            .map_err(|_| 
                ApiResponse::Error { 
                    status: StatusCode::INTERNAL_SERVER_ERROR, 
                    error: "Ops! Algo deu errado".to_string()
                }.into_response()
            )?;
    }

    if count > max_requests_per_window {

        return Err(
            ApiResponse::Error { 
                status: StatusCode::TOO_MANY_REQUESTS, 
                error: "Muitas requisições, tente novamente em instantes".to_string()
            }.into_response()
        )
    }

    Ok(next.run(req).await)
}