# Mecanismos Criptográficos do Sistema

Este documento descreve as primitivas criptográficas utilizadas na API, o papel de cada uma no sistema, e como elas se combinam para proteger os dados dos clientes.

> **Versão 2.0 — atualizada em 02/10/2026** com base no código-fonte do repositório (crate `tcc` 0.1.0). Principais mudanças em relação à versão anterior: remoção da menção à derivação de chave via Argon2id (não é usada no código), registro dos parâmetros reais do Argon2id, detalhamento do formato dos artefatos cifrados, carregamento das chaves públicas junto com as privadas, nomes de rotas atualizados e seção de limitações conhecidas.

---

## Visão geral

O sistema combina **criptografia pós-quântica (PQC)** com **criptografia clássica simétrica** e **hashing de senha**, seguindo um padrão conhecido como **KEM-DEM híbrido**: um mecanismo de encapsulamento de chave (KEM) assimétrico é usado para proteger uma chave simétrica, que por sua vez cifra o dado real.

| Mecanismo | Tipo | Biblioteca | Onde é usado |
|---|---|---|---|
| ML-KEM (Kyber1024) | KEM pós-quântico (assimétrico) | `oqs` (Open Quantum Safe) | Proteção de senhas e chaves privadas (chave de sistema) e cofre de senhas do cliente (chave do cliente) |
| ML-DSA-65 (Dilithium3) | Assinatura digital pós-quântica | `oqs` | Assinatura de tokens JWT |
| AES-256-GCM | Cifra simétrica autenticada (AEAD) | `aes-gcm` | Camada de dados (DEM) no esquema híbrido KEM-DEM |
| Argon2id | Função de hash de senha | `argon2` | Hash da senha de login e das senhas do cofre, sempre antes da cifragem KEM-DEM |
| TLS 1.3 (rustls/aws-lc-rs) | Transporte seguro | `rustls`, `axum-server` | Criptografia do canal HTTP, com troca de chaves híbrida X25519MLKEM768 preferencial |

Além desses mecanismos, tokens opacos de uso único (token de ativação de conta e refresh token) são UUID v4 gerados pelo gerador aleatório do sistema operacional e guardados no Redis com prazo de validade; não dependem de nenhuma das primitivas acima.

---

## 1. ML-KEM / Kyber1024 — Encapsulamento de Chave Pós-Quântico

**O que é:** um KEM (Key Encapsulation Mechanism) é o equivalente pós-quântico de uma troca de chave assimétrica. Diferente de RSA ou Diffie-Hellman (quebráveis por um computador quântico via algoritmo de Shor), o Kyber é baseado no problema **Module-LWE** (Learning With Errors sobre reticulados), considerado resistente a ataques quânticos conhecidos.

**Por que Kyber1024 especificamente:** é o nível de parâmetro mais alto da família Kyber, correspondendo aproximadamente ao nível de segurança do AES-256. Padronizado pelo NIST sob o nome **ML-KEM** (FIPS 203).

**Como é usado no sistema — esquema híbrido KEM-DEM:**

Um KEM puro só encapsula uma chave simétrica de tamanho fixo, não cifra dados arbitrários diretamente. Por isso, o sistema implementa um esquema híbrido:

```
1. encapsulate(chave_pública) → (ciphertext_kem, segredo_compartilhado)
2. segredo_compartilhado (32 bytes) → usado diretamente como chave AES-256-GCM
3. AES-256-GCM cifra o dado real (hash de senha ou chave privada)
4. Resultado transportado = ciphertext_kem || nonce || ciphertext_aes
```

No sentido inverso (decapsulação):
```
1. decapsulate(chave_privada, ciphertext_kem) → segredo_compartilhado
2. segredo_compartilhado → chave AES-256-GCM
3. AES-256-GCM decifra o dado original
```

**Formato e tamanho do artefato cifrado:**

| Parte | Tamanho |
|---|---|
| `ciphertext_kem` (ML-KEM-1024) | 1.568 bytes |
| `nonce` (AES-GCM) | 12 bytes |
| `ciphertext_aes` | tamanho do dado + 16 bytes de tag de autenticação |

Para um hash Argon2id no formato PHC com os parâmetros atuais (cerca de 97 bytes), o artefato final tem aproximadamente 1.693 bytes, ou cerca de 3.386 caracteres quando codificado em hexadecimal. Senhas (de login e do cofre) são armazenadas/retornadas em hexadecimal; chaves privadas de clientes são armazenadas como bytes.

**Duas instâncias de par de chaves Kyber1024 existem no sistema:**

1. **Chave de sistema** (`API_MLKEM_PUBLIC_KEY` / `API_MLKEM_SECRET_KEY`, variáveis internas do processo) — pertence à própria API, carregada uma vez no boot a partir de arquivos `.bin` externos (fora do binário compilado, referenciados por caminho via `MLKEM_PUBLIC_KEY_PATH` e `MLKEM_SECRET_KEY_PATH` e mantidos em `/run/secrets/`). Usada para proteger:
   - A senha de login de cada cliente (`client.password`).
   - A chave privada de cada cliente (`client.secret_key`), inclusive quando o cliente fornece o próprio par de chaves em `PATCH /clients/me`.

2. **Chave do cliente** (`client.public_key` / `client.secret_key`) — gerada individualmente para cada cliente no momento do cadastro (`generate_quantum_keys()`), ou substituída por um par fornecido pelo cliente. A chave pública é usada para as operações de "cofre" (`POST /crypto/password/encrypt` e `POST /crypto/password/validate`); a chave privada correspondente fica protegida pela chave de sistema e só é liberada ao cliente em `POST /clients/me/keys/export`, mediante confirmação de senha.

---

## 2. ML-DSA-65 / Dilithium3 — Assinatura Digital Pós-Quântica

**O que é:** assinatura digital baseada em reticulados (Module-LWE/Module-SIS), resistente a ataques quânticos. Padronizada pelo NIST como **ML-DSA** (FIPS 204). O nível "65" corresponde ao antigo Dilithium3, um patamar intermediário-alto de segurança.

**Onde é usado:** assinatura dos **tokens JWT** emitidos pela API (`generate_pqc_jwt` / `validate_pqc_jwt`), substituindo algoritmos clássicos como HMAC-SHA256 ou RSA/ECDSA por uma assinatura resistente a computadores quânticos.

**Estrutura do token:**
```
header_base64.claims_base64.signature_base64
```
onde `signature = ML-DSA-65.sign(secret_key, header_base64 + "." + claims_base64)`, o header é `{"alg":"ML-DSA-65","typ":"JWT"}`, os claims são `sub` (ID do cliente), `iat` e `exp` (validade de 1 hora) e a codificação é Base64 URL-safe sem padding.

**Verificação:** a assinatura é verificada com a chave pública (`JWT_MLDSA_PUBLIC_KEY`) antes de os claims serem lidos, e só então a expiração é conferida.

**Defesa contra algorithm confusion:** o algoritmo de verificação é **sempre fixo** (`MLDSA_ALGORITHM`) — o valor do campo `alg` do header é apenas conferido contra o esperado, nunca usado para decidir dinamicamente qual chave/algoritmo aplicar na verificação. Isso elimina a classe de ataque onde um token forjado tenta trocar o algoritmo declarado para forçar uma verificação mais fraca.

**Gestão das chaves:** o par de assinatura (`JWT_MLDSA_SECRET_KEY` e `JWT_MLDSA_PUBLIC_KEY`) é carregado uma única vez no boot da aplicação, a partir de arquivos externos (`MLDSA_SECRET_KEY_PATH` e `MLDSA_PUBLIC_KEY_PATH`), mantido em memória via `OnceLock` pelo tempo de vida do processo — nunca embutido no binário compilado. O token não possui `kid`: há uma única chave ativa por vez.

---

## 3. AES-256-GCM — Cifra Simétrica Autenticada (AEAD)

**O que é:** AES no modo GCM (Galois/Counter Mode) é uma cifra **AEAD** (Authenticated Encryption with Associated Data) — cifra o conteúdo e, ao mesmo tempo, gera uma tag de autenticação que detecta qualquer adulteração do ciphertext. Diferente de um modo não autenticado (ex.: CBC puro), qualquer bit alterado no ciphertext faz a decifragem falhar explicitamente, em vez de produzir um plaintext corrompido silenciosamente.

**Por que 256 bits:** compatível com o nível de segurança dos parâmetros PQC escolhidos (Kyber1024, ML-DSA-65), evitando que a camada simétrica seja o elo mais fraco da cadeia.

**Onde é usado:** exclusivamente como a camada "DEM" (Data Encapsulation Mechanism) do esquema híbrido, cifrando o dado real após o segredo compartilhado ser obtido via KEM. A chave AES são os 32 bytes do segredo compartilhado do ML-KEM, usados diretamente (sem etapa adicional de derivação). Como o segredo compartilhado do ML-KEM tem 32 bytes uniformemente aleatórios e é novo a cada encapsulamento, cada cifragem usa uma chave AES diferente.

**Nonce:** 12 bytes, gerados aleatoriamente a cada operação de cifragem. Como a chave AES é única por cifragem (item acima), o risco de reutilização do par chave/nonce — que comprometeria a confidencialidade e a integridade no GCM — é desprezível.

---

## 4. Argon2id — Hash de Senha

**O que é:** Argon2id é a função vencedora da *Password Hashing Competition* (2015), recomendada atualmente pela OWASP para armazenamento de senhas. É *memory-hard*: exige quantidade significativa de memória RAM para ser computada, o que torna ataques de força bruta em hardware especializado (GPU/ASIC/FPGA) muito mais caros do que contra funções de hash tradicionais (SHA-256, MD5).

**Parâmetros usados:**

| Parâmetro | Valor |
|---|---|
| Variante | Argon2id, versão 0x13 |
| Memória (`m`) | 19 MiB (19.456 KiB) |
| Iterações (`t`) | 2 |
| Paralelismo (`p`) | 1 |
| Salt | 16 bytes aleatórios por senha |

Esses valores correspondem a uma das configurações mínimas recomendadas pela OWASP. Existe margem para aumentar o custo (mais memória e/ou iterações) ao custo de maior latência por requisição.

**Uso no sistema — um único método da biblioteca:** `hash_password` usa `Argon2::hash_password`, que produz uma string no formato PHC (`$argon2id$v=19$m=19456,t=2,p=1$salt$hash`), incluindo os parâmetros e o salt na própria string. Esse valor é depois cifrado com o esquema híbrido KEM-DEM (seção 1) antes de ser persistido ou devolvido, e comparado posteriormente via `Argon2::verify_password`. O mesmo mecanismo vale para:

- a senha de login da empresa-cliente (cifrada com a chave de sistema);
- as senhas de usuários finais do cliente, no cofre (cifradas com a chave pública do próprio cliente).

> **Mudança em relação à versão anterior:** o documento descrevia também um uso de Argon2id como KDF (`Argon2::hash_password_into`) para derivar chaves AES a partir de senhas. Esse uso **não existe no código atual**: nenhuma chave simétrica é derivada de senha; a única chave AES vem do segredo compartilhado do ML-KEM.

---

## 5. Fluxo de proteção de dados sensíveis do cliente

### Senha de login (`client.password`)
```
senha em texto plano
  → Argon2id (hash_password)         → hash em formato PHC
  → AES-256-GCM (chave de sistema, via KEM Kyber1024)  → ciphertext
  → armazenado como hex
```
Verificação: decapsula com a chave de sistema → decifra AES-GCM → reconstitui o hash PHC → compara com `Argon2::verify_password`. Qualquer falha em qualquer etapa (hex inválido, tag inválida, hash malformado) é tratada como "senha não confere".

### Chave privada do cliente (`client.secret_key`)
```
par de chaves Kyber1024 gerado no cadastro (ou fornecido pelo cliente em PATCH /clients/me)
  → chave privada cifrada com AES-256-GCM (chave de sistema, via KEM Kyber1024)
  → armazenada como bytes
```
A chave pública correspondente é armazenada sem cifragem adicional (é pública por definição) e usada pelo cofre. Ao receber um par fornecido pelo cliente, a API confere o tamanho e a estrutura de cada chave, mas não verifica se as duas formam de fato um par.

### Cofre de senhas do cliente (`/crypto/password/encrypt` e `/validate`)
```
encrypt:  senha → Argon2id → hash PHC
                → AES-256-GCM (chave pública do cliente, via KEM Kyber1024) → hex devolvido ao cliente
validate: hex → decapsula com a chave privada do cliente (decifrada com a chave de sistema)
              → decifra AES-GCM → hash PHC → Argon2::verify_password → true/false
```
A API não guarda o artefato do cofre: ele é devolvido ao sistema cliente, que o armazena. Um artefato adulterado, truncado ou gerado por outro cliente resulta em `valid: false`, não em erro.

### Tokens de sessão (JWT)
```
claims (sub, iat, exp)
  → assinado com ML-DSA-65 (chave de assinatura da API)
  → header.claims.signature, codificado em Base64 URL-safe sem padding
```
A revogação antecipada de sessões não altera o token: a API guarda no Redis o instante do último *abort* do cliente e rejeita tokens com `iat` menor ou igual a ele.

### Canal de transporte
Toda comunicação HTTP é servida sobre TLS (`rustls` com provedor `aws-lc-rs`), protegendo os dados em trânsito independentemente das camadas de aplicação descritas acima. O build habilita a opção `prefer-post-quantum` do rustls, que torna a troca de chaves híbrida **X25519MLKEM768** a preferida em conexões TLS 1.3 com clientes que a suportam.

Observações:
- O build também habilita o TLS 1.2 (`tls12`), onde não há troca de chaves híbrida; clientes que negociarem essa versão usam criptografia de chave pública clássica.
- A negociação do grupo híbrido não é verificada por teste automatizado. Recomenda-se confirmá-la em um ambiente de teste (por exemplo, com `openssl s_client -groups X25519MLKEM768` em OpenSSL 3.5 ou superior, ou por captura de handshake).

---

## 6. Gestão de chaves de sistema

As chaves mestras da aplicação (par ML-KEM de sistema e par ML-DSA de assinatura JWT) seguem o mesmo padrão de carregamento:

1. Armazenadas como arquivos binários **fora do código compilado**; o repositório inclui somente chaves de exemplo/desenvolvimento.
2. Referenciadas por caminho via variáveis de ambiente (`MLKEM_SECRET_KEY_PATH`, `MLKEM_PUBLIC_KEY_PATH`, `MLDSA_SECRET_KEY_PATH`, `MLDSA_PUBLIC_KEY_PATH`).
3. Em ambiente containerizado, montadas como *secrets* (ex.: `/run/secrets/*`), nunca copiadas para dentro da imagem.
4. Carregadas **uma única vez**, no boot da aplicação, e mantidas em memória (`OnceLock`) pelo tempo de vida do processo — evitando tanto a exposição de estarem embutidas no binário quanto o custo de I/O de disco a cada requisição. Se algum arquivo estiver ausente ou inválido, a API não inicia.
5. Geradas pelo binário auxiliar `generate_keys` (`cargo run --bin generate_keys`), que grava os quatro arquivos em `src/security/keys` (ou em `QSHIELD_KEYS_DIR`) e aguarda 5 segundos antes de sobrescrever, a menos que `QSHIELD_SKIP_WAIT` esteja definida.

A senha do servidor SMTP segue o mesmo padrão (arquivo apontado por `MAIL_PASSWORD_PATH`).

**Rotação:** não há suporte a duas chaves ativas (`kid`) nem ferramenta de re-cifragem. Trocar o par ML-KEM de sistema torna indecifráveis todas as senhas de login e chaves privadas de clientes já gravadas; trocar o par ML-DSA invalida todos os JWT emitidos. A rotação exige, portanto, janela de manutenção ou uma migração planejada.

---

## 7. Resumo de por que cada escolha foi feita

- **Kyber1024 / ML-KEM em vez de RSA/ECDH:** resistência a ataques de computador quântico (algoritmo de Shor quebra RSA/ECC, mas não quebra problemas baseados em reticulados nos parâmetros atuais conhecidos).
- **ML-DSA-65 em vez de HMAC/ECDSA para JWT:** mesma motivação — assinatura resistente a quebra quântica.
- **Esquema híbrido KEM-DEM em vez de KEM puro:** KEMs só encapsulam segredos de tamanho fixo; para cifrar dados de tamanho arbitrário (hash de senha, chave privada) é necessário combinar com uma cifra simétrica.
- **AES-256-GCM em vez de um modo não autenticado:** garante integridade e autenticidade do ciphertext, não só confidencialidade — qualquer adulteração é detectada na decifragem.
- **Argon2id em vez de SHA-256/bcrypt para senha:** resistência a ataques com hardware especializado, recomendação atual da OWASP.
- **Biblioteca `oqs` (Open Quantum Safe) em vez de implementação própria:** biblioteca de referência da comunidade PQC, evitando os riscos de uma implementação criptográfica caseira.

---

## 8. Limitações conhecidas e pontos de atenção

- **Chave de sistema como ponto único de falha:** quem obtiver o banco de dados *e* a chave ML-KEM de sistema consegue decifrar as senhas de login (hash Argon2id) e as chaves privadas de todos os clientes. O backend custodia as chaves por não haver componente cliente; esse risco residual é inerente ao modelo (ver T2 no documento de requisitos e modelo de ameaça).
- **Chave AES sem etapa de derivação:** o segredo compartilhado do ML-KEM é usado diretamente como chave AES-256. Isso é permitido pela especificação do ML-KEM (o segredo é uniformemente aleatório), mas não há separação de domínio nem dados associados (AAD) amarrando o ciphertext ao cliente ou ao campo de destino; um ciphertext válido poderia, em tese, ser movido entre campos protegidos pela mesma chave.
- **Custo do Argon2id no limite recomendado:** 19 MiB / 2 iterações / 1 thread é a configuração mínima. Avalie aumentar conforme o hardware de produção.
- **Sem rotação de chaves** (seção 6).
- **TLS 1.2 habilitado:** sem troca de chaves híbrida pós-quântica nessa versão (seção 5).
- **Desempenho medido:** em testes de carga com k6 (20 usuários virtuais, ~16 requisições por segundo por fluxo), o login — que inclui Argon2id e decapsulação ML-KEM — teve latência de 26 ms em média e 36 ms no p(95); cifragem e validação do cofre ficaram em torno de 22 ms de média e 26 ms no p(95), sem nenhuma falha. Detalhes na seção 7 da documentação da API.
