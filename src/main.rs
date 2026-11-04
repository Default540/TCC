use tcc::{
    database::connection::run_migrations, utils::{cripto, jwt, mail}, *,
};

use axum::Router;
use axum_server::tls_rustls::RustlsConfig;
use std::{env, net::SocketAddr};

use crate::{
    database::connection::{cache_connection, connection},
    routes::routespaths::create,
};

struct AppConfig {
    cert: String,
    cert_key: String,
    host: String,
    port: String,
    database_url: String,
    redis_url: String,
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
}

fn init_crypto() {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("Falha ao instalar o provedor aws-lc-rs (com suporte a X25519MLKEM768) para TLS");

    jwt::init_mldsa_keys().expect("Falha ao carregar chaves JWT PQ");
    cripto::init_mlkem_keys().expect("Falha ao carregar chaves MLKEM PQ");
}

fn init_mail() {
    mail::init_mail_config().expect("Falha ao carregar o serviço de email");
}

fn load_config() -> AppConfig {
    AppConfig {
        cert: env::var("CERT_PATH").expect("Erro ao encontrar a url do certificado"),
        cert_key: env::var("CERT_KEY_PATH").expect("Erro ao encontrar a chave do certificado"),
        host: env::var("HOST").expect("Erro ao encontrar host"),
        port: env::var("PORT").expect("Erro ao encontrar a porta"),
        database_url: env::var("DATABASE_URL").expect("Erro ao encontrar a url do database"),
        redis_url: env::var("REDIS_URL").expect("Erro ao encontrar a url do redis"),
    }
}

async fn build_state(config: &AppConfig) -> AppState {
    let db_pool = connection(&config.database_url)
        .await
        .expect("Não foi possivel conectar ao banco de dados");

    run_migrations(&db_pool).await
        .expect("Falha ao executar as migrações do banco de dados");

    let redis_conn = cache_connection(&config.redis_url)
        .await
        .expect("Não foi possível conectar ao Redis");

    AppState {
        connection: db_pool,
        cache: redis_conn,
    }
}

fn build_app(state: AppState) -> Router {
    create(state.clone()).with_state(state)
}

async fn init(app: Router, config: &AppConfig) {
    let tls_config = RustlsConfig::from_pem_file(&config.cert, &config.cert_key)
        .await
        .expect("Falha ao carregar certificado TLS");

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .expect("Erro ao definir o endereço");

    tracing::info!("Servidor rodando em https://{}", addr);

    axum_server::bind_rustls(addr, tls_config)
        .serve(app.into_make_service_with_connect_info::<SocketAddr>())
        .await
        .expect("Falha ao iniciar o servidor — porta já em uso?");
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    init_tracing();
    init_crypto();
    init_mail();

    let config = load_config();
    let state = build_state(&config).await;
    let app: Router = build_app(state);

    init(app, &config).await;
}
