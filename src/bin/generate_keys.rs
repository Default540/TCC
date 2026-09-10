use oqs::kem::{Algorithm as KemAlgorithm, Kem};
use oqs::sig::{Algorithm as SigAlgorithm, Sig};
use std::fs::{self, File};
use std::io::Write;

fn main() {
    // ⚠️ CRUCIAL: Inicializa o contexto interno da biblioteca liboqs/FFI
    oqs::init();

    let skip_wait = std::env::var("QSHIELD_SKIP_WAIT").is_ok();

    if !skip_wait {
        println!("⚠️  Gerando novas chaves — isso invalidará todas as chaves existentes!");
        println!("Pressione Ctrl+C para cancelar ou aguarde 5 segundos...");
        std::thread::sleep(std::time::Duration::from_secs(5));
    }

    // Define o diretório de destino (respeita variável de ambiente ou usa o padrão)
    let keys_dir = std::env::var("QSHIELD_KEYS_DIR").unwrap_or_else(|_| {
        let current_dir = std::env::current_dir()
            .expect("Falha ao obter diretório atual")
            .to_string_lossy()
            .into_owned();

        format!("{}/src/security/keys", current_dir)
    });

    // Cria o diretório se não existir
    fs::create_dir_all(&keys_dir).expect("Falha ao criar diretório de chaves");
    println!("📁 Salvando chaves em: {}/", keys_dir);

    // Chaves KEM (Kyber1024)
    let kem_ctx = Kem::new(KemAlgorithm::MlKem1024).expect("Falha ao inicializar Kyber1024");
    let (kem_pk, kem_sk) = kem_ctx.keypair().expect("Falha ao gerar par de chaves KEM");

    let mut file = File::create(format!("{}/mlkem_public_key.bin", keys_dir))
        .expect("Falha ao criar arquivo de chave pública KEM");
    file.write_all(kem_pk.as_ref())
        .expect("Falha ao escrever chave pública KEM");

    let mut file = File::create(format!("{}/mlkem_secret_key.bin", keys_dir))
        .expect("Falha ao criar arquivo de chave privada KEM");
    file.write_all(kem_sk.as_ref())
        .expect("Falha ao escrever chave privada KEM");

    // Chaves DSA (ML-DSA-65)
    let sig_ctx = Sig::new(SigAlgorithm::MlDsa65).expect("Falha ao inicializar ML-DSA-65");
    let (sig_pk, sig_sk) = sig_ctx.keypair().expect("Falha ao gerar par de chaves DSA");

    let mut file = File::create(format!("{}/mldsa_public_key.bin", keys_dir))
        .expect("Falha ao criar arquivo de chave pública DSA");
    file.write_all(sig_pk.as_ref())
        .expect("Falha ao escrever chave pública DSA");

    let mut file = File::create(format!("{}/mldsa_secret_key.bin", keys_dir))
        .expect("Falha ao criar arquivo de chave privada DSA");
    file.write_all(sig_sk.as_ref())
        .expect("Falha ao escrever chave privada DSA");

    println!("✅ Todas as chaves pós-quânticas foram geradas com sucesso!");
}
