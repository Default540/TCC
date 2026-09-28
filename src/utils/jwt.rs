use std::{env, sync::OnceLock};

use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use chrono::{Duration, Utc};
use oqs::sig::{Algorithm, PublicKey, SecretKey, Sig};
use serde::{Deserialize, Serialize};
use thiserror::Error;

static JWT_MLDSA_SECRET_KEY: OnceLock<SecretKey> = OnceLock::new();
static JWT_MLDSA_PUBLIC_KEY: OnceLock<PublicKey> = OnceLock::new();

pub const MLDSA_ALGORITHM: Algorithm = Algorithm::MlDsa65;
static SIG_CTX: OnceLock<Sig> = OnceLock::new();

const JWT_ALG_NAME: &str = "ML-DSA-65";
pub const JWT_EXPIRE_TIME: u64 = 60 * 60;

#[derive(Debug, Error)]
pub enum JwtError {
    #[error("Falha ao inicializar o algoritmo de assinatura: {0}")]
    SigInit(String),
    #[error("Chave criptográfica inválida ou corrompida")]
    InvalidKey,
    #[error("Token inválido: formato incorreto")]
    InvalidFormat,
    #[error("Algoritmo do header não corresponde ao esperado")]
    AlgorithmMismatch,
    #[error("Falha ao decodificar base64: {0}")]
    Base64Decode(String),
    #[error("Falha ao serializar/deserializar JSON: {0}")]
    Serialization(String),
    #[error("Falha ao assinar o token: {0}")]
    SignFailed(String),
    #[error("Falha ao processar a assinatura: {0}")]
    SignatureProcessing(String),
    #[error("Assinatura JWT pós-quântica inválida")]
    InvalidSignature,
    #[error("Token expirado")]
    Expired,
    #[error("{0}")]
    KeyLoad(String),
}

#[derive(Serialize, Deserialize)]
pub struct JwtHeader {
    alg: String,
    typ: String,
}

#[derive(Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
}

fn load_mldsa_secret_key() -> Result<Vec<u8>, JwtError> {
    let path = env::var("MLDSA_SECRET_KEY_PATH")
        .map_err(|_| JwtError::KeyLoad("MLDSA_SECRET_KEY_PATH não definida".into()))?;
    std::fs::read(&path).map_err(|e| JwtError::KeyLoad(format!("Falha ao ler chave: {e}")))
}

fn load_mldsa_public_key() -> Result<Vec<u8>, JwtError> {
    let path = env::var("MLDSA_PUBLIC_KEY_PATH")
        .map_err(|_| JwtError::KeyLoad("MLDSA_PUBLIC_KEY_PATH não definida".into()))?;
    std::fs::read(&path).map_err(|e| JwtError::KeyLoad(format!("Falha ao ler chave: {e}")))
}

pub fn init_mldsa_keys() -> Result<(), JwtError> {
    if JWT_MLDSA_SECRET_KEY.get().is_some() && JWT_MLDSA_PUBLIC_KEY.get().is_some() {
        return Ok(());
    }

    let mldsa_alg = sig_ctx()?;

    let secret_bytes = load_mldsa_secret_key()?;
    let secret_key = mldsa_alg
        .secret_key_from_bytes(&secret_bytes)
        .ok_or(JwtError::InvalidKey)?
        .to_owned();

    let _ = JWT_MLDSA_SECRET_KEY.set(secret_key);

    let public_bytes = load_mldsa_public_key()?;
    let public_key = mldsa_alg
        .public_key_from_bytes(&public_bytes)
        .ok_or(JwtError::InvalidKey)?
        .to_owned();

    let _ = JWT_MLDSA_PUBLIC_KEY.set(public_key);

    Ok(())
}

fn sig_ctx() -> Result<&'static Sig, JwtError> {
    if SIG_CTX.get().is_none() {
        let sig = Sig::new(MLDSA_ALGORITHM).map_err(|e| JwtError::SigInit(e.to_string()))?;
        let _ = SIG_CTX.set(sig);
    }

    Ok(SIG_CTX.get().unwrap())
}

pub async fn generate_jwt_token(text: String) -> Result<String, JwtError> {
    let claims = JwtClaims {
        sub: text,
        exp: (Utc::now() + Duration::seconds(JWT_EXPIRE_TIME as i64)).timestamp(),
        iat: (Utc::now()).timestamp(),
    };

    let token = generate_pqc_jwt(&claims)?;

    Ok(token)
}

pub fn generate_pqc_jwt(claims: &JwtClaims) -> Result<String, JwtError> {
    let sig_ctx = sig_ctx()?;

    let secret_key = JWT_MLDSA_SECRET_KEY
        .get()
        .ok_or_else(|| JwtError::KeyLoad("Chaves JWT não inicializadas".into()))?;

    let header: JwtHeader = JwtHeader {
        alg: JWT_ALG_NAME.to_string(),
        typ: "JWT".to_string(),
    };

    let header_json =
        serde_json::to_string(&header).map_err(|e| JwtError::Serialization(e.to_string()))?;

    let claims_json =
        serde_json::to_string(claims).map_err(|e| JwtError::Serialization(e.to_string()))?;

    let header_b64 = BASE64_URL_SAFE_NO_PAD.encode(header_json.as_bytes());
    let claims_b64 = BASE64_URL_SAFE_NO_PAD.encode(claims_json.as_bytes());

    let message_to_sign = format!("{}.{}", header_b64, claims_b64);

    let signature = sig_ctx
        .sign(message_to_sign.as_bytes(), secret_key)
        .map_err(|e| JwtError::SignFailed(e.to_string()))?;
    let signature_b64 = BASE64_URL_SAFE_NO_PAD.encode(signature.as_ref());

    Ok(format!("{}.{}", message_to_sign, signature_b64))
}

pub fn validate_pqc_jwt(token: &str) -> Result<JwtClaims, JwtError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(JwtError::InvalidFormat);
    }

    let header_b64 = parts[0];
    let claims_b64 = parts[1];
    let signature_b64 = parts[2];

    let header_bytes = BASE64_URL_SAFE_NO_PAD
        .decode(header_b64)
        .map_err(|e| JwtError::Base64Decode(e.to_string()))?;
    let header: JwtHeader = serde_json::from_slice(&header_bytes)
        .map_err(|e| JwtError::Serialization(e.to_string()))?;

    if header.alg != JWT_ALG_NAME {
        return Err(JwtError::AlgorithmMismatch);
    }

    let message_to_verify = format!("{}.{}", header_b64, claims_b64);
    let signature_bytes = BASE64_URL_SAFE_NO_PAD
        .decode(signature_b64)
        .map_err(|e| JwtError::Base64Decode(e.to_string()))?;

    let sig_ctx = sig_ctx()?;

    let public_key = JWT_MLDSA_PUBLIC_KEY
        .get()
        .ok_or_else(|| JwtError::KeyLoad("Chaves JWT não inicializadas".into()))?;

    let signature = sig_ctx
        .signature_from_bytes(&signature_bytes)
        .ok_or_else(|| JwtError::SignatureProcessing("bytes inválidos".to_string()))?;

    sig_ctx
        .verify(message_to_verify.as_bytes(), &signature, public_key)
        .map_err(|_| JwtError::InvalidSignature)?;

    let claims_bytes = BASE64_URL_SAFE_NO_PAD
        .decode(claims_b64)
        .map_err(|e| JwtError::Base64Decode(e.to_string()))?;
    let claims: JwtClaims = serde_json::from_slice(&claims_bytes)
        .map_err(|e| JwtError::Serialization(e.to_string()))?;

    if claims.exp < Utc::now().timestamp() {
        return Err(JwtError::Expired);
    }

    Ok(claims)
}
