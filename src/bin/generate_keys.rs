fn main() {
    oqs::init();

    let skip_wait = true;

    if !skip_wait {
        println!("⚠️  Gerando novas chaves — isso invalidará todas as chaves existentes!");
        println!("Pressione Ctrl+C para cancelar ou aguarde 5 segundos...");
        std::thread::sleep(std::time::Duration::from_secs(5));
    }

    let keys_dir = "/keys";

    // Cria o diretório se não existir
    std::fs::create_dir_all(keys_dir).expect("Falha ao criar diretório de chaves");
    println!("📁 Salvando chaves em: {}/", keys_dir);

    // Chaves KEM (Kyber1024)
    let kem_ctx = oqs::kem::Kem::new(oqs::kem::Algorithm::MlKem1024)
        .expect("Falha ao inicializar Kyber1024");
    let (kem_pk, kem_sk) = kem_ctx.keypair().expect("Falha ao gerar par de chaves KEM");

    let mut file = std::fs::File::create(format!("{}/mlkem_public_key.bin", keys_dir))
        .expect("Falha ao criar arquivo de chave pública KEM");
    std::io::Write::write_all(&mut file, kem_pk.as_ref())
        .expect("Falha ao escrever chave pública KEM");

    let mut file = std::fs::File::create(format!("{}/mlkem_secret_key.bin", keys_dir))
        .expect("Falha ao criar arquivo de chave privada KEM");
    std::io::Write::write_all(&mut file, kem_sk.as_ref())
        .expect("Falha ao escrever chave privada KEM");

    // Chaves DSA (ML-DSA-65)
    let sig_ctx = oqs::sig::Sig::new(oqs::sig::Algorithm::MlDsa65)
        .expect("Falha ao inicializar ML-DSA-65");
    let (sig_pk, sig_sk) = sig_ctx.keypair().expect("Falha ao gerar par de chaves DSA");

    let mut file = std::fs::File::create(format!("{}/mldsa_public_key.bin", keys_dir))
        .expect("Falha ao criar arquivo de chave pública DSA");
    std::io::Write::write_all(&mut file, sig_pk.as_ref())
        .expect("Falha ao escrever chave pública DSA");

    let mut file = std::fs::File::create(format!("{}/mldsa_secret_key.bin", keys_dir))
        .expect("Falha ao criar arquivo de chave privada DSA");
    std::io::Write::write_all(&mut file, sig_sk.as_ref())
        .expect("Falha ao escrever chave privada DSA");

    println!("✅ Todas as chaves pós-quânticas foram geradas com sucesso!");
}