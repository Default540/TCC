use tcc::{
    utils::{cripto, jwt},
    *,
};

use axum::{Router, http::Method};
use axum_server::tls_rustls::RustlsConfig;
use std::{env, net::SocketAddr};
use tower_http::cors::CorsLayer;

use crate::{
    database::connection::{cache_connection, connection},
    routes::routespaths::create,
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("Falha ao instalar o provedor aws-lc-rs (com suporte a X25519MLKEM768) para TLS");

    dotenvy::dotenv().ok();

    jwt::init_mldsa_keys().expect("Falha ao carregar chaves JWT PQ");
    cripto::init_mlkem_keys().expect("Falha ao carregar chaves MLKEM PQ");

    let app_env =
        env::var("APP_ENV").expect("Não foi possivel saber qual o ambiente de desenvolvimento");
    tracing::info!(?app_env, "Ambiente carregado com sucesso");

    let cert = env::var("CERT_PATH").expect("Erro ao encontrar a url do certificado");
    let cert_key = env::var("CERT_KEY_PATH").expect("Erro ao encontrar a chave do certificado");

    let host = env::var("HOST").expect("Erro ao encontrar host");
    let port = env::var("PORT").expect("Erro ao encontrar a porta");

    let frontend_url = env::var("FRONTEND_URL").expect("Erro ao encontrar a url do frontend");

    let database_url = env::var("DATABASE_URL").expect("Erro ao encontrar a url do database");

    let redis_url = env::var("REDIS_URL").expect("Erro ao encontrar a url do redis");

    let db_pool = connection(&database_url)
        .await
        .expect("Não foi possivel conectar ao banco de dados");

    let redis_conn = cache_connection(&redis_url)
        .await
        .expect("Não foi possível conectar ao Redis");

    let state = AppState {
        connection: db_pool,
        cache: redis_conn,
    };

    let cors: CorsLayer = CorsLayer::new()
        .allow_origin(
            frontend_url
                .parse::<axum::http::HeaderValue>()
                .expect("FRONTEND_URL inválida para uso como header CORS"),
        )
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::ACCEPT,
            axum::http::header::AUTHORIZATION,
        ]);

    let app: Router = create(state.clone()).layer(cors).with_state(state);

    let config = RustlsConfig::from_pem_file(cert, cert_key)
        .await
        .expect("Falha ao carregar certificado TLS");

    let url: SocketAddr = format!("{}:{}", host, port)
        .parse()
        .expect("Erro ao definir o endereço");

    tracing::info!("Servidor rodando em https://{}", url);

    axum_server::bind_rustls(url, config)
        .serve(app.into_make_service())
        .await
        .expect("Falha ao iniciar o servidor — porta já em uso?");
}
