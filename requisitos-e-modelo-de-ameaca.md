# Levantamento de Requisitos e Modelo de Ameaça

> **Versão 2.0 — atualizada em 02/10/2026** com base no código-fonte do repositório (crate `tcc` 0.1.0), nos testes de integração e nos resultados dos testes de carga com k6. Cada requisito e cada ameaça agora traz uma coluna de **situação** (Atendido, Parcial, Pendente), e foram acrescentados novos requisitos e ameaças decorrentes das funcionalidades adicionadas desde a versão anterior (e-mail, ativação por link, exclusão de conta, assinatura, limite de requisições).

## 1. Contexto do sistema

API backend que fornece autenticação e operações criptográficas pós-quânticas para clientes pessoa jurídica (identificados por CNPJ e e-mail). O sistema gera, custodia e opera pares de chaves ML-KEM (Kyber1024) por cliente, protege credenciais com Argon2id, emite tokens de sessão assinados com ML-DSA-65, verifica a posse do e-mail por link de ativação e controla o acesso por período de assinatura. Não há frontend: toda a lógica de negócio, incluindo geração e custódia de chaves, reside no backend.

Componentes: API em Rust (Axum, TLS via rustls), PostgreSQL (fonte de verdade), Redis (cache, tokens, sessões, contadores) e servidor SMTP (e-mail de ativação).

---

## 2. Requisitos Funcionais (RF)

| ID | Requisito | Descrição | Situação |
|---|---|---|---|
| RF01 | Registro de cliente | Cadastro de uma empresa via CNPJ, nome, **e-mail** e senha (`POST /clients`), gerando um par de chaves ML-KEM exclusivo para o cliente. A conta nasce `DISABLED`. | Atendido |
| RF02 | Autenticação (login) | Autenticar por **CNPJ ou e-mail** e senha (`POST /login`), emitindo um JWT assinado com ML-DSA-65. Refresh token e dados da assinatura são emitidos apenas para conta `ACTIVE` com assinatura vigente. | Atendido |
| RF03 | Renovação de sessão | Renovar o token de acesso com um refresh token válido, de uso único e com validade de 2 horas (`POST /login/refresh`). | Atendido |
| RF04 | Atualização de cadastro | Atualizar nome, senha e/ou par de chaves próprio (`PATCH /clients/me`), exigindo a senha atual. O campo `email` é aceito mas **não é aplicado**. | Parcial |
| RF05 | Ativação de conta | Transição `DISABLED` → `ACTIVE` por link de ativação enviado ao e-mail (`GET /clients/active?token=...`), com token de uso único e validade de 7 dias. *(Na versão anterior, a ativação era uma rota autenticada.)* | Atendido |
| RF06 | Encerramento de sessão (abort) | Encerrar imediatamente as sessões do cliente, revogando tokens emitidos até aquele momento (`POST /clients/me/subscription/abort`). O abort é fechado no login seguinte e, nesse momento, encerra a vigência da assinatura. | Atendido |
| RF07 | Cofre de segredo (encrypt) | Cifrar uma senha usando a chave pública do próprio cliente (`POST /crypto/password/encrypt`). | Atendido |
| RF08 | Validação de segredo (validate) | Validar se uma senha em texto plano corresponde a um artefato gerado via RF07 (`POST /crypto/password/validate`). | Atendido |
| RF09 | Exportação de chaves | Exportar a chave privada e a pública, mediante reautenticação por senha (`POST /clients/me/keys/export`). | Atendido |
| RF10 | Verificação de duplicidade | Não permitir dois clientes com o mesmo CNPJ **nem com o mesmo e-mail** (restrições `UNIQUE` no banco). | Atendido |
| RF11 | Validação de CNPJ | Validar formato e dígito verificador (feito, localmente) e, idealmente, a situação cadastral junto a fonte externa (Receita Federal/BrasilAPI) (não feito). | Parcial |
| RF12 | Cadastro e verificação de e-mail | Coletar e verificar a posse do e-mail do responsável (e-mail obrigatório; posse verificada pelo link de ativação). | Atendido |
| RF13 | Recuperação de senha | Fluxo de recuperação de senha via e-mail verificado. O canal (e-mail) já existe, mas o fluxo não foi implementado. | Pendente |
| RF14 (novo) | Reenvio do e-mail de ativação | Reenviar o link de ativação (`POST /clients/me/resend`), reaproveitando o token ainda válido. | Atendido |
| RF15 (novo) | Exclusão de conta | Excluir a conta e todos os dados associados, com exclusão em cascata (`DELETE /clients/me`). Atende ao mecanismo de exclusão do RNF08, mas sem confirmação de senha. | Atendido |
| RF16 (novo) | Gestão de assinatura | Registrar (`POST /clients/me/subscription`) e estender (`POST /clients/me/subscription/extend`) o período de acesso. Não há integração com pagamento. | Atendido |
| RF17 (novo) | Cota gratuita | Contas sem assinatura vigente podem fazer até 10 chamadas somadas às rotas de cofre. | Atendido |

---

## 3. Requisitos Não Funcionais (RNF)

| ID | Categoria | Requisito | Situação |
|---|---|---|---|
| RNF01 | Desempenho | Operações criptográficas de uso frequente (validação de JWT, verificação de senha) não devem depender de I/O de disco por requisição; chaves de sistema devem ser carregadas uma única vez em memória no boot. | Atendido (`OnceLock`) |
| RNF02 | Disponibilidade | Falhas do cache (Redis) não devem indisponibilizar o sistema; leituras devem degradar para a fonte de verdade (Postgres). | **Não atendido**: erro de Redis na leitura do cliente é propagado como 500, e o limitador de requisições também falha com 500 |
| RNF03 | Escalabilidade | Pool de conexões configurável (Postgres: 5 a 20 conexões) e conexão multiplexada (Redis) para suportar múltiplas requisições concorrentes. | Atendido; ver RNF09 |
| RNF04 | Portabilidade de segredo | Nenhuma chave privada de sistema deve estar embutida no artefato de build (binário/imagem); todas devem ser injetadas em runtime. | Atendido (caminhos por variável de ambiente; *secrets* no Docker) |
| RNF05 | Observabilidade | Eventos sensíveis (exportação de chave, falha de autenticação, revogação de sessão) devem ser registrados em log estruturado. | Parcial: eventos registrados via `tracing` com campos (client_id, CNPJ), porém em formato de texto, não JSON |
| RNF06 | Compatibilidade de transporte | Comunicação sobre TLS 1.3; recomenda-se troca de chaves híbrida pós-quântica (X25519MLKEM768). | Parcial: `prefer-post-quantum` habilitado, porém o TLS 1.2 também está habilitado e a negociação híbrida não é verificada por teste |
| RNF07 | Manutenibilidade | Erros de domínio tipados (não `String` livre), com mapeamento correto para códigos HTTP e tratamento por camada. | Atendido (`ServiceError`, `RepoError`, `CryptoError`, `JwtError`, `MailError`) |
| RNF08 | Conformidade | Tratamento de dados do responsável por pessoa jurídica (CPF, e-mail) observando a LGPD: base legal, retenção definida e mecanismo de exclusão. | Parcial: exclusão implementada (RF15); base legal e política de retenção não definidas no código |
| RNF09 (novo) | Desempenho | Tempo de resposta abaixo de 1.000 ms nos fluxos de login, cifragem e validação sob carga moderada. | Atendido: ver seção 7 |

---

## 4. Requisitos de Segurança (RS)

| ID | Requisito | Situação |
|---|---|---|
| RS01 | Senhas de login nunca devem ser armazenadas ou transmitidas em texto plano; devem ser hasheadas com Argon2id antes de qualquer persistência. | Atendido (Argon2id e, em seguida, cifra KEM-DEM) |
| RS02 | Toda comunicação cliente-servidor deve ocorrer sobre TLS. | Atendido |
| RS03 | Tokens de sessão assinados com algoritmo resistente a computador quântico (ML-DSA-65), com verificação de algoritmo fixa. | Atendido |
| RS04 | Chaves privadas de sistema fora do artefato de build, com acesso restrito e possibilidade de rotação sem recompilação. | Parcial: carregamento externo atendido; rotação não recompila, mas invalida dados e tokens existentes (sem `kid` nem re-cifragem) |
| RS05 | Endpoints que operam sobre material criptográfico sensível (exportação de chave) devem exigir reautenticação por senha. | Atendido |
| RS06 | Endpoints sensíveis protegidos por controle de status de conta (`client_active`). | **Parcial**: aplicado às rotas de assinatura; **não** aplicado a `/clients/me/keys/export` nem a `/crypto/password/*` |
| RS07 | Sessões revogáveis antes da expiração natural do token (abort/blocklist). | Atendido, com ressalva de falha aberta (T7) |
| RS08 | Limitação de tentativas (rate limiting) em endpoints de autenticação e validação de segredo. | Parcial: limite por IP e rota nas rotas de conta e autenticação; `/crypto/password/*` não coberta; sem limite por conta |
| RS09 | Erros retornados ao cliente não devem revelar detalhes internos de implementação ou stack trace. | Parcial: 500 sempre genérico ("Ops! Algo deu errado"); erros criptográficos e de unicidade de assinatura ainda expõem texto técnico em respostas 400 |
| RS10 (proposto) | Segundo fator de autenticação (MFA/TOTP) para operações de alto risco. | Pendente |
| RS11 (proposto) | Validar a existência real e a situação cadastral do CNPJ junto a fonte oficial. | Pendente |
| RS12 (novo) | Respostas de login não devem permitir distinguir "conta inexistente" de "senha incorreta". | Atendido nas mensagens (401 "Credenciais inválidas"); diferença de tempo de resposta ainda possível |
| RS13 (novo) | Tokens de ativação e refresh devem ser de uso único e com prazo de validade. | Atendido (consumidos por `GETDEL` no Redis; validade de 7 dias e 2 horas, respectivamente) |

---

## 5. Modelo de Ameaça

### 5.1 Ativos a proteger

| Ativo | Descrição | Impacto se comprometido |
|---|---|---|
| A1 | Chave privada de assinatura JWT (sistema) | Permite forjar tokens de autenticação válidos para qualquer cliente, sem necessidade de senha. |
| A2 | Chave privada ML-KEM de sistema | Permite decifrar todas as senhas e chaves privadas de clientes armazenadas no banco. |
| A3 | Chaves privadas individuais dos clientes | Permitem operações de decapsulamento em nome do cliente titular e a leitura de qualquer artefato do cofre desse cliente. |
| A4 | Hashes de senha dos clientes | Base para ataque offline de força bruta/dicionário caso extraídos. |
| A5 | Banco de dados e cache (Postgres/Redis) | Contêm todos os ativos acima em forma persistida, além de tokens de ativação, refresh tokens e carimbos de revogação. |
| A6 | Tokens de sessão em trânsito | Permitem personificação do cliente enquanto válidos. |
| A7 (novo) | Caixa de e-mail do responsável e tokens de ativação | A posse do e-mail é o único fator de verificação do cadastro; o token de ativação, enquanto válido, ativa a conta. |
| A8 (novo) | Credenciais SMTP | Permitem enviar e-mails em nome do sistema. |

### 5.2 Agentes de ameaça considerados

- **Atacante externo não autenticado** — explora endpoints públicos, tenta força bruta, injeção, enumeração de contas ou interceptação de tráfego.
- **Atacante externo autenticado** — cliente legítimo tentando escalar privilégios, acessar dados de outros clientes ou abusar da cota/assinatura.
- **Insider com acesso a infraestrutura** — acesso a backups, variáveis de ambiente, arquivos de *secrets* ou ao artefato de build.
- **Atacante com capacidade de computação quântica futura** — motivação central do uso de PQC; ameaça a criptografia clássica de chave pública, mitigada por Kyber/ML-DSA.

### 5.3 Tabela de ameaças, vulnerabilidades e mitigações

| # | Ameaça | Ativo afetado | Situação | Vulnerabilidade / estado atual | Mitigação |
|---|---|---|---|---|---|
| T1 | Extração de chave mestra do artefato de build | A1, A2 | **Mitigada** | Chaves não são mais embutidas no binário; são lidas em runtime de arquivos externos. Risco residual: o diretório `src/security/keys` não está no `.gitignore` e o `docker-compose-example.yml` lê as chaves dali. | Carregamento em runtime a partir de arquivo/secret; garantir que o repositório contenha apenas chaves de desenvolvimento e adicionar `src/security/keys/` ao `.gitignore` |
| T2 | Comprometimento do banco de dados (SQLi, backup exposto, dump) | A3, A4, A5 | **Aberta (risco residual)** | A chave privada do cliente é protegida somente pela chave de sistema: dump do banco + vazamento da chave de sistema expõe tudo. Consultas usam `sqlx` parametrizado (sem concatenação de SQL). | Avaliar envelope adicional (derivado de segredo do titular) conforme a exigência de negócio; caso não adotado, documentar o risco residual conscientemente |
| T3 | Forja de token de autenticação | A1, A6 | Parcial | Proteção de A1 (T1); ausência de suporte a rotação de chave (`kid`) | Considerar suporte a `kid` para rotação futura |
| T4 | Força bruta de senha via login/validate | A4 | **Parcial** | Há limite por IP e rota (janela fixa de 60 s; desativado se `RATE_LIMIT_MAX_REQUESTS` estiver vazio). Não há limite por conta; `/crypto/password/*` não passa pelo limite; atrás de proxy reverso todos os clientes compartilham o mesmo IP. | Limite por conta/CNPJ e por IP real (cabeçalho de proxy confiável); cobrir `/crypto/password/*`; bloqueio progressivo |
| T5 | Interceptação de tráfego (man-in-the-middle) | A6 e todo dado em trânsito | Parcial | `prefer-post-quantum` habilitado no rustls (X25519MLKEM768 preferencial no TLS 1.3); TLS 1.2 também habilitado; sem verificação automatizada do handshake | Verificar a negociação em ambiente de teste e, se possível, desabilitar o TLS 1.2 |
| T6 | Exportação indevida de chave privada por conta não ativada | A3 | **Aberta** | A rota `/clients/me/keys/export` exige token e senha, mas **não** passa pelo middleware `client_active` | Aplicar `client_active` também nessa rota |
| T7 | Sessão revogada continuar aceita por falha de infraestrutura | A6 | **Aberta** | A checagem de revogação trata erro de Redis como "sem bloqueio" (fail-open) | Ajustar para fail-closed ou registrar alerta explícito em caso de falha na checagem |
| T8 | Cadastro com CNPJ inválido ou inexistente | Integridade cadastral | Parcial | Dígitos verificadores são validados localmente; não há consulta de existência. Qualquer CNPJ matematicamente válido é aceito, o que também facilita contornar a cota gratuita criando várias contas (combinadas com e-mails distintos). | Consulta a fonte externa de situação cadastral (RF11/RS11) |
| T9 | Personificação de titular de CNPJ por terceiro não autorizado | Integridade cadastral, confiança do sistema | **Parcial** | A verificação de e-mail comprova a posse de uma caixa de correio, mas não o vínculo dela com o CNPJ informado | Avaliar e-mail corporativo do domínio da empresa, CPF do responsável frente ao QSA, ou prova de posse de conta bancária, conforme criticidade do produto |
| T10 | Perda de acesso definitiva por esquecimento de senha | Continuidade de acesso do cliente | **Aberta** | O e-mail existe, mas o fluxo de recuperação (RF13) não foi implementado | Fluxo de recuperação por e-mail verificado, com token de uso único; considerar o impacto sobre as chaves do cliente |
| T11 | Vazamento de dado sensível via log ou resposta de erro | A3, A4 | **Mitigada em grande parte** | 500 retorna sempre mensagem genérica (com teste automatizado); detalhes vão só ao log. Restam textos técnicos em respostas 400 (erros criptográficos; nome de constraint na assinatura duplicada). | Padronizar essas respostas; auditar logs quanto a dados sensíveis (o log de exportação registra CNPJ) |
| T12 | Quebra de criptografia clássica por computador quântico (ameaça futura) | Todo dado protegido por criptografia clássica de chave pública | Parcial | KEM/assinatura pós-quânticos na aplicação (Kyber1024, ML-DSA-65); transporte depende de T5 | Estender a mesma postura ao transporte TLS |
| T13 (novo) | Enumeração de contas | A5, privacidade | Parcial | Login unificado em 401 "Credenciais inválidas" (corrigido). O cadastro ainda informa CNPJ ou e-mail já existentes, e o tempo de resposta do login difere quando a conta não existe (Argon2id não é calculado). | Resposta uniforme no cadastro (confirmação por e-mail) e cálculo de hash fictício no login |
| T14 (novo) | Abuso do envio de e-mail (spam/mail bombing) e do link de ativação | A7, A8 | Parcial | O reenvio exige login e passa pelo limite por IP; o token de ativação é de uso único, mas a ativação usa `GET` (pré-visualizadores de e-mail podem consumir o link); a falha no envio no cadastro é só registrada em log. | Limite por conta no reenvio; confirmação da ativação por `POST` ou página intermediária |
| T15 (novo) | Exclusão destrutiva de conta por token roubado | A3, A5 | **Aberta** | `DELETE /clients/me` não exige senha nem reautenticação | Exigir senha (ou e-mail de confirmação) na exclusão |
| T16 (novo) | Sessões antigas continuarem válidas após troca de senha | A6 | **Aberta** | `PATCH /clients/me` emite novo token mas não revoga os anteriores nem os refresh tokens | Revogar sessões na troca de senha |
| T17 (novo) | Indisponibilidade por falha do Redis | Disponibilidade | **Aberta** | Leitura do cliente, limite por IP e fluxos de token dependem do Redis, sem degradação para o Postgres (RNF02) | Fallback no Postgres para leituras de cliente; decisão explícita fail-open/fail-closed por camada |
| T18 (novo) | Uso do serviço sem pagamento (abuso de assinatura) | Integridade do modelo de negócio | **Aberta** | Qualquer conta `ACTIVE` cria a própria assinatura, por qualquer período futuro; não há integração de pagamento. Além disso, a assinatura é considerada vigente enquanto `expires_at` estiver no futuro, mesmo com `starts_at` posterior. | Integrar a emissão da assinatura a um provedor de pagamento ou a um fluxo administrativo; considerar `starts_at` na checagem de vigência |

---

## 6. Escopo e limitações declaradas

- O sistema assume que o backend é o único responsável pela geração e custódia de material criptográfico dos clientes, por não haver componente cliente (frontend/aplicativo) capaz de gerar chaves localmente.
- A criticidade da validação de existência de CNPJ (nível de KYB) deve ser dimensionada de acordo com o uso pretendido do sistema — validação básica é considerada suficiente para estágio de prototipagem/TCC; uso em produção com movimentação financeira exigiria camada adicional de verificação e possivelmente conformidade regulatória (ex.: BACEN).
- Este documento deve ser revisado a cada mudança estrutural relevante (ex.: alteração no modelo de custódia de chave privada, adição de autenticação multifator, mudança de provedor de banco/cache).

---

## 7. Evidências de teste

### 7.1 Testes de integração automatizados

Os testes em `tests/` sobem a aplicação em porta aleatória, com PostgreSQL e Redis reais, e cobrem: cadastro (CNPJ formatado e sem formatação), login por CNPJ e por e-mail, refresh, atualização (nome, senha e par de chaves), ativação por link, abort (com verificação de que o token anterior é rejeitado), exclusão, registro de assinatura, cifragem, validação e exportação de chaves, e a ausência de vazamento de erro interno do banco no cadastro.

**Sem cobertura automatizada identificada:** limite de requisições por IP, cota gratuita, extensão de assinatura, reenvio de e-mail, uso das rotas de cofre e de exportação por conta `DISABLED`, falha do Redis e negociação do TLS híbrido.

### 7.2 Testes de carga (k6)

Três cenários, cada um com até 20 usuários virtuais em 3 estágios ao longo de 1 min 40 s e ~1 s de espera entre requisições (≈ 16 req/s por fluxo):

| Fluxo | Requisições | Falhas | Média | p(95) | Máxima |
|---|---|---|---|---|---|
| Login | 1.575 | 0,00% | 26,20 ms | 35,68 ms | 53,91 ms |
| Encrypt (`/crypto/password/encrypt`) | 1.580 | 0,00% | 22,78 ms | 26,52 ms | 36,10 ms |
| Validate (`/crypto/password/validate`) | 1.580 | 0,00% | 22,07 ms | 26,01 ms | 42,99 ms |

Todas as verificações (status 200 e tempo de resposta inferior a 1.000 ms) passaram nos três cenários, atendendo ao RNF09.

Ressalvas: (a) trata-se de carga leve, não de teste de saturação; (b) a taxa de ~15,7 req/s no login a partir de um único IP excederia 60 req/min, o que indica que o limite por IP estava desativado ou elevado durante o teste, e essa configuração deve ser registrada junto aos resultados; (c) hardware, tipo de build (debug ou release) e topologia não constam da saída do k6.
