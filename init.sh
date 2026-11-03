#!/bin/bash
set -e

if [ ! -f .env ]; then
    echo "=== Aviso: .env não encontrado. Copiando de .env.example ==="
    cp .env.example .env
fi
set -a; source .env; set +a

PG_CONTAINER="${PG_CONTAINER:-api_crypto_postgres}"   # container_name do seu db/docker-compose.yml
RUST_IMAGE="rust:1.96-slim"                            # mesma versão do Dockerfile do projeto

echo "=== 1. Configurando arquivos de ambiente e Docker ==="
[ -f db/docker-compose.yml ] || cp db/docker-compose-example.yml db/docker-compose.yml
[ -f docker-compose.yml ] || cp docker-compose-example.yml docker-compose.yml
[ -f Dockerfile ] || cp Dockerfile.example Dockerfile

echo "=== 2. Subindo o banco de dados e o Redis ==="
docker compose -f db/docker-compose.yml --env-file .env up -d --wait --remove-orphans

echo "=== 3. Migrations e chaves criptográficas (compilação com o banco online) ==="
docker run --rm -v "$(pwd)":/app -w /app \
  -v api_cargo_registry:/usr/local/cargo/registry \
  -v api_cargo_target:/app/target \
  --network "container:${PG_CONTAINER}" \
  -e DATABASE_URL="postgresql://${DB_USER}:${DB_PASSWORD}@localhost:5432/${DB_NAME}" \
  -e SQLX_OFFLINE=false \
  -e QSHIELD_SKIP_WAIT=1 \
  "$RUST_IMAGE" sh -c "
    apt-get update &&
    apt-get install -y --no-install-recommends pkg-config libssl-dev cmake clang libclang-dev gcc g++ make &&
    cargo install sqlx-cli --no-default-features --features postgres &&
    sqlx migrate run --source src/database/migrations &&
    cargo run --bin generate_keys"

if [ -d "./src/security/keys" ]; then
    sudo chown -R "$USER":"$USER" ./src/security/keys || true
fi
echo "-> Chaves geradas em ./src/security/keys/"

echo "=== 4. Construindo e subindo a API ==="
docker compose --env-file .env up --build