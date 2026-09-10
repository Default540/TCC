# Levantamento de Requisitos e Modelo de Ameaça

## 1. Contexto do sistema

API backend que fornece autenticação e operações criptográficas pós-quânticas para clientes pessoa jurídica (identificados por CNPJ). O sistema gera, custodia e opera pares de chaves ML-KEM (Kyber1024) por cliente, protege credenciais com Argon2id, e emite tokens de sessão assinados com ML-DSA-65. Não há frontend: toda a lógica de negócio, incluindo geração e custódia de chaves, reside no backend.

---

## 2. Requisitos Funcionais (RF)

| ID | Requisito | Descrição |
|---|---|---|
| RF01 | Registro de cliente | O sistema deve permitir o cadastro de uma empresa via CNPJ, nome e senha, gerando um par de chaves ML-KEM exclusivo para o cliente. |
| RF02 | Autenticação (login) | O sistema deve autenticar um cliente por CNPJ e senha, emitindo um token de sessão (JWT assinado com ML-DSA-65) e um refresh token. |
| RF03 | Renovação de sessão | O sistema deve permitir a renovação do token de acesso mediante apresentação de um refresh token válido e não expirado. |
| RF04 | Atualização de cadastro | O sistema deve permitir que o cliente atualize nome e senha da própria conta. |
| RF05 | Ativação de conta | O sistema deve permitir a ativação de uma conta (transição `DISABLED` → `ACTIVE`), associada a um período de tempo de sessão reservado. |
| RF06 | Encerramento de sessão (abort) | O sistema deve permitir o encerramento imediato da sessão ativa do cliente, revogando tokens emitidos antes desse momento. |
| RF07 | Cofre de segredo (encrypt) | O sistema deve permitir cifrar um valor arbitrário (ex.: senha/segredo) usando a chave pública do próprio cliente. |
| RF08 | Validação de segredo (validate) | O sistema deve permitir validar se um valor em texto plano corresponde a um segredo previamente cifrado via RF07. |
| RF09 | Exportação de chaves | O sistema deve permitir que o cliente exporte sua chave privada e pública, mediante reautenticação por senha. |
| RF10 | Verificação de duplicidade de CNPJ | O sistema não deve permitir o cadastro de dois clientes com o mesmo CNPJ. |
| RF11 (proposto) | Validação de CNPJ | O sistema deve validar o CNPJ quanto a formato, dígito verificador e, idealmente, situação cadastral ativa junto a fonte externa (Receita Federal/BrasilAPI). |
| RF12 (proposto) | Cadastro e verificação de e-mail | O sistema deve coletar e verificar a posse do e-mail do responsável pela conta, como canal de recuperação e notificação. |
| RF13 (proposto) | Recuperação de senha | O sistema deve oferecer um fluxo de recuperação de senha via e-mail verificado. |

---

## 3. Requisitos Não Funcionais (RNF)

| ID | Categoria | Requisito |
|---|---|---|
| RNF01 | Desempenho | Operações criptográficas de uso frequente (validação de JWT, verificação de senha) não devem depender de I/O de disco por requisição; chaves de sistema devem ser carregadas uma única vez em memória no boot. |
| RNF02 | Disponibilidade | Falhas do cache (Redis) não devem indisponibilizar o sistema; leituras devem degradar para a fonte de verdade (Postgres). |
| RNF03 | Escalabilidade | O uso de pool de conexões configurável (Postgres) e conexão multiplexada (Redis) deve suportar múltiplas requisições concorrentes sem serialização desnecessária. |
| RNF04 | Portabilidade de segredo | Nenhuma chave privada de sistema deve estar embutida no artefato de build (binário/imagem); todas devem ser injetadas em runtime. |
| RNF05 | Observabilidade | Eventos sensíveis (exportação de chave, falha de autenticação, revogação de sessão) devem ser registrados em log estruturado. |
| RNF06 | Compatibilidade de transporte | Comunicação deve ocorrer sobre TLS 1.3; recomenda-se a habilitação de troca de chaves híbrida pós-quântica (ex.: X25519MLKEM768) quando suportada pela biblioteca TLS. |
| RNF07 | Manutenibilidade | Erros de domínio devem ser tipados (não `String` livre), permitindo mapeamento correto para códigos HTTP e tratamento diferenciado por camada. |
| RNF08 | Conformidade | Tratamento de dados de responsáveis por pessoa jurídica (CPF, e-mail) deve observar a LGPD, incluindo base legal, retenção definida e mecanismo de exclusão. |

---

## 4. Requisitos de Segurança (RS)

| ID | Requisito |
|---|---|
| RS01 | Senhas de login nunca devem ser armazenadas ou transmitidas em texto plano; devem ser hasheadas com Argon2id antes de qualquer persistência. |
| RS02 | Toda comunicação cliente-servidor deve ocorrer sobre TLS. |
| RS03 | Tokens de sessão devem ser assinados digitalmente com algoritmo resistente a computador quântico (ML-DSA-65), com verificação de algoritmo fixa (sem confiar no header `alg` do token para seleção dinâmica). |
| RS04 | Chaves privadas de sistema (assinatura JWT e KEM) devem ser armazenadas fora do artefato de build, com acesso restrito e possibilidade de rotação sem recompilação. |
| RS05 | Endpoints que operam sobre material criptográfico sensível (exportação de chave) devem exigir reautenticação por senha, independentemente da validade do token de sessão. |
| RS06 | Endpoints sensíveis devem ser protegidos por controle de status de conta (ex.: `client_active`), impedindo uso por contas não ativas. |
| RS07 | Sessões devem ser revogáveis antes da expiração natural do token (mecanismo de *abort*/blocklist). |
| RS08 | O sistema deve implementar limitação de tentativas (rate limiting) em endpoints de autenticação e validação de segredo. |
| RS09 | Erros retornados ao cliente não devem revelar detalhes internos de implementação ou stack trace. |
| RS10 (proposto) | O sistema deve oferecer segundo fator de autenticação (MFA/TOTP) para operações de alto risco. |
| RS11 (proposto) | O sistema deve validar a existência real e a situação cadastral do CNPJ junto a fonte oficial, mitigando cadastro de empresas fictícias ou inativas. |

---

## 5. Modelo de Ameaça

### 5.1 Ativos a proteger

| Ativo | Descrição | Impacto se comprometido |
|---|---|---|
| A1 | Chave privada de assinatura JWT (sistema) | Permite forjar tokens de autenticação válidos para qualquer cliente, sem necessidade de senha. |
| A2 | Chave privada ML-KEM de sistema | Permite decifrar todas as senhas e chaves privadas de clientes armazenadas no banco. |
| A3 | Chaves privadas individuais dos clientes | Permitem operações de decapsulamento/assinatura em nome do cliente titular. |
| A4 | Hashes de senha dos clientes | Base para ataque offline de força bruta/dicionário caso extraídos. |
| A5 | Banco de dados (Postgres/Redis) | Contém todos os ativos acima em forma persistida. |
| A6 | Tokens de sessão em trânsito | Permitem personificação do cliente enquanto válidos. |

### 5.2 Agentes de ameaça considerados

- **Atacante externo não autenticado** — explora endpoints públicos, tenta força bruta, injeção, ou interceptação de tráfego.
- **Atacante externo autenticado** — cliente legítimo tentando escalar privilégios ou acessar dados de outros clientes.
- **Insider com acesso a infraestrutura** — acesso a backups, variáveis de ambiente, ou ao artefato de build.
- **Atacante com capacidade de computação quântica futura** — motivação central do uso de PQC; ameaça a criptografia clássica de chave pública, mitigada por Kyber/ML-DSA.

### 5.3 Tabela de ameaças, vulnerabilidades e mitigações

| # | Ameaça | Ativo afetado | Vulnerabilidade associada (se aplicável) | Mitigação |
|---|---|---|---|---|
| T1 | Extração de chave mestra do artefato de build | A1, A2 | Chaves embutidas via `include_bytes!` no binário compilado | Carregamento em runtime a partir de arquivo externo/secret manager, mantido fora do binário e do controle de versão |
| T2 | Comprometimento do banco de dados (SQLi, backup exposto, dump) | A3, A4, A5 | Ausência de camada adicional de proteção da chave privada do cliente além da chave de sistema | Avaliar envelope adicional (derivado de segredo do titular) conforme a exigência de negócio; caso não adotado, documentar o risco residual conscientemente |
| T3 | Forja de token de autenticação | A1, A6 | Chave de assinatura JWT comprometida (ver T1); ausência de suporte a rotação de chave (`kid`) | Proteção de A1 (ver T1); considerar suporte a `kid` para rotação futura |
| T4 | Força bruta de senha via endpoint de login/validate | A4 | Ausência de rate limiting identificada nos endpoints revisados | Implementar limitação de tentativas por IP/conta/janela de tempo |
| T5 | Interceptação de tráfego (man-in-the-middle) | A6 e todo dado em trânsito | Handshake TLS pode não estar utilizando troca de chave híbrida pós-quântica | Confirmar/configurar `kx_groups` explícitos com suporte híbrido PQ no provedor `rustls` |
| T6 | Exportação indevida de chave privada por conta não ativada | A3 | Endpoint de exportação sem exigência do middleware de status de conta ativa | Aplicar verificação de `client_active` também na rota de exportação |
| T7 | Sessão revogada continuar aceita por falha de infraestrutura | A6 | Tratamento de erro do cache de bloqueio como "ausência de bloqueio" (fail-open) em vez de negar acesso | Ajustar para fail-closed ou registrar alerta explícito em caso de falha na checagem de revogação |
| T8 | Cadastro com CNPJ inválido ou inexistente | Integridade cadastral | Validação atual limitada a comprimento de string, sem dígito verificador nem checagem de existência | Validação de dígito verificador (local) e consulta a fonte externa de situação cadastral |
| T9 | Personificação de titular de CNPJ por terceiro não autorizado | Integridade cadastral, confiança do sistema | Ausência de verificação de vínculo entre quem se cadastra e o CNPJ informado | Avaliar verificação de e-mail corporativo, CPF do responsável frente ao QSA, ou prova de posse de conta bancária, conforme criticidade do produto |
| T10 | Perda de acesso definitiva por esquecimento de senha | Continuidade de acesso do cliente | Ausência de canal de recuperação (sem e-mail cadastrado) | Implementação de fluxo de recuperação de senha via e-mail verificado |
| T11 | Vazamento de dado sensível via log ou resposta de erro | A3, A4 | Uso de mensagens de erro genéricas do tipo `String`, risco de detalhamento excessivo se não padronizado | Padronizar respostas de erro sem detalhes internos; auditar pontos de log quanto a dados sensíveis |
| T12 | Quebra de criptografia clássica por computador quântico (ameaça futura) | Todo dado protegido por criptografia assimétrica clássica, caso existente em outras camadas (ex.: TLS sem suporte híbrido) | Uso de curvas elípticas/RSA tradicionais no transporte, caso o suporte híbrido não esteja ativo | Uso de KEM/assinatura pós-quântica já adotado na aplicação (Kyber1024, ML-DSA-65); estender a mesma postura ao transporte TLS |

---

## 6. Escopo e limitações declaradas

- O sistema assume que o backend é o único responsável pela geração e custódia de material criptográfico dos clientes, por não haver componente cliente (frontend/aplicativo) capaz de gerar chaves localmente.
- A criticidade da validação de existência de CNPJ (nível de KYB) deve ser dimensionada de acordo com o uso pretendido do sistema — validação básica é considerada suficiente para estágio de prototipagem/TCC; uso em produção com movimentação financeira exigiria camada adicional de verificação e possivelmente conformidade regulatória (ex.: BACEN).
- Este documento deve ser revisado a cada mudança estrutural relevante (ex.: alteração no modelo de custódia de chave privada, adição de autenticação multifator, mudança de provedor de banco/cache).
