#!/usr/bin/env bash
# Configuração inicial + subida da stack (build ONLINE, sem .sqlx).
set -euo pipefail
cd "$(dirname "$0")"

if [ ! -f .env ]; then
    echo "=== Aviso: .env não encontrado. Copiando de .env.example (revise as senhas) ==="
    cp .env.example .env
fi
set -a; source .env; set +a

KEYS_DIR="${SECRETS_DIR:-./src/security/keys}"
export SECRETS_DIR="$KEYS_DIR"
IMAGE="api_crypto:local"
CLI_IMAGE="api_sqlx_cli:local"

echo "=== 1. Arquivos de ambiente e Docker ==="
[ -f docker-compose.yml ] || cp docker-compose-example.yml docker-compose.yml
[ -f Dockerfile ]         || cp Dockerfile.example Dockerfile

echo "=== 2. Subindo Postgres, Redis e Mailpit ==="
docker compose up -d --wait postgres-saas redis-saas mailpit

echo "=== 3. Aplicando migrations (o build online precisa do schema pronto) ==="
docker build --target sqlx-cli -t "$CLI_IMAGE" .
docker run --rm --network host \
    -v "$(pwd)/src/database/migrations:/migrations:ro" \
    "$CLI_IMAGE" sqlx migrate run --source /migrations --database-url "$DATABASE_URL"

echo "=== 4. Compilando a imagem da API (queries validadas contra o banco) ==="
docker build --network host --build-arg DATABASE_URL="$DATABASE_URL" -t "$IMAGE" .

echo "=== 5. Chaves criptográficas (só gera se não existirem) ==="
mkdir -p "$KEYS_DIR"
present=0
for f in mlkem_public_key mlkem_secret_key mldsa_public_key mldsa_secret_key; do
    if [ -f "$KEYS_DIR/$f.bin" ]; then present=$((present + 1)); fi
done

if [ "$present" -eq 0 ]; then
    # O generate_keys grava sempre em /keys (caminho fixo no código).
    docker run --rm --user "$(id -u):$(id -g)" \
        -v "$(cd "$KEYS_DIR" && pwd):/keys" \
        "$IMAGE" generate_keys

    for f in mlkem_public_key mlkem_secret_key mldsa_public_key mldsa_secret_key; do
        if [ ! -f "$KEYS_DIR/$f.bin" ]; then
            echo "ERRO: $f.bin não foi gerado em $KEYS_DIR (o generate_keys gravou em outro lugar?)." >&2
            exit 1
        fi
    done
    chmod 600 "$KEYS_DIR"/*.bin
    echo "-> Chaves geradas em $KEYS_DIR/ (faça backup offline)"
elif [ "$present" -eq 4 ]; then
    echo "-> Chaves já existem, mantidas."
else
    echo "ERRO: conjunto de chaves incompleto em $KEYS_DIR." >&2
    echo "Restaure o backup; gerar de novo invalidaria as chaves existentes." >&2
    exit 1
fi

# O mailpit não valida a senha; o app só exige que o arquivo exista.
[ -f "$KEYS_DIR/mail_password.txt" ] || printf 'mailpit' > "$KEYS_DIR/mail_password.txt"

echo "=== 6. Subindo a API ==="
if ! docker compose up -d --wait; then
    echo "ERRO: a stack não ficou saudável. Últimas linhas do log da API:" >&2
    docker compose logs --tail=50 api >&2
    exit 1
fi

echo "API: https://localhost:${PORT} | Mailpit: http://localhost:8025"
echo "=== Logs da API (Ctrl+C só para de acompanhar; os containers continuam rodando) ==="
docker compose logs -f api