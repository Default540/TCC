# 🔒 API de Criptografia Pós-Quântica (PQC) para PMEs

> TCC — Curso de Analista de Sistemas, IFRS - Campus Rio Grande

## Sobre o Projeto

API de criptografia pós-quântica que busca oferecer proteção para pequenas e médias empresas,
principalmente startups que não possuem estrutura própria para implementar (ou preferem delegar)
o processamento seguro de senhas. O projeto parte da premissa de que essas empresas pretendem se
manter no mercado por muitos anos, e adota PQC (ML-KEM para encapsulamento de chaves e ML-DSA para
assinatura de tokens) como diferencial competitivo desde já, evitando a necessidade de migração
futura quando algoritmos clássicos (RSA/ECC) se tornarem vulneráveis a computadores quânticos.

## Stack

- Rust (Axum, SQLx, oqs 0.11 / liboqs 0.13)
- PostgreSQL + Redis
- ML-KEM-1024 (encapsulamento de chaves) e ML-DSA-65 (assinatura de tokens)

## Estrutura do repositório

```
├── src/
│   ├── controller/       # camada HTTP
│   ├── domain/           # services, models, dtos, payloads
│   ├── database/         # repository + migrations
│   ├── routes/           # rotas e middlewares
│   ├── security/         # chaves (keys/) e certificados (certificate/)
│   ├── utils/            # cripto.rs, jwt.rs
│   └── bin/generate_keys.rs
├── tests/
├── db/docker-compose-example.yml
├── docker-compose-example.yml
├── Dockerfile.example
└── Cargo.toml
```

> **Nota:** este repositório contém apenas os arquivos `-example` (`docker-compose-example.yml`,
> `db/docker-compose-example.yml`, `Dockerfile.example`, `.env.example`). Eles servem como **molde**
> para quem tem acesso ao projeto montar seu próprio ambiente de desenvolvimento ou teste — copie-os
> sem o sufixo `-example` e ajuste os valores localmente. Os arquivos reais (`.env`, `.env.dev`,
> `docker-compose.yml`, `Dockerfile`) não são versionados (ver `.gitignore`).

## Pré-requisitos

- Rust (versão do `Cargo.toml`/`rust-toolchain`, se houver)
- Docker + Docker Compose
- sqlx-cli: `cargo install sqlx-cli` (ou via `cargo-binstall`, ver `Dockerfile.example`)

## Configuração do ambiente

1. Copiar os arquivos de exemplo para suas versões locais:

   ```
   cp .env.example .env.dev
   cp docker-compose-example.yml docker-compose-dev.yml
   cp db/docker-compose-example.yml db/docker-compose-dev.yml
   cp Dockerfile.example Dockerfile.dev
   ```

2. Preencher `.env.dev` com os valores locais (banco, Redis, caminhos de chave/certificado).
3. Subir banco/Redis:

   ```
   docker compose -f db/docker-compose-dev.yml --env-file .env.dev up -d
   ```

## Chaves criptográficas (obrigatório antes de rodar)

As chaves ML-KEM/ML-DSA em `src/security/keys/*.bin` e os certificados de dev em
`src/security/certificate/*-dev.pem` **são material de desenvolvimento/teste**, mantidos localmente
por praticidade — não são segredos de produção. Para gerar um novo par:

```
cargo run --bin generate_keys
```

Aponte `MLDSA_SECRET_KEY_PATH`, `MLDSA_PUBLIC_KEY_PATH`, `MLKEM_SECRET_KEY_PATH`,
`MLKEM_PUBLIC_KEY_PATH`, `CERT_PATH`, `CERT_KEY_PATH` no `.env.dev` para os arquivos gerados/copiados.

## Executando (modo dev)

```
dotenv -f .env.dev -- cargo migrate
dotenv -f .env.dev -- cargo db-prepare
cargo run
```

## Build otimizado (opcional)

Para uma imagem com `SQLX_OFFLINE` e binário instalado (sem `cargo run` em runtime), ver `Dockerfile.example`.

## Testes

```
dotenv -f .env.dev -- cargo tests
```

> ⚠️ Atualmente a suíte de integração usa o mesmo `DATABASE_URL`/`REDIS_URL` do ambiente de dev
> (ver `tests/common/mod.rs`). Evite rodar contra uma base com dados que você não quer perder.

## Status conhecido

Os problemas de setup já identificados (migration/tabela `clients` ausente ao rodar testes sem
`cargo migrate` antes, URL externa de `cargo-binstall` no `Dockerfile.example`) já foram resolvidos.
Este projeto está em desenvolvimento ativo — podem existir erros lógicos ainda não descobertos;
issues são bem-vindas para quem tiver acesso ao repositório.
