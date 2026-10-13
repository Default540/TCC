use std::{env, sync::OnceLock};

use argon2::{
    Argon2, Params, Version,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use oqs::kem::{Algorithm, Kem, PublicKey, SecretKey};

use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use thiserror::Error;

static API_MLKEM_SECRET_KEY: OnceLock<SecretKey> = OnceLock::new();
static API_MLKEM_PUBLIC_KEY: OnceLock<PublicKey> = OnceLock::new();

pub const KEM_ALGORITHM: Algorithm = Algorithm::MlKem1024;
static KEM_CTX: OnceLock<Kem> = OnceLock::new();

const AES_NONCE_LEN: usize = 12;
const AES_KEY_LEN: usize = 32;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("Falha ao inicializar o algoritmo KEM: {0}")]
    KemInit(String),
    #[error("Falha ao carregar chave KEM: {0}")]
    KeyLoad(String),
    #[error("Falha no encapsulamento/decapsulamento KEM: {0}")]
    Kem(String),
    #[error("Falha ao gerar hash da senha: {0}")]
    Hashing(String),
    #[error("Falha ao codificar o salt: {0}")]
    Salt(String),
    #[error("Falha na cifragem/decifragem AES-GCM: {0}")]
    Aead(String),
    #[error("Dados corrompidos ou em formato inválido: {0}")]
    InvalidFormat(String),
    #[error("Falha ao decodificar UTF-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
}

fn load_mlkem_secret_key() -> Result<Vec<u8>, CryptoError> {
    let path = env::var("MLKEM_SECRET_KEY_PATH")
        .map_err(|_| CryptoError::KeyLoad("MLKEM_SECRET_KEY_PATH não definida".into()))?;
    std::fs::read(&path)
        .map_err(|_| CryptoError::KeyLoad("Chave privada do sistema inválida".to_string()))
}

fn load_mlkem_public_key() -> Result<Vec<u8>, CryptoError> {
    let path = env::var("MLKEM_PUBLIC_KEY_PATH")
        .map_err(|_| CryptoError::KeyLoad("MLKEM_PUBLIC_KEY_PATH não definida".into()))?;
    std::fs::read(&path)
        .map_err(|_| CryptoError::KeyLoad("Chave publica do sistema inválida".to_string()))
}

pub fn init_mlkem_keys() -> Result<(), CryptoError> {
    if API_MLKEM_SECRET_KEY.get().is_some() && API_MLKEM_PUBLIC_KEY.get().is_some() {
        return Ok(());
    }

    let kem_alg = kem_ctx()?;

    let secret_bytes = load_mlkem_secret_key()?;
    let secret_key = kem_alg
        .secret_key_from_bytes(&secret_bytes)
        .ok_or(CryptoError::InvalidFormat("Chave privada invalida".into()))?
        .to_owned();

    let _ = API_MLKEM_SECRET_KEY.set(secret_key);

    let public_bytes = load_mlkem_public_key()?;
    let public_key = kem_alg
        .public_key_from_bytes(&public_bytes)
        .ok_or(CryptoError::InvalidFormat("Chave publica invalida".into()))?
        .to_owned();

    let _ = API_MLKEM_PUBLIC_KEY.set(public_key);

    Ok(())
}

pub fn kem_ctx() -> Result<&'static Kem, CryptoError> {
    if KEM_CTX.get().is_none() {
        let kem = Kem::new(KEM_ALGORITHM).map_err(|e| CryptoError::KemInit(e.to_string()))?;
        let _ = KEM_CTX.set(kem);
    }
    Ok(KEM_CTX.get().unwrap())
}

fn argon2_instance() -> Argon2<'static> {
    let m_cost = 19 * 1024;
    let t_cost = 2;
    let p_cost = 1;

    let params = Params::new(m_cost, t_cost, p_cost, None).expect("parâmetros Argon2 inválidos");
    Argon2::new(argon2::Algorithm::Argon2id, Version::V0x13, params)
}

pub fn hash_password(password: &str) -> Result<String, CryptoError> {
    let mut salt_bytes = [0u8; 16];
    rand::fill(&mut salt_bytes);

    let salt = SaltString::encode_b64(&salt_bytes).map_err(|e| CryptoError::Salt(e.to_string()))?;

    argon2_instance()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| CryptoError::Hashing(e.to_string()))
}

#[macro_export]
macro_rules! quantum_encrypt {
    ($bytes:expr) => {
        crate::utils::cripto::quantum_encrypt_fn($bytes, None)
    };
    ($bytes:expr, $public_key:expr) => {
        crate::utils::cripto::quantum_encrypt_fn($bytes, Some($public_key))
    };
}
pub fn quantum_encrypt_fn(
    bytes: Vec<u8>,
    public_key: Option<&PublicKey>,
) -> Result<Vec<u8>, CryptoError> {
    let kem_alg = kem_ctx()?;

    let pk: &PublicKey = match public_key {
        Some(key) => key,
        None => API_MLKEM_PUBLIC_KEY
            .get()
            .ok_or_else(|| CryptoError::KeyLoad("Chaves MLKEM não inicializadas".into()))?,
    };

    let (kem_ciphertext, shared_secret) = kem_alg
        .encapsulate(pk)
        .map_err(|e| CryptoError::Kem(e.to_string()))?;

    let aes_key = &shared_secret.as_ref()[..AES_KEY_LEN];
    let cipher =
        Aes256Gcm::new_from_slice(aes_key).map_err(|e| CryptoError::Aead(e.to_string()))?;

    let mut nonce_bytes = [0u8; AES_NONCE_LEN];
    rand::fill(&mut nonce_bytes);
    let nonce = Nonce::from(nonce_bytes);

    let aes_ciphertext = cipher
        .encrypt(&nonce, bytes.as_slice())
        .map_err(|e| CryptoError::Aead(e.to_string()))?;

    let mut result = Vec::new();
    result.extend_from_slice(kem_ciphertext.as_ref());
    result.extend_from_slice(&nonce_bytes);
    result.extend_from_slice(&aes_ciphertext);

    Ok(result)
}

#[macro_export]
macro_rules! quantum_decrypt {
    ($bytes:expr) => {
        crate::utils::cripto::quantum_decrypt_fn($bytes, None)
    };
    ($bytes:expr, $secret_key:expr) => {
        crate::utils::cripto::quantum_decrypt_fn($bytes, Some($secret_key))
    };
}
pub fn quantum_decrypt_fn(
    combined: Vec<u8>,
    secret_key: Option<&SecretKey>,
) -> Result<Vec<u8>, CryptoError> {
    let kem_alg = kem_ctx()?;

    let sk = match secret_key {
        Some(key) => key,
        None => API_MLKEM_SECRET_KEY
            .get()
            .ok_or_else(|| CryptoError::KeyLoad("Chaves MLKEM não inicializadas".into()))?,
    };

    let kem_ciphertext_len = kem_alg.length_ciphertext();
    let nonce_len = AES_NONCE_LEN;
    let min_len = kem_ciphertext_len + nonce_len;

    if combined.len() < min_len {
        return Err(CryptoError::InvalidFormat(format!(
            "Esperado no mínimo {} bytes, recebido {}",
            min_len,
            combined.len()
        )));
    }

    let (kem_ciphertext_bytes, rest) = combined.split_at(kem_ciphertext_len);
    let (nonce_bytes, aes_ciphertext_bytes) = rest.split_at(nonce_len);

    let kem_ciphertext = kem_alg
        .ciphertext_from_bytes(kem_ciphertext_bytes)
        .ok_or_else(|| {
            CryptoError::InvalidFormat(format!(
                "Falha ao reconstruir ciphertext do KEM ({} bytes)",
                kem_ciphertext_bytes.len()
            ))
        })?;

    let shared_secret = kem_alg
        .decapsulate(sk, &kem_ciphertext)
        .map_err(|e| CryptoError::Kem(e.to_string()))?;

    let aes_key = &shared_secret.as_ref()[..AES_KEY_LEN];

    let cipher =
        Aes256Gcm::new_from_slice(aes_key).map_err(|e| CryptoError::Aead(e.to_string()))?;

    let nonce_array: [u8; AES_NONCE_LEN] = nonce_bytes
        .try_into()
        .map_err(|_| CryptoError::InvalidFormat("Nonce com tamanho inválido".to_string()))?;
    let nonce = Nonce::from(nonce_array);

    let plaintext_bytes = cipher
        .decrypt(&nonce, aes_ciphertext_bytes)
        .map_err(|e| CryptoError::Aead(e.to_string()))?;

    Ok(plaintext_bytes)
}

#[macro_export]
macro_rules! encrypt_quantum_string {
    ($password:expr) => {
        crate::utils::cripto::encrypt_quantum_string_fn($password, None)
    };
    ($password:expr, $key:expr) => {
        crate::utils::cripto::encrypt_quantum_string_fn($password, Some($key))
    };
}
pub fn encrypt_quantum_string_fn(
    password: &str,
    public_key: Option<&PublicKey>,
) -> Result<String, CryptoError> {
    let encrypted_bytes = match public_key {
        Some(key) => quantum_encrypt!(password.into(), key)?,
        None => {
            let public_key = API_MLKEM_PUBLIC_KEY
                .get()
                .ok_or_else(|| CryptoError::KeyLoad("Chaves MLKEM não inicializadas".into()))?;

            quantum_encrypt!(password.into(), public_key)?
        }
    };

    Ok(bytes_to_hex(&encrypted_bytes))
}

#[macro_export]
macro_rules! decrypt_quantum_string {
    ($password:expr) => {
        decrypt_quantum_string_fn($password, None)
    };
    ($password:expr, $key:expr) => {
        decrypt_quantum_string_fn($password, Some($key))
    };
}
pub fn decrypt_quantum_string_fn(
    quantum_encrypted: &str,
    secret_key: Option<&SecretKey>,
) -> Result<String, CryptoError> {
    let encrypted_bytes = hex_to_bytes(quantum_encrypted)?;

    let bytes = match secret_key {
        Some(key) => quantum_decrypt!(encrypted_bytes, key)?,
        None => {
            let secret_key = API_MLKEM_SECRET_KEY
                .get()
                .ok_or_else(|| CryptoError::KeyLoad("Chaves MLKEM não inicializadas".into()))?;
            quantum_decrypt!(encrypted_bytes, secret_key)?
        }
    };

    String::from_utf8(bytes).map_err(CryptoError::Utf8)
}

#[macro_export]
macro_rules! is_password_match {
    ($password:expr, $quantum_password:expr) => {
        crate::utils::cripto::is_password_match_fn($password, $quantum_password, None)
    };
    ($password:expr, $quantum_password:expr, $secret_key:expr) => {
        crate::utils::cripto::is_password_match_fn($password, $quantum_password, Some($secret_key))
    };
}
pub fn is_password_match_fn(
    password: &str,
    quantum_password: &str,
    secret_key: Option<&SecretKey>,
) -> bool {
    let hashed_password: String = match decrypt_quantum_string_fn(quantum_password, secret_key) {
        Ok(hash) => hash,
        Err(_) => return false,
    };

    let db_hash = match PasswordHash::new(&hashed_password) {
        Ok(hash) => hash,
        Err(_) => return false,
    };

    argon2_instance()
        .verify_password(password.as_bytes(), &db_hash)
        .is_ok()
}

#[macro_export]
macro_rules! generate_quantum_password {
    ($password:expr, $public_key:expr) => {
        crate::utils::cripto::generate_quantum_password_fn($password, Some($public_key))
    };
    ($password:expr) => {
        crate::utils::cripto::generate_quantum_password_fn($password, None)
    };
}

pub fn generate_quantum_password_fn(
    password: String,
    public_key: Option<PublicKey>,
) -> Result<String, CryptoError> {
    let password_hash = hash_password(&password)?;

    let pk = match public_key {
        Some(pk) => pk,
        None => API_MLKEM_PUBLIC_KEY
            .get()
            .ok_or_else(|| CryptoError::KeyLoad("Chaves MLKEM não inicializadas".into()))?
            .to_owned(),
    };

    let encrypted_password = encrypt_quantum_string!(&password_hash, &pk)?;

    Ok(encrypted_password)
}

pub fn generate_quantum_keys() -> Result<(PublicKey, SecretKey), CryptoError> {
    let kem_alg = kem_ctx()?;

    let (public_key, secret_key) = kem_alg
        .keypair()
        .map_err(|e| CryptoError::Kem(e.to_string()))?;

    Ok((public_key, secret_key))
}

pub fn public_key_from_vec(bytes: Vec<u8>) -> Result<PublicKey, CryptoError> {
    let kem = kem_ctx()?;

    if bytes.len() != kem.length_public_key() {
        return Err(CryptoError::InvalidFormat(format!(
            "Tamanho inválido para a chave pública: esperado {}, recebido {}",
            kem.length_public_key(),
            bytes.len()
        )));
    }

    let public_key: PublicKey = kem
        .public_key_from_bytes(&bytes)
        .ok_or(CryptoError::InvalidFormat(
            "Falha ao criar chave pública a partir dos bytes".into(),
        ))?
        .to_owned();

    Ok(public_key)
}

pub fn secret_key_from_vec(bytes: Vec<u8>) -> Result<SecretKey, CryptoError> {
    let kem = kem_ctx()?;

    if bytes.len() != kem.length_secret_key() {
        return Err(CryptoError::InvalidFormat(format!(
            "Tamanho inválido para a chave privada: esperado {}, recebido {}",
            kem.length_secret_key(),
            bytes.len()
        )));
    }

    let secret_key: SecretKey = kem
        .secret_key_from_bytes(&bytes)
        .ok_or(CryptoError::InvalidFormat(
            "Falha ao criar chave privada a partir dos bytes".into(),
        ))?
        .to_owned();

    Ok(secret_key)
}

pub fn validate_public_key_bytes(bytes: &[u8]) -> Result<PublicKey, CryptoError> {
    let kem_alg = kem_ctx()?;

    let pk = kem_alg.public_key_from_bytes(bytes).ok_or_else(|| {
        CryptoError::InvalidFormat(
            "Tamanho ou estrutura da chave pública inválidos para o MLKEM1024".into(),
        )
    })?;

    Ok(pk.to_owned())
}

pub fn validate_secret_key_bytes(bytes: &[u8]) -> Result<SecretKey, CryptoError> {
    let kem_alg = kem_ctx()?;

    let sk = kem_alg.secret_key_from_bytes(bytes).ok_or_else(|| {
        CryptoError::InvalidFormat(
            "Tamanho ou estrutura da chave privada inválidos para o MLKEM1024".into(),
        )
    })?;

    Ok(sk.to_owned())
}

pub fn process_external_keys(
    hex_pk: &str,
    hex_sk: &str,
) -> Result<(Vec<u8>, Vec<u8>), CryptoError> {
    let pk_bytes = hex_to_bytes(hex_pk)?;
    let sk_bytes = hex_to_bytes(hex_sk)?;

    let pk = validate_public_key_bytes(&pk_bytes)?;
    let sk = validate_secret_key_bytes(&sk_bytes)?;

    let public_key = pk.into_vec();
    let secret_key = quantum_encrypt!(sk.into_vec())?;

    Ok((public_key, secret_key))
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn hex_to_bytes(hex_str: &str) -> Result<Vec<u8>, CryptoError> {
    if hex_str.len() % 2 != 0 {
        return Err(CryptoError::InvalidFormat(
            "Cadeia hexadecimal com tamanho ímpar".to_string(),
        ));
    }

    (0..hex_str.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&hex_str[i..i + 2], 16).map_err(|_| {
                CryptoError::InvalidFormat("Caractere hexadecimal inválido".to_string())
            })
        })
        .collect()
}
