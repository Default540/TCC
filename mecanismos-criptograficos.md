# Mecanismos Criptográficos do Sistema

Este documento descreve as primitivas criptográficas utilizadas na API, o papel de cada uma no sistema, e como elas se combinam para proteger os dados dos clientes.

---

## Visão geral

O sistema combina **criptografia pós-quântica (PQC)** com **criptografia clássica simétrica** e **hashing de senha**, seguindo um padrão conhecido como **KEM-DEM híbrido**: um mecanismo de encapsulamento de chave (KEM) assimétrico é usado para proteger uma chave simétrica, que por sua vez cifra o dado real.

| Mecanismo | Tipo | Biblioteca | Onde é usado |
|---|---|---|---|
| ML-KEM (Kyber1024) | KEM pós-quântico (assimétrico) | `oqs` (Open Quantum Safe) | Proteção de senhas e chaves privadas |
| ML-DSA-65 (Dilithium3) | Assinatura digital pós-quântica | `oqs` | Assinatura de tokens JWT |
| AES-256-GCM | Cifra simétrica autenticada (AEAD) | `aes-gcm` | Camada de dados no esquema híbrido KEM-DEM |
| Argon2id | Função de hash/derivação de senha | `argon2` | Hash de senha de login e (opcionalmente) derivação de chave |
| TLS 1.3 (rustls/aws-lc-rs) | Transporte seguro | `rustls`, `axum-server` | Criptografia do canal HTTP |

---

## 1. ML-KEM / Kyber1024 — Encapsulamento de Chave Pós-Quântico

**O que é:** um KEM (Key Encapsulation Mechanism) é o equivalente pós-quântico de uma troca de chave assimétrica. Diferente de RSA ou Diffie-Hellman (quebráveis por um computador quântico via algoritmo de Shor), o Kyber é baseado no problema **Module-LWE** (Learning With Errors sobre reticulados), considerado resistente a ataques quânticos conhecidos.

**Por que Kyber1024 especificamente:** é o nível de parâmetro mais alto da família Kyber, correspondendo aproximadamente ao nível de segurança do AES-256. Padronizado pelo NIST sob o nome **ML-KEM** (FIPS 203).

**Como é usado no sistema — esquema híbrido KEM-DEM:**

Um KEM puro só encapsula uma chave simétrica de tamanho fixo, não cifra dados arbitrários diretamente. Por isso, o sistema implementa um esquema híbrido:

```
1. encapsulate(chave_pública) → (ciphertext_kem, segredo_compartilhado)
2. segredo_compartilhado → usado como chave AES-256-GCM
3. AES-256-GCM cifra o dado real (hash de senha ou chave privada)
4. Resultado transportado = ciphertext_kem || nonce || ciphertext_aes
```

No sentido inverso (decapsulação):
```
1. decapsulate(chave_privada, ciphertext_kem) → segredo_compartilhado
2. segredo_compartilhado → chave AES-256-GCM
3. AES-256-GCM decifra o dado original
```

**Duas instâncias de par de chaves Kyber1024 existem no sistema:**

1. **Chave de sistema** (`API_MLKEM_PUBLIC_KEY` / `API_MLKEM_SECRET_KEY`) — pertence à própria API, carregada uma vez no boot a partir de arquivos `.bin` externos (fora do binário compilado, referenciados por caminho via variável de ambiente e mantidos em `/run/secrets/`). Usada para proteger:
   - A senha de login de cada cliente (`client.password`).
   - A chave privada de cada cliente (`client.private_key`).

2. **Chave do cliente** (`client.public_key` / `client.private_key`) — gerada individualmente para cada cliente no momento do registro (`generate_quantum_keys()`). A chave pública é usada pelo próprio cliente para operações de "cofre" (`/encrypt`, `/validate`); a chave privada correspondente fica protegida pela chave de sistema.

---

## 2. ML-DSA-65 / Dilithium3 — Assinatura Digital Pós-Quântica

**O que é:** assinatura digital baseada em reticulados (Module-LWE/Module-SIS), resistente a ataques quânticos. Padronizada pelo NIST como **ML-DSA** (FIPS 204). O nível "65" corresponde ao antigo Dilithium3, um patamar intermediário-alto de segurança.

**Onde é usado:** assinatura dos **tokens JWT** emitidos pela API (`generate_pqc_jwt` / `validate_pqc_jwt`), substituindo algoritmos clássicos como HMAC-SHA256 ou RSA/ECDSA por uma assinatura resistente a computadores quânticos.

**Estrutura do token:**
```
header_base64.claims_base64.signature_base64
```
onde `signature = ML-DSA-65.sign(secret_key, header_base64 + "." + claims_base64)`.

**Defesa contra algorithm confusion:** o algoritmo de verificação é **sempre fixo** (`MLDSA_ALGORITHM`) — o valor do campo `alg` do header é apenas conferido contra o esperado, nunca usado para decidir dinamicamente qual chave/algoritmo aplicar na verificação. Isso elimina a classe de ataque onde um token forjado tenta trocar o algoritmo declarado para forçar uma verificação mais fraca.

**Gestão da chave:** a chave privada de assinatura (`JWT_MLDSA_SECRET_KEY`) é carregada uma única vez no boot da aplicação, a partir de um arquivo externo (`MLDSA_SECRET_KEY_PATH`), mantida em memória via `OnceLock` pelo tempo de vida do processo — nunca embutida no binário compilado.

---

## 3. AES-256-GCM — Cifra Simétrica Autenticada (AEAD)

**O que é:** AES no modo GCM (Galois/Counter Mode) é uma cifra **AEAD** (Authenticated Encryption with Associated Data) — cifra o conteúdo e, ao mesmo tempo, gera uma tag de autenticação que detecta qualquer adulteração do ciphertext. Diferente de um modo não autenticado (ex.: CBC puro), qualquer bit alterado no ciphertext faz a decifragem falhar explicitamente, em vez de produzir um plaintext corrompido silenciosamente.

**Por que 256 bits:** compatível com o nível de segurança dos parâmetros PQC escolhidos (Kyber1024, ML-DSA-65), evitando que a camada simétrica seja o elo mais fraco da cadeia.

**Onde é usado:** como a camada "DEM" (Data Encapsulation Mechanism) do esquema híbrido, cifrando o dado real após o segredo compartilhado ser derivado via KEM. Também é a cifra usada em qualquer derivação de chave a partir de senha (ver seção 4).

**Nonce:** 12 bytes, gerados aleatoriamente a cada operação de cifragem (nunca reutilizados com a mesma chave — reutilização de nonce em GCM compromete a confidencialidade e a integridade).

---

## 4. Argon2id — Hash e Derivação de Chave a partir de Senha

**O que é:** Argon2id é a função vencedora da *Password Hashing Competition* (2015), recomendada atualmente pela OWASP para armazenamento de senhas. É *memory-hard*: exige quantidade significativa de memória RAM para ser computada, o que torna ataques de força bruta em hardware especializado (GPU/ASIC/FPGA) muito mais caros do que contra funções de hash tradicionais (SHA-256, MD5).

**Dois usos distintos no sistema, com métodos diferentes da mesma biblioteca:**

1. **Hash de senha para login** (`hash_password`) — usa `Argon2::hash_password`, que produz uma string no formato PHC (`$argon2id$v=19$m=...,t=...,p=...$salt$hash`), incluindo os parâmetros e o salt na própria string. Esse valor é depois cifrado com o esquema híbrido KEM-DEM (seção 1) antes de ser persistido, e comparado posteriormente via `Argon2::verify_password`.

2. **Derivação de chave simétrica a partir de senha (KDF)** — usa `Argon2::hash_password_into`, que produz **bytes crus de tamanho fixo** (32 bytes), diretamente utilizáveis como chave AES-256. Diferente do hash de login, esse uso não gera uma string de verificação — é puramente uma função de derivação determinística: mesma senha + mesmo salt → mesma chave, sempre.

Cada salt usado na derivação é gerado aleatoriamente e armazenado junto ao ciphertext resultante, no formato `salt || nonce || ciphertext`.

---

## 5. Fluxo de proteção de dados sensíveis do cliente

### Senha de login (`client.password`)
```
senha em texto plano
  → Argon2id (hash_password)         → hash em formato PHC
  → AES-256-GCM (chave de sistema, via KEM Kyber1024)  → ciphertext
  → armazenado como hex
```
Verificação: decapsula com a chave de sistema → decifra AES-GCM → reconstitui o hash PHC → compara com `Argon2::verify_password`.

### Chave privada do cliente (`client.private_key`)
```
par de chaves Kyber1024 gerado no registro
  → chave privada cifrada com AES-256-GCM (chave de sistema, via KEM Kyber1024)
  → armazenada como bytes
```
A chave pública correspondente é armazenada sem cifragem adicional (é pública por definição) e usada pelo próprio cliente em operações de "cofre" independentes da senha de login.

### Tokens de sessão (JWT)
```
claims (sub, iat, exp)
  → assinado com ML-DSA-65 (chave de assinatura da API)
  → header.claims.signature, codificado em Base64 URL-safe
```

### Canal de transporte
Toda comunicação HTTP é servida sobre TLS (`rustls` com provedor `aws-lc-rs`), protegendo os dados em trânsito independentemente das camadas de aplicação descritas acima.

---

## 6. Gestão de chaves de sistema

As chaves mestras da aplicação (par ML-KEM de sistema e par ML-DSA de assinatura JWT) seguem o mesmo padrão de carregamento:

1. Armazenadas como arquivos binários **fora do repositório de código e fora do binário compilado**.
2. Referenciadas por caminho via variáveis de ambiente (`MLKEM_SECRET_KEY_PATH`, `MLDSA_SECRET_KEY_PATH`, etc.).
3. Em ambiente containerizado, montadas como *secrets* (ex.: `/run/secrets/*.bin`), nunca copiadas para dentro da imagem.
4. Carregadas **uma única vez**, no boot da aplicação, e mantidas em memória (`OnceLock`) pelo tempo de vida do processo — evitando tanto a exposição de estarem embutidas no binário quanto o custo de I/O de disco a cada requisição.

---

## 7. Resumo de por que cada escolha foi feita

- **Kyber1024 / ML-KEM em vez de RSA/ECDH:** resistência a ataques de computador quântico (algoritmo de Shor quebra RSA/ECC, mas não quebra problemas baseados em reticulados nos parâmetros atuais conhecidos).
- **ML-DSA-65 em vez de HMAC/ECDSA para JWT:** mesma motivação — assinatura resistente a quebra quântica.
- **Esquema híbrido KEM-DEM em vez de KEM puro:** KEMs só encapsulam segredos de tamanho fixo; para cifrar dados de tamanho arbitrário (hash de senha, chave privada) é necessário combinar com uma cifra simétrica.
- **AES-256-GCM em vez de um modo não autenticado:** garante integridade e autenticidade do ciphertext, não só confidencialidade — qualquer adulteração é detectada na decifragem.
- **Argon2id em vez de SHA-256/bcrypt para senha:** resistência a ataques com hardware especializado, recomendação atual da OWASP.
- **Biblioteca `oqs` (Open Quantum Safe) em vez de implementação própria:** biblioteca de referência da comunidade PQC, evitando os riscos de uma implementação criptográfica caseira.
