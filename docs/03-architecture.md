# E6 Code — Arquitetura

Versão de 24/12/2026

> Códigos como P15 ou L4 apontam para o registro interno de decisões do projeto, que não faz parte deste repositório.

O E6 Code tem um núcleo em Rust (e6d) que roda as CLIs dos agentes, guarda memória, worktrees e a fila de aprovações, e clientes (desktop Tauri e, depois, iPhone) que comandam esse núcleo pelo mesmo protocolo WebSocket. Toda CLI recebe o servidor MCP do E6, que é onde vivem a memória compartilhada e as capacidades; por isso trocar de CLI não perde nada.

Itens marcados **\[verificar\]** vêm de documentação lida em 18/12/2026 e devem ser confirmados com a versão instalada da CLI antes de implementar o adapter. Premissas P1 a P16 estão no documento de Visão.

## Visão geral

```text
 ┌────────────── Clientes ──────────────┐
 │  Desktop (Tauri + React)              │   iPhone (Tauri Mobile, mesma UI)  [fase 2]
 └───────────────┬──────────────────────┘          │
                 │ WebSocket + JSON (local ou TLS via LAN/Tailscale)
 ┌───────────────▼───────────────────────────────────▼──────────────┐
 │ e6d — núcleo Rust (tokio)                                        │
 │  api (axum ws) · orquestração · fila de aprovações · disco       │
 │  memória (SQLite + FTS5 + vetores) · git/worktrees · protocolo   │
 │  supervisor de sessões ──► adapters de CLI                       │
 └──────┬───────────────────────────┬───────────────────────────────┘
        │ processos filhos          │ socket Unix + token por sessão
 ┌──────▼──────────────────┐   ┌────▼────────────┐
 │ claude · codex ·        │◄──│ e6-mcp (stdio)   │  servidor MCP do E6,
 │ opencode · agy · grok   │   │ iniciado por     │  um por sessão de CLI
 │ (um por bot/sessão,     │   │ cada CLI         │
 │  cwd = worktree do bot) │   └─────────────────┘
 └─────────────────────────┘
```

O desktop inicia o e6d como processo separado e encerra junto com ele (P4). Num servidor, o mesmo binário roda sozinho com `e6d serve`. O desktop fala com o e6d pelo mesmo protocolo que o iPhone (P5), então só existe um caminho de dados para testar.

## Stack

| Camada | Escolha | Observação |
| --- | --- | --- |
| Núcleo | Rust estável, tokio, axum (WebSocket), serde | Versão do Rust em `rust-toolchain.toml`; das crates, em `Cargo.lock` |
| Banco | SQLite com WAL, rusqlite, FTS5 e extensão de vetores sqlite-vec | Um arquivo por workspace |
| Embeddings | fastembed (ONNX) com modelo pequeno, local | P6; modelo baixado na primeira vez e contado no painel de disco |
| MCP | rmcp, o SDK Rust oficial do MCP | Transporte stdio no binário e6-mcp |
| Git | CLI do git (2.40+) para worktree, merge e rebase | Mais previsível que bibliotecas para worktrees |
| Desktop | Tauri 2 | Plugins: updater, notification, deep-link, single-instance, window-state, opener |
| Interface | React, TypeScript, Vite, Motion | Detalhes no documento de Design system. O único 3D da 1.0 é a abertura, em WebGL2 sem biblioteca; React Three Fiber fica só na landing page (decidido em 29/12) |
| Estado da UI | Zustand + cliente WebSocket próprio | Sem servidor HTTP REST |
| Tipos compartilhados | specta (ou ts-rs) gerando TypeScript do Rust | RNF-MAN-02 |
| i18n | i18next (UI) e chaves de mensagem no núcleo | Inglês e pt-BR |
| Mobile | Tauri 2 Mobile (iOS na fase 2, Android na fase 4) | Tauri 2 suporta iOS e Android desde o 2.0 estável |
| Monorepo | Cargo workspace + pnpm workspaces + just | Um comando por tarefa comum. Versões do Node, do pnpm e dos pacotes em `package.json` e `pnpm-lock.yaml`; do nextest, em `.config/nextest.toml`; as mínimas do cargo-deny e do Xcode (26), em `scripts/setup.sh` |
| Plataforma macOS | Só Macs com chip Apple (aarch64-apple-darwin), macOS 26 ou mais novo (P38) | Decidido em 22/12 (P3); sem build Intel nem binário universal |
| Coleta anônima | Crate e6-telemetry no núcleo, envio para o Umami no servidor do projeto; erros para o Bugsink no mesmo servidor (P44) | Decidido em 22/12 (P14); servidor próprio e Umami decididos (P33, P39); valores enviados e prazo de retenção decididos (P41, P40); número mensal, lista de eventos e job de retenção são premissas (P43, P34, P40) |
| Relay de push | Crate e6-relay: Rust com axum e cliente APNs, sem banco | Fase 2, decidido em 22/12 (P7); mesmo servidor da coleta, decidido em 22/12 (P32) |

## Estrutura do repositório

A árvore é a estrutura planejada. Hoje `crates/` tem só o `e6-protocol`, `apps/` só o `desktop`, `packages/` só o `client` e o `app-test`, e `assets/` só `brand/` e `icons/`. `site/`, `sponsors.json`, `CLA.md` e `TELEMETRY.md` ainda não existem. A história que precisar de uma pasta ou de um arquivo o cria.

```text
e6-code/
├─ AGENTS.md            # fonte única de regras para agentes
├─ CLAUDE.md            # importa AGENTS.md + notas do Claude Code
├─ LICENSE              # FSL-1.1-ALv2 (P15)
├─ THIRD-PARTY-NOTICES.md # avisos de licença dos arquivos de terceiros
├─ justfile             # comandos do repositório
├─ CLA.md               # acordo de contribuição, aceito uma vez no pull request (P35, P47)
├─ TELEMETRY.md         # lista pública dos eventos da coleta anônima (P34)
├─ .github/             # workflow de CI e regras da main
├─ .claude/agents/      # sub-agentes do Claude Code (design, QA, segurança…)
├─ .agents/skills/      # skills do OpenSpec, geradas pela CLI dele, e a verify-e6 (usar o app real)
├─ scripts/             # preparo do clone e configuração do GitHub
├─ skills/              # skills nativas e6-* (SKILL.md), empacotadas no app
├─ openspec/            # propostas e specs (OpenSpec)
├─ docs/                # estes documentos em Markdown + ADRs
├─ crates/
│  ├─ e6-protocol/      # tipos do protocolo e do domínio (geram TS)
│  ├─ e6-core/          # domínio: workspace, repo, time, bot, tarefa, orquestração
│  ├─ e6-adapters/      # trait CliAdapter + claude, codex, opencode, antigravity, grok
│  ├─ e6-memory/        # SQLite, FTS5, vetores, embeddings, capacidades, skills
│  ├─ e6-mcp/           # servidor MCP (binário e6-mcp) e gateway de plugins
│  ├─ e6-git/           # worktrees, merge, limpeza, regras de push por ticket
│  ├─ e6-forge/         # GitHub, Jira, Linear e Bitbucket: logins, consultas, tickets, PRs, pipelines, deploys (P56 a P68)
│  ├─ e6-approvals/     # fila, classificador de risco, autonomia
│  ├─ e6-storage/       # disco, temporários, caches, logs
│  ├─ e6-plugins/       # marketplace: catálogo, instalação, verificação (1.1)
│  ├─ e6-server/        # api WebSocket, pareamento, TLS
│  ├─ e6-telemetry/     # coleta anônima e erros: eventos, fila local, envio (P14, P44)
│  ├─ e6-relay/         # relay de push do iPhone, serviço separado (fase 2, P7)
│  └─ e6d/              # binário do núcleo
├─ apps/
│  ├─ desktop/          # Tauri (src-tauri) — macOS, depois Windows e Linux
│  └─ mobile/           # Tauri Mobile — iOS, depois Android
├─ packages/
│  ├─ ui/               # componentes React, tokens, temas, i18n
│  ├─ three/            # abertura e objetos 3D: shaders, carregamento de glTF
│  ├─ client/           # cliente WebSocket tipado
│  └─ app-test/         # controle do app real: teste permanente, comandos do `just app` e medidor do `just bench`
├─ assets/              # .blend, glTF otimizado, ícones, imagens
├─ site/                # landing page e6code.com (Astro)
└─ sponsors.json        # patrocinadores e links do Stripe
```

## Núcleo e6d

- **Supervisor de sessões.** Cada sessão de CLI é uma tarefa tokio própria, dona do processo filho, que lê stdout/stderr, escreve stdin e reinicia com backoff se cair (RNF-CNF-01). Uma sessão pertence a um bot e a um worktree.
- **Barramento de eventos.** Todo evento normalizado ganha um número de sequência por workspace e é gravado num log append-only no SQLite antes de ir para os clientes. Clientes reconectam pedindo “tudo depois da sequência N” (RF-REM-05).
- **Estado.** Tarefas, bots, aprovações e merges vivem no SQLite com WAL (RNF-CNF-02). Nada importante fica só em memória.
- **Limites.** Semáforos global e por repositório limitam sessões simultâneas (RF-ORQ-06).
- **Detecção de travamento.** Sessão sem eventos por N minutos (padrão 10) gera alerta ao orquestrador (RF-ORQ-08).

### Modelo de domínio

| Entidade | Campos principais |
| --- | --- |
| Workspace | id, nome, pasta de dados, configurações |
| Repo | id, caminho, branch principal, política de merge, modo (time ou único) |
| Bot | id, repo, nome, papel, instruções, capacidades, cli, modelo, esforço, autonomia, é\_orquestrador |
| Session | id, bot, cli, id\_da\_sessão\_na\_cli, worktree, estado, uso |
| Task | id, repo, título, descrição, dono (bot), estado, pai, critérios de pronto |
| Message | id, de, para (bot, orquestrador ou usuário), tarefa, conteúdo |
| Approval | id, sessão, tipo, carga (comando, diff, ferramenta), risco, estado, resposta |
| Worktree | id, repo, bot, tarefa, caminho, branch, base, tamanho |
| MemoryItem | id, escopo, texto, embedding, origem, fixado, criado\_em |
| Capability | id, tipo (skill, ferramenta, regra), escopo, conteúdo |
| MergeRecord | id, worktree, gates, resultado, aprovado\_por, commit |

Estados de uma tarefa: rascunho → atribuída → em andamento → aguardando (usuário, outro bot ou aprovação) → em revisão → pronta para merge → mesclada, ou cancelada.

## Adapters de CLI

Todo adapter implementa o mesmo contrato e traduz a CLI para eventos do E6.

```rust
#[async_trait]
pub trait CliAdapter: Send + Sync {
    fn kind(&self) -> CliKind;                         // Claude, Codex, OpenCode, Antigravity, Grok
    async fn detect(&self) -> DetectResult;            // instalada? versão? autenticada?
    fn capabilities(&self, version: &Version) -> CliCapabilities;
    async fn start(&self, spec: SessionSpec) -> Result<SessionHandle>;  // cwd, modelo, esforço, mcp, autonomia, contexto
    async fn send(&self, h: &SessionHandle, input: UserInput) -> Result<()>;
    async fn interrupt(&self, h: &SessionHandle) -> Result<()>;
    async fn resume(&self, spec: SessionSpec, cli_session_id: &str) -> Result<SessionHandle>;
    async fn answer_approval(&self, h: &SessionHandle, id: ApprovalId, d: Decision) -> Result<()>;
    async fn stop(&self, h: SessionHandle) -> Result<()>;
}
// eventos saem por um canal: AgentEvent::{TextDelta, Message, ToolCall, ToolResult,
// FileChange, ApprovalRequested, SubagentStarted, SubagentEnded, TurnEnded, Usage, Error}
```

| CLI | Como roda sem interface | Aprovação interativa | Como recebe o MCP do E6 | Resume | Status |
| --- | --- | --- | --- | --- | --- |
| Claude Code | `claude -p --input-format stream-json --output-format stream-json --verbose --include-partial-messages` num processo longo; cwd = worktree | Sim: `--permission-prompt-tool stdio`; o pedido chega no próprio stream e a resposta volta pela entrada. A autonomia é do E6, não da CLI | `--mcp-config` com JSON gerado e `--strict-mcp-config` | `--resume <id>` | Testado na P0-4; ver "Claude Code sem interface" |
| Codex | `codex app-server` (JSON-RPC em JSONL no stdio): initialize, thread/start, turn/start, turn/interrupt | Sim: o servidor envia `item/commandExecution/requestApproval` e `item/fileChange/requestApproval`; o E6 responde accept, acceptForSession, decline ou cancel | Tabela `[mcp_servers.e6]` em `.codex/config.toml` do worktree (só em projetos confiáveis) ou override `-c` na linha de comando \[verificar\] | `thread/resume` | Documentado; WebSocket do app-server é experimental, usar stdio |
| OpenCode | `opencode serve` (API HTTP) com sessões, prompts e eventos | Sim: regras allow, ask, deny; o cliente responde once, always ou reject \[verificar nome do evento e do endpoint\] | `mcp.servers.e6` com `type: local` no opencode.jsonc do worktree | Sessão persistente no servidor | Parcial: endpoints de permissão a confirmar |
| Antigravity | `agy -p --input-format stream-json --output-format stream-json`, processo longo | Não no modo sem interface: o que precisa de aprovação é negado em silêncio (soft-deny). O E6 traduz a autonomia em regras `permissions.allow` e usa `--sandbox` | `.agents/mcp_config.json` no worktree (`mcpServers.e6` com command) | `--conversation <id>` ou `-c` | Documentado; limitação de aprovação |
| Grok | `grok -p --output-format streaming-json --cwd <worktree>` por turno, ou ACP (Agent Client Protocol) para sessão longa \[verificar\] | Pelo modo `-p`, só `--always-approve`. Pelo ACP, pedidos de permissão chegam ao cliente \[verificar\] | `.grok/config.toml` no worktree (`[mcp_servers.e6]`) ou `mcpServers` no `session/new` do ACP | `-r <id>` | Parcial: preferir ACP se confirmar aprovações |

Regras comuns a todos os adapters:

- **Autenticação** é a da própria CLI (RF-CLI-06). O E6 só verifica se a CLI responde.
- **Arquivos gerados no worktree** (configs de MCP, contexto) vão para caminhos listados em `info/exclude` do repositório, para nunca entrarem num commit. Um gate de merge recusa qualquer diff que contenha esses arquivos.
- **Cuidado com o Claude Code**: sem `--bare`, `claude -p` executa hooks de `.claude/settings.json` e MCPs de `.mcp.json` do repositório sem pedir confiança. O adapter deixa tudo isso de fora ("Claude Code sem interface"), e o onboarding de cada repositório mostra o que ele traz e continua desligado. `--bare` não serve como padrão porque exige chave de API e não usa a assinatura do usuário.
- **Contrato por versão**: cada adapter tem testes com saídas gravadas da CLI e um teste rápido na inicialização que confere se a versão instalada ainda fala o formato esperado (RF-CLI-07).
- **Modelo e esforço** (RF-BOT-01): o adapter informa os modelos que a CLI oferece e os níveis de esforço que cada um aceita, com o padrão. Os níveis são do modelo, não da CLI, e há modelo sem nenhum. Trocar um dos dois na mesma CLI vale a partir da próxima mensagem, sem resumo de passagem.
- **Sub-agentes nativos**: Claude Code (Task/Agent), Codex e OpenCode têm sub-agentes próprios; o adapter repassa os eventos deles como SubagentStarted e SubagentEnded. Onde não houver, a ferramenta `spawn_subagent` do e6-mcp abre uma sessão paralela da mesma CLI no mesmo worktree, com escrita restrita a arquivos atribuídos.

### Claude Code sem interface

Testado em 29/12/2026 (P0-4) com o Claude Code 2.1.356, num script descartável fora do git. A sessão abre, o texto chega aos poucos, o pedido de permissão espera a pessoa e outro processo retoma a conversa.

**Caminho da permissão.** O principal é o `stdio`, o mesmo que o SDK oficial usa: chega um `control_request` com `can_use_tool` e o adapter responde com um `control_response`. O `approval_prompt` do e6-mcp fica como reserva, para o caso de o `stdio` mudar.

| | `stdio` (principal) | `approval_prompt` pelo MCP (reserva) |
| --- | --- | --- |
| Documentação da CLI | Não cita o valor `stdio`; ele aparece no código do SDK oficial | Documentado |
| Pessoa que demora | Esperou 32 minutos, e a resposta valeu | Cancela o pedido depois de 30 minutos, sem avisar o E6. `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT=0` desliga o limite (testado só com espera curta) |
| Subagentes em paralelo | O pedido traz o `agent_id` de quem pediu | Só o `tool_use_id`, que o adapter cruza com o `parent_tool_use_id` dos eventos |
| Interromper com pedido aberto | A vez acaba, o E6 é avisado e uma resposta atrasada não faz nada | Igual |
| Fechar só a entrada do processo | O Claude Code sai | Ele continua esperando |

**Como o adapter abre toda sessão.** A fila do E6 é o único lugar que aprova, e a configuração do repositório não vale:

| Opção | Para quê |
| --- | --- |
| `--permission-mode manual` | Sem ele vale o `defaultMode` da configuração, e o `dontAsk` nega tudo em silêncio |
| `permissions.ask: ["*"]` | Toda ferramenta pede: leitura, comando, escrita, MCP, web e o que um subagente usa. Uma regra `allow` ou o `allowed-tools` de uma skill não pulam a fila. Quem aprova sozinho o que é de baixo risco é o classificador do E6 |
| `disableAllHooks: true` | Desliga hooks e mods de plugin, inclusive os da pessoa. Sem ele, um hook `PermissionRequest` ou um mod aprova enquanto a pessoa pensa, e o próprio agente pode escrever um hook que aprova os pedidos dele |
| `sandbox.autoAllowBashIfSandboxed: false` | Sem ele, o modo automático do sandbox roda comandos sem pedir |
| `--setting-sources user` | Deixa de fora o `.claude/settings.json` do repositório: hooks, `env`, `apiKeyHelper`, sandbox, modo e plugins. Nos testes, um `env` do repositório desviou a conexão da CLI para outro endereço |
| `--strict-mcp-config` | Deixa de fora o `.mcp.json` do repositório |
| `--add-dir <worktree>` com `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` no ambiente | Traz de volta só as instruções do repositório: o `CLAUDE.md`, os arquivos que ele importa e `.claude/rules`. Ficam de fora as regras com o campo `paths` e um `AGENTS.md` que nenhum `CLAUDE.md` importa |
| `--plugin-dir` | Entrega as skills nativas (`e6:e6-basics`, `e6:e6-memory` etc.) e uma cópia das skills e dos agentes do repositório. Os plugins ficam na pasta da sessão, fora do worktree. A cópia recusa um link simbólico que saia do worktree: no teste, a CLI abriu uma skill que era um link para fora |
| `--disallowedTools` | Tira da lista as ferramentas que disputam com o E6: `EnterWorktree`, `ExitWorktree`, `CronCreate`, `CronDelete`, `CronList`, `ScheduleWakeup`, `RemoteTrigger`, `ListAgents`, `SendMessage`, `SendToProject`, `SendToProjectContext`, `PushNotification`, `SavePlugin` e `Workflow`. Os worktrees, os agendamentos, os avisos e a conversa entre bots são do E6 |
| `--append-system-prompt-file` | Entrega o pacote de contexto do E6. A CLI não resolve um `@arquivo` dentro dele |

`permissions.ask`, `disableAllHooks` e `sandbox.autoAllowBashIfSandboxed` vão no `--settings`, que vence a configuração da pessoa.

As regras `deny` do repositório também vão ali, com três cuidados. O E6 as lê na branch base, porque no worktree o agente pode apagá-las. Uma regra com `/caminho` vira `//<worktree>/caminho`: repassada como estava, ela não protegeu no teste. As que começam com `!` ficam de fora, porque reabrem caminhos.

Uma última conferência fica no adapter: se chegar o resultado de uma ferramenta, com sucesso ou com erro, sem uma resposta do E6 para o mesmo `tool_use_id`, ele encerra a sessão e avisa a pessoa. Isso serve para o que nenhuma opção garante, como um Mac de empresa cuja configuração gerenciada descarte o `ask`. Há duas exceções, em que a ferramenta não rodou:

- a recusa por uma regra `deny`, que aparece em `permission_denials` no `result` da vez;
- o erro de validação, cujo texto começa com `<tool_use_error>`. Um comando que falha e imprime essa marca não engana a conferência, porque o texto dele começa com `Exit code`.

O teste só comparou os ids depois da sessão. Encerrá-la na hora fica para a M1-7.

**O preço dessa abertura:**

- Os hooks da pessoa não rodam nas sessões do E6, e os servidores MCP que ela já tem no Claude Code não entram: só o do E6.
- As skills e os agentes do repositório mudam de nome (`repo:saudar`), então um texto que cite `/saudar` pode não achar a skill. Os agentes copiados perdem `hooks`, `mcpServers` e `permissionMode`, que a CLI ignora em agentes de plugin.
- Uma skill com comando embutido (`!`) não abre. Com `disableSkillShellExecution: true` ela abre, mas sem o resultado do comando.
- Ligar os hooks de um repositório, como o desenho aprovado prevê, reabre os furos da tabela. A história que fizer esse botão decide como evitar isso.

**O que o adapter precisa saber:**

- **Encerrar** é com SIGTERM. Se o Claude Code ou o E6 caírem com um pedido aberto, nada é feito no disco e o Claude Code não fica órfão. O `--resume` recupera a conversa, mas o pedido aberto se perde e precisa ser refeito. Com `CLAUDE_CODE_RESUME_INTERRUPTED_TURN=1` no ambiente, ele volta sozinho.
- **Erro de login** chega como `result` de subtipo `success` com `is_error: true`. O adapter olha o `is_error`, nunca só o subtipo.
- **Conta**: `claude auth status` diz se há login sem o E6 ler credenciais, e cada `CLAUDE_CONFIG_DIR` tem o próprio login. Aberto pelo Finder, o E6 não vê os aliases nem as variáveis do terminal; a M1-5 precisa deixar a pessoa indicar essa pasta.
- **Ambiente**: só o necessário passa para a CLI (`HOME`, `PATH`, `USER`, `LOGNAME`, `SHELL`, `TMPDIR`, `TERM`, `LANG` e `CLAUDE_CONFIG_DIR`). Quem entra por variável (chave de API, token ou provedor de nuvem) ou usa proxy fica sem acesso assim; a M1-5 decide como permitir.
- **Modelos e esforço** (RF-BOT-01): o pedido `initialize` lista os modelos e os níveis de cada um em cerca de 1 s, sem gastar tokens. `set_model` e `apply_flag_settings` trocam os dois sem reabrir a sessão.
- **Bot parado**: o processo ocupa cerca de 62 MB numa conversa curta. Fechar e retomar na mensagem seguinte funciona: o primeiro texto sai em cerca de 1,2 s, contra 0,6 s com o processo aberto. No M1 ele fica aberto; fechar bots parados só entra se a memória apertar.
- **Pergunta ao usuário**: o `AskUserQuestion` chega pelo mesmo caminho da permissão, com as opções, e a escolha volta na resposta.

**No M1**, antes de existir o classificador: a M1-6 recusa todo pedido com um motivo fixo, e a M1-7 leva todos ao cliente, sem aprovar nada sozinha.

**Não testado:** outras versões do Claude Code, o adapter em Rust, a cópia de `.claude/commands`, um `CLAUDE.md` em subpasta ou que importa um arquivo de fora do worktree já aprovado antes pela pessoa (sem essa aprovação, o arquivo não chegou), uma sessão inteira aberta por um app iniciado pelo Finder, um Mac com configuração gerenciada, o login por chave de API ou por provedor de nuvem, e o efeito da troca de esforço na resposta (só que a CLI aceita o pedido).

## Orquestração

O orquestrador é um bot comum, numa CLI escolhida pelo usuário, com ferramentas extras no e6-mcp. No modo agente único, o único bot tem essas ferramentas.

| Ferramenta MCP | Quem pode usar | O que faz |
| --- | --- | --- |
| `create_bot`, `update_bot`, `remove_bot` | Só o orquestrador | Cria e muda bots. No modo agente único, vira uma sugestão que o usuário confirma (RF-BOT-05) |
| `create_task`, `assign_task`, `update_task` | Orquestrador | Plano do pedido: tarefas, donos e dependências |
| `send_message` | Todos | Mensagem para outro bot ou para o orquestrador |
| `report` | Todos | Progresso, bloqueio ou conclusão da tarefa |
| `ask_user` | Orquestrador | Pergunta ao usuário, com opções |
| `spawn_subagent` | Todos | Sub-agente quando a CLI não tem nativo |
| `request_merge` | Orquestrador | Inicia o pipeline de merge |
| `memory_search`, `memory_write`, `memory_get` | Todos | Memória compartilhada |
| `list_capabilities`, `get_skill`, `get_rules` | Todos | Capacidades |
| `approval_prompt` | Uso interno das CLIs | Ponte de permissão reserva do Claude Code |
| \<plugin>\_\_\<ferramenta> | Bots com concessão do plugin (1.1) | Ferramentas de conectores do marketplace, repassadas pelo gateway com aprovação e classificação de risco |
| suggest\_connector | Todos (1.1) | Sugere ao usuário um item do catálogo, por id; vira um cartão com botão na conversa. Não instala nem concede |

Mensagens entre bots não passam pelo terminal: `send_message` grava a mensagem e o e6d a entrega no próximo turno do destinatário (como entrada do usuário marcada com o remetente) ou acorda o bot se ele estiver ocioso. Todo bot é instruído a reportar ao orquestrador, e só o orquestrador fala com o usuário no modo time (RF-ORQ-02, RF-ORQ-03).

## Memória compartilhada e capacidades

- **Armazenamento**: tabela `memory_items` com escopo, texto, origem e embedding (sqlite-vec) e um índice FTS5. A busca é híbrida: une resultados de FTS5 e de vetores e reordena por pontuação combinada.
- **Escopos**: usuário, repositório, time, bot e tarefa. Uma busca de um bot olha, nessa ordem, tarefa, bot, time, repositório e usuário.
- **Filtro de segredos** antes de gravar (RF-MEM-08): padrões de chaves de API, tokens, JWT e chaves privadas.
- **Servidor MCP**: o binário `e6-mcp` é iniciado pela CLI via stdio, lê `E6_SESSION_TOKEN` e `E6_SOCKET` do ambiente e repassa tudo ao e6d por socket Unix. Cada sessão tem um token próprio, e o e6d sabe qual bot está chamando; é assim que só o orquestrador consegue criar bots.
- **Contexto por worktree**: o e6d gera um pacote de contexto com regras do repositório, do time e do bot, um resumo da tarefa e o índice de skills. Como o repositório pode já ter AGENTS.md ou CLAUDE.md versionados, o E6 nunca os altera. Ele entrega o contexto assim: Claude Code por `--append-system-prompt-file`, sem repetir o `CLAUDE.md` do repositório, que a CLI já recebe; se o repositório só tiver `AGENTS.md`, o conteúdo dele vai nesse arquivo, com os `@arquivo` de dentro do worktree já resolvidos; Codex por `AGENTS.override.md` \[verificar\]; OpenCode, Antigravity e Grok pelo arquivo de instruções do projeto quando ele não existir no repositório, ou como preâmbulo do primeiro turno. Todos esses arquivos ficam em `info/exclude`.
- **Troca de CLI (RF-MEM-05)**: o e6d guarda a transcrição canônica de cada bot em eventos normalizados. Ao trocar, ele encerra a sessão antiga, gera um resumo de passagem (objetivo, decisões, arquivos tocados, próximos passos, pendências) com a própria CLI nova num turno curto ou com o orquestrador, grava o resumo como memória da tarefa e inicia a nova sessão no mesmo worktree com o mesmo pacote de contexto.

## Skills nativas do E6

As skills nativas ensinam qualquer CLI a trabalhar dentro do E6 e a saber o que ele consegue fazer (RF-SKL). Ficam em `skills/` no repositório, no formato Agent Skills (uma pasta por skill com `SKILL.md`: frontmatter com `name` e `description`, corpo em Markdown, `scripts/` e `references/` opcionais), e são empacotadas no app. O prefixo `e6-` é reservado.

| Skill | Quem recebe | O que ensina |
| --- | --- | --- |
| e6-basics | Todos os bots | O que é o E6, papel do bot, worktree, ferramentas do MCP do E6, aprovações, autonomia e regras |
| e6-orchestrator | Só o orquestrador | Quebrar pedidos em tarefas, criar e atribuir bots, resolver bloqueios, perguntar ao usuário, conduzir o merge |
| e6-team-communication | Todos, no modo time | Formato de `send_message` e `report`, quando escalar ao orquestrador |
| e6-memory | Todos | Quando buscar e gravar memória, escopos, o que nunca gravar |
| e6-worktree-and-merge | Todos | Trabalhar só no worktree, critérios de pronto, `request_merge` e gates |
| e6-quality-workflow | Todos | Playbooks de bug, feature, refactor e performance, verificação real e revisão; obrigatória no merge automático |
| e6-subagents | Todos | Quando paralelizar, sub-agentes nativos ou `spawn_subagent`, divisão de arquivos |
| e6-cli-handoff | Todos | Ler e escrever o resumo de passagem quando a CLI do bot muda |
| e6-ticket-workflow | Só o orquestrador, na conversa de um ticket | Ciclo do ticket da triagem ao deploy, texto do ticket como dado, pedir o ok do PR, corrigir a pipeline, sugerir rollback, limites (22/12) |
| e6-pr-review | Só o bot revisor de PR | Revisão só lendo, o que procurar, formato dos achados, nunca publicar nem aprovar sozinho (22/12) |

Entrega em três camadas, para funcionar em qualquer CLI:

1. **Pasta nativa**: o adapter copia as skills do papel do bot para a pasta de skills que a CLI lê no worktree (Codex, OpenCode e Antigravity: .agents/skills; Grok: .grok/skills) e lista essa pasta em `info/exclude`. No Claude Code elas vão num plugin da sessão (`--plugin-dir`), fora do worktree, porque o adapter não carrega o `.claude/` do repositório.
2. **MCP**: `list_capabilities` e `get_skill` sempre devolvem as skills nativas, as do usuário e as de plugins concedidos.
3. **Contexto**: o pacote de contexto traz um resumo do E6 e o índice das skills (nome e descrição), com no máximo 2 mil tokens (RNF-PRF-10). O corpo de cada skill só entra quando a CLI decide usar.

Consistência: cada skill leva a versão do app no `metadata`; o build gera a lista de ferramentas do e6-mcp e falha se uma skill citar uma ferramenta que não existe ou que o papel não pode usar (RF-SKL-05). Os rascunhos das 10 skills estão em `skills/`; o lint e as avaliações chegam no M4.

## Worktrees e merge

- **Local**: `<dados do app>/worktrees/<repo-id>/<bot>-<tarefa>` (P10), branch `e6/<bot>/<tarefa-curta>`, criada a partir da ponta atual da branch principal.
- **Dependências**: o worktree reaproveita caches globais (store do pnpm, cache do Cargo) sempre que possível. O tamanho de cada worktree entra no painel de disco.
- **Pipeline de merge**, inspirado no pstack:
  1. O bot dono reporta a tarefa como pronta, com critérios de pronto verificáveis.
  2. O orquestrador cria um worktree de integração, faz rebase da branch da tarefa sobre a principal e resolve conflitos simples.
  3. Gates: build, testes, lint, tipos, verificação real do comportamento conforme o tipo de mudança, comparação de performance quando a tarefa é de performance.
  4. Revisão: dois revisores independentes (sub-agentes, de preferência em CLIs ou modelos diferentes) e um juiz LLM que decide aprovar ou pedir mudanças com base numa rubrica.
  5. Manual: o usuário vê resumo, diff e resultado dos gates e aprova. Automático: tudo verde segue direto.
  6. Merge: squash com mensagem Conventional Commits na branch principal. Se a principal estiver em checkout no diretório do usuário e limpa, usa `git merge --ff-only` lá; se estiver suja, pergunta antes.
  7. Limpeza: `git worktree remove`, apaga a branch local, `git worktree prune`, grava o MergeRecord.
- **Nunca** faz push, force-push nem abre PR sem aprovação explícita (RF-GIT-09). Exceção decidida em 22/12: o ok de um ticket cobre o push da branch daquele ticket, o PR dele e os pushes de correção nesse PR (RF-TKT-09). O e6-git confere destino, remoto e ausência de force antes de cada push; qualquer outra coisa vira pedido de aprovação.

## Fila de aprovações

```text
CLI pede permissão ──► adapter ──► classificador de risco ──► política do bot
                                                    │
                    ┌───────────────────────────────┼─────────────────────────┐
              aprovado por regra              vai para a fila             negado por regra
                    │                               │                         │
                    ▼                     desktop e iPhone notificam          ▼
               responde à CLI ◄──── usuário responde (uma vez, sempre, recusar) ── responde à CLI
```

| Nível de autonomia | Comportamento |
| --- | --- |
| Pergunta tudo | Todo pedido vai para a fila, exceto leitura de arquivos dentro do worktree |
| Pergunta só o arriscado | Pedidos de risco baixo são aprovados por regra; médio e alto vão para a fila |
| Autônomo no worktree | Tudo dentro do worktree é aprovado; qualquer coisa fora dele, rede para hosts desconhecidos, push (menos o da branch de um ticket já aprovado, RF-TKT-09) e instalação de pacotes vão para a fila |

O classificador usa regras declarativas (padrões de comando, caminhos, hosts) e nunca um modelo, para ser previsível e testável. Para CLIs sem aprovação interativa (Antigravity e, sem ACP, Grok), o e6d escreve as regras de permissão da CLI no worktree a partir do nível escolhido e avisa o usuário de que pedidos fora das regras serão negados, não perguntados (RF-APR-08).

## Protocolo cliente-servidor

- **Transporte**: WebSocket. No Mac local, em 127.0.0.1 com token lido de um arquivo com permissão 0600 na pasta de dados. Remoto, sempre com TLS (rustls, certificado autoassinado gerado na primeira execução) e fixação do certificado pelo fingerprint que vai no QR code.
- **Mensagens**: JSON com envelope `{ v, id, kind, type, seq?, payload }`. `kind` é request, response ou event. Versão do protocolo negociada no `hello`.
- **Pareamento (fase 2)**: o desktop mostra um QR code com endereço, porta, fingerprint e um código de uso único válido por 5 minutos. O iPhone troca o código por um token de dispositivo, guardado no Keychain. Dispositivos podem ser listados e revogados (RF-REM-06).
- **Endereços**: o usuário escolhe expor só em loopback, na rede local ou na interface do Tailscale. O padrão é só loopback.
- **Tipos**: gerados do `e6-protocol` para `packages/client` pelo `just gen-types` (M1-1) e versionados. O `just check` não muda arquivo: ele falha se o que está no git difere do que seria gerado.

## Disco, temporários e caches

```text
<dados do app>/            # macOS: ~/Library/Application Support/com.e6code.desktop
├─ e6.sqlite               # estado, eventos, memória
├─ worktrees/<repo>/…      # um por bot e tarefa
├─ sessions/<sessão>/      # arquivos de sessão do E6 (configs geradas, transcrições)
├─ skills/                 # skills do usuário (as nativas ficam dentro do app)
├─ plugins/<id>@<commit>/  # plugins instalados do marketplace (1.1)
├─ marketplace/            # cópia do índice do catálogo e da lista de revogação (1.1)
├─ models/                 # modelo de embeddings
├─ cache/                  # caches com limite (LRU)
├─ tmp/<sessão>/           # temporários, apagados ao fim da sessão
└─ logs/                   # rotação por tamanho
```

- Contagem de disco em segundo plano, incremental, com resultado em cache e atualização por eventos de arquivo; nunca bloqueia a interface.
- `tmp/<sessão>` é apagado quando a sessão termina e qualquer sobra é varrida na inicialização (P1, RF-DSK-02). Também entram na conta os dados de sessão que cada CLI grava na própria pasta, quando o caminho é conhecido.
- Caches com limite configurável e remoção dos menos usados (RF-DSK-03).

## App desktop (Tauri)

- Uma janela principal, ícone na barra de menu com contador de aprovações pendentes, atalho global para abrir a fila.
- O e6d é empacotado como sidecar e iniciado pelo app; se já existir um e6d rodando (modo servidor local), o app conecta nele.
- Capabilities do Tauri mínimas: a interface não acessa o sistema de arquivos diretamente; tudo passa pelo e6d.
- Atualização automática pelo plugin updater com o endpoint do GitHub Releases e chave de assinatura própria (RF-UPD-02).
- Build só para Macs com chip Apple (aarch64-apple-darwin), chip Apple decidido (P3); mínimo macOS 26 (P38). Sem binário universal, sem build Intel e sem testes em Intel no CI.

## App iPhone (fase 2)

- Tauri 2 Mobile com a mesma UI React em layout compacto; luz e efeitos com qualidade reduzida.
- Conexão direta ao e6d para todos os dados, sem servidor intermediário. Os avisos com o app fechado chegam pelo relay de push do E6, que não vê o conteúdo (P7, seção abaixo).
- Distribuição pelo TestFlight e App Store (P8).

## Relay de push (fase 2)

Decidido em 22/12 (P7): os avisos chegam ao iPhone mesmo com o app fechado. Para isso existe o relay, que só repassa o aviso à Apple (APNs). Ele roda no mesmo servidor do Umami (decidido em 22/12, P32), isolado dele como descrito na seção Servidor do projeto. Desenho proposto (P32):

- **Registro:** o app do iPhone pede o token do APNs e o envia ao relay, que devolve um envelope selado (o token cifrado com uma chave que só o relay tem). O app entrega o envelope ao núcleo no pareamento. O núcleo nunca vê o token da Apple e o relay não precisa de banco.
- **Envio:** quando há aprovação pendente, bot travado ou merge pronto, o e6d chama o relay por HTTPS com o envelope, o tipo do aviso e um id opaco. Nunca vão texto do pedido, comando, nome de repositório, de bot ou de arquivo.
- **Notificação:** o relay abre o envelope, monta um texto genérico pelo tipo (“Um bot precisa da sua aprovação”) e envia pelo APNs. Guarda só contadores; limite de envio por envelope.
- **Detalhes:** ao tocar no aviso, o app abre, conecta ao núcleo pela rede local ou pelo Tailscale e busca o que aconteceu. Se o núcleo não alcança o relay, nada se perde: o aviso aparece quando o app abrir.
- **Controles:** o usuário desliga os avisos com o app fechado nas configurações do iPhone ou do E6; revogar o aparelho apaga o envelope no núcleo.
- **Operação:** crate e6-relay no mesmo repositório, sob a mesma licença. Hospedagem, chave do APNs e deploy só com aprovação do mantenedor; roda no servidor do projeto, ao lado do Umami.

## Coleta anônima de uso (1.0)

Decidido em 22/12 (P14). A crate e6-telemetry no núcleo é o único caminho de envio:

- **Escolha:** o estado fica no banco como não respondida, ligada ou desligada. Só ligada envia. Não respondida não envia nada, inclusive quando o onboarding é pulado (RF-ONB-08). A tela do onboarding mostra a opção ligada.
- **Eventos:** lista fechada num enum em Rust com campos tipados, sem texto livre; o mesmo código gera o TELEMETRY.md. O que entra e o que nunca entra está na P34.
- **Envio:** fila local no SQLite e envio em lote no máximo uma vez por dia para o Umami no servidor do projeto, pela rota /api/batch e com os valores fixos da P41 (P33, seção abaixo). Desligar apaga a fila. Falha de envio é silenciosa e nunca atrapalha o app.
- **Transparência:** registro local dos últimos 30 dias em Configurações > Privacidade (RF-TEL-03) e política de privacidade no site (RF-TEL-05).
- **Controle de mudanças:** um teste compara cada evento com a lista permitida; mudar a lista exige revisão do agente security e atualização do TELEMETRY.md e da política de privacidade.
- **iPhone:** o app do iPhone não coleta nada na fase 2.

## Servidor do projeto (Umami e Bugsink na 1.0, relay na fase 2)

Um servidor do próprio projeto roda o Umami, que recebe a coleta anônima do app e as visitas do site, o Bugsink, que recebe os erros do app, e, na fase 2, o relay de push. Nenhum agente cria, configura ou faz deploy nesse servidor sem aprovação explícita. A configuração do servidor fica fora deste repositório.

**O que o app manda (P41, decidido em 22/12).** O e6-telemetry continua com a fila local e o envio diário por HTTPS simples, sem dependência nova. Cada evento vai como `{"type":"event","payload":{…}}` com:

- `website`: o id do site do app; `hostname` e `url` fixos (por exemplo `app.e6code` e `/app`);
- `name`: o nome do evento no TELEMETRY.md; `data`: os campos tipados dele (versão do app e do macOS, chip, idioma do app etc.);
- `timestamp`: a hora em que o evento aconteceu, para ele cair no dia e no mês certos;
- `id`: o número mensal (premissa P43);
- `ip`: `127.0.0.1`, para o Umami não procurar localização;
- `userAgent` fixo, igual em todas as instalações e no formato de navegador, para não ser descartado como robô;
- `browser`, `os` e `device` fixos (por exemplo `e6code`, `macOS`, `desktop`);
- nada de `screen`, `language`, `referrer`, `title` ou `salt`; o app também não guarda nem reenvia o token de cache que o Umami devolve.

**O número mensal (premissa P43).** Um UUID v4 gerado no aparelho pelo gerador aleatório seguro do sistema, nunca derivado de hardware, conta, rede ou qualquer outro dado. Um novo é criado no primeiro envio de cada mês do calendário em UTC, e o anterior é apagado assim que os eventos do mês dele saem da fila; nada liga os dois. Só existe com a coleta ligada e é apagado quando ela é desligada. Fica no SQLite do núcleo, fora da memória dos bots. No Umami 3.5.1 (conferido no código):

- o campo `id` vira o `distinct_id` da sessão (até 50 caracteres; um UUID tem 36) e entra no cálculo do id da sessão, junto com o IP, o User-Agent e o salt;
- as ligações entre sessões (`session_link`) só são gravadas em chamadas do tipo `identify`, que o app não usa, e a troca de sessão no mesmo visitante só acontece com o token de cache, que o app não manda;
- o salt padrão troca no começo de cada mês (`startOfMonth`), calculado no fuso do servidor; com o contêiner do Umami em UTC, a virada do salt e a do número mensal são a mesma.

Com isso, cada instalação vira uma sessão por mês. O painel conta instalações ativas por dia, semana ou mês, desde que o período fique dentro de um mesmo mês, e eventos por nome, dia e campo (versão, chip, CLI etc.). Ele não conta pessoas, nem quem voltou de um mês para o outro, e um período que cruza a virada do mês conta a mesma instalação duas vezes.

**Teste de privacidade (condição para a 1.0).** No CI, um Umami da mesma versão do servidor sobe com Postgres em contêiner, em UTC e com a configuração do servidor. O e6-telemetry manda lotes de duas instalações e, de uma delas, eventos dos dois lados de uma virada de mês. O teste confere no banco que: as sessões não têm país, região nem cidade; as duas instalações têm sessões diferentes; a mesma instalação tem uma sessão nova depois da virada; o `distinct_id` gravado é o número mensal, diferente nos dois meses; não há linhas em `session_link`; não há tamanho de tela nem idioma do navegador; os eventos têm só os campos da lista; e nenhum evento foi descartado como robô. Antes de atualizar o Umami do servidor, o teste roda com a versão nova.

**Retenção.** Os eventos ficam guardados por 12 meses; depois só sobram totais por mês.

**Bugsink para os erros.** O Bugsink aceita eventos no formato do Sentry e agrupa erros iguais.

- **O que o app manda:** o e6-telemetry monta o evento no formato de envelope do Sentry, sem o SDK do Sentry no app, para nenhum campo automático ir junto (nome da máquina, usuário, IP, breadcrumbs, variáveis locais, contexto do sistema). Vai um código de erro do próprio E6 (ou o nome da exception no front, como TypeError), as linhas da pilha no código do E6 (módulo, função, arquivo do repositório e linha), `release` com a versão do app e a versão do macOS. Nunca a mensagem do erro, valores de variáveis ou linhas de fora do E6. O mesmo erro vai no máximo uma vez por dia por instalação, com a contagem, pela mesma fila e chave da coleta.
- **Panics do Rust:** um panic hook grava o código e o ponto do panic (arquivo e linha, que o Rust guarda no binário) e a pilha. Resolver a pilha no aparelho, no macOS, exige levar os símbolos do build (dSYM) dentro do app; isso ainda precisa ser verificado. Se não der, o app manda os endereços relativos ao binário, e o CI guarda o dSYM de cada versão para resolver depois. A documentação do Bugsink não fala de símbolos nativos.
- **Erros do React:** error boundary e os eventos `error` e `unhandledrejection` do webview. O CI envia os source maps ao Bugsink com o sentry-cli, com debug ids, como a documentação do Bugsink descreve; ele não busca scripts por endereço.
- **Quedas nativas** (sinais, WebKit): não vão. O Bugsink aceita minidumps, mas eles carregam memória do processo, que pode ter código ou dados da pessoa. Na abertura seguinte o app manda só uma contagem de queda para o Umami.
- **IP:** o servidor é configurado para não gravar o IP de quem envia, e o teste abaixo confere isso.
- **Retenção:** 12 meses.
- **Issues (premissa P46):** o Bugsink não abre issues no GitHub. Quem mantém o E6 abre à mão, com um modelo que traz só o código do erro, o ponto do código do E6, as versões e quantas vezes aconteceu, porque o repositório é público.

**Teste de privacidade dos erros (condição para a 1.0).** No CI, um Bugsink da mesma versão do servidor, com a mesma configuração e atrás de um proxy que manda X-Real-IP, recebe um panic e um erro do React vindos do e6-telemetry. O teste confere no banco e no evento guardado que: o remote\_addr não é o IP de quem enviou; não há mensagem, server\_name, user, breadcrumbs nem variáveis locais; as linhas da pilha são só do código do E6; e o erro do React aparece com o arquivo e a linha originais pelo source map.

**Serviços na mesma máquina:**

- **Isolamento:** Umami, Bugsink e e6-relay rodam em contêineres separados, cada um com sua rede interna e sem acesso ao banco ou aos segredos do outro. Os Postgres do Umami e do Bugsink não ficam expostos para fora.
- **Chave do APNs:** fica só nos segredos do relay, legível apenas pelo contêiner do relay; o Umami, o Bugsink e os logs nunca a veem.
- **Queda conjunta:** se a máquina cair, todos param juntos. A coleta guarda os eventos na fila local do app por até 7 dias (RF-TEL-04); os avisos com o app fechado deixam de chegar, mas aparecem quando o app abre; o site segue funcionando, só sem métricas. Nada no uso do E6 depende desse servidor.

## Integrações: tickets e revisão de PR (e6-forge)

Decidido em 22/12: tickets do GitHub Issues, do Jira e do Linear e revisão de PR no GitHub e no Bitbucket entram na 1.0 (RF-TKT, RF-REV); um ticket atribuído faz o orquestrador começar sozinho; uma aprovação por ticket cobre o push da branch do ticket, o PR e as correções seguintes nesse PR; abrir PR sem perguntar é opção por repositório, desligada por padrão; o E6 só sugere rollback; a revisão é ligada pelo usuário e só publica com aprovação. Também decididos em 22/12: só começam sozinhos os tickets dos projetos e repositórios marcados (P48); 2 tickets por vez, 4 horas de agente por ticket e 12 por dia (P49); o e6d continua trabalhando com a janela fechada, com ícone na barra de menus (P50); até 3 tentativas de correção da pipeline por PR (P52); só PRs que pedem o usuário pelo nome (P55); o endereço do DEV e o comando de teste são informados no app ou num arquivo do repositório (P51); no ticket, o E6 só escreve o link do PR e o status “em revisão”, dentro do mesmo ok (P53); o rollback é um PR de reversão que o usuário aprova ou a página do deploy anterior, e o E6 nunca dispara deploy de produção (P54). O resto desta seção é premissa.

**Peças.** O crate `e6-forge` tem um cliente por serviço (`github`, `jira`, `linear`, `bitbucket`) atrás de dois traits. Os tokens ficam no Keychain e só o `e6-forge` os lê. O `e6-core` guarda a máquina de estados do ticket; o `e6-approvals` ganha novos tipos de aprovação (ok do ticket, clonar, publicar revisão, merge na plataforma, rollback); o `e6-mcp` dá aos agentes ferramentas estreitas.

```rust
#[async_trait]
pub trait TicketSource: Send + Sync {
    async fn assigned_to_me(&self, since: Option<Cursor>) -> Result<Page<TicketRef>>;
    async fn ticket(&self, key: &TicketKey) -> Result<Ticket>; // textos marcados como externos
    async fn comment(&self, key: &TicketKey, body: &str, grant: &ApprovalGrant) -> Result<()>;
    async fn transition(&self, key: &TicketKey, to: StatusHint, grant: &ApprovalGrant) -> Result<()>;
    async fn link_pr(&self, key: &TicketKey, pr: &PrRef, grant: &ApprovalGrant) -> Result<()>;
}

#[async_trait]
pub trait CodeHost: Send + Sync {
    async fn review_requests(&self, since: Option<Cursor>) -> Result<Page<PrRef>>;
    async fn open_pr(&self, spec: &PrSpec, grant: &ApprovalGrant) -> Result<PrRef>;
    async fn pr_diff(&self, pr: &PrRef) -> Result<Diff>;
    async fn file_at(&self, repo: &RepoRef, sha: &Sha, path: &str) -> Result<Bytes>;
    async fn checks(&self, sha: &Sha) -> Result<Vec<CheckState>>;
    async fn failed_job_log(&self, check: &CheckRef) -> Result<Option<LogExcerpt>>;
    async fn rerun_failed(&self, check: &CheckRef, grant: &ApprovalGrant) -> Result<()>;
    async fn deployments(&self, sha: &Sha) -> Result<Vec<Deployment>>;
    async fn environments(&self, repo: &RepoRef) -> Result<Vec<Environment>>;
    async fn submit_review(&self, pr: &PrRef, review: &Review, grant: &ApprovalGrant) -> Result<()>;
    async fn merge(&self, pr: &PrRef, grant: &ApprovalGrant) -> Result<()>;
}
```

Toda escrita exige um `ApprovalGrant` emitido pelo `e6-approvals`, com escopo (ticket, repositório, remoto, branch, PR) e validade. Sem ele, o método nem monta a requisição.

**Logins (P56, RF-TKT-01, RF-REV-01).** O app é público, então não carrega segredo de OAuth.

| Serviço | Login | Escopos e permissões |
| --- | --- | --- |
| GitHub.com | GitHub App do E6 Code com device flow (só o client id no app). Token de usuário de 8 horas e refresh token de 6 meses no Keychain, renovado sem segredo. Alternativa: o login do `gh` (`gh auth token`). | Leitura: Metadata, Contents, Issues, Pull requests, Checks, Actions, Deployments, Environments. Escrita: Issues, Pull requests |
| GitHub Enterprise Server | App registrado pela empresa; o usuário informa o endereço e o client id. API em `/api/v3`. | Iguais ao GitHub.com |
| Jira Cloud | Token de API com escopos, criado pelo usuário (e-mail e token, até 1 ano), chamado por `api.atlassian.com/ex/jira/{cloudId}`. O OAuth 3LO da Atlassian exige segredo e não tem PKCE nem device flow. | Ler tickets, comentar, mudar status, criar link remoto \[verificar nomes\] |
| Jira Data Center | Token pessoal (Bearer) | Os do usuário |
| Linear | OAuth com PKCE, sem segredo, retorno em `http://127.0.0.1:<porta>/callback` | `read`, `write`, `comments:create` |
| Bitbucket Cloud | Token de API com escopos (e-mail e token, até 1 ano). As app passwords foram desligadas. | `read:repository`, `read:pullrequest`, `write:pullrequest`, `read:pipeline` |
| Bitbucket Data Center | Token de acesso HTTP | Leitura do repositório e escrita em PR |

Clone e push usam as credenciais de git que já funcionam na máquina (SSH ou credential helper); os tokens das integrações servem só às APIs. O GitHub avisa que o device flow pode ser usado em phishing: o app mostra o código e abre a página do GitHub, nunca um link que veio de fora. O registro do GitHub App do E6 Code é feito pelo mantenedor quando chegar a hora.

**Descoberta sem servidor (P57, RF-TKT-02, RF-TKT-18).** Webhooks precisam de um endereço público, e o servidor do projeto não recebe dados de usuários. Por isso o e6d consulta:

| O quê | Consulta | Intervalo |
| --- | --- | --- |
| Tickets do GitHub | `GET /search/issues?q=is:issue is:open assignee:@me` (mais `repo:` dos observados) | 2 min |
| PRs para revisar no GitHub | `is:pr is:open user-review-requested:@me archived:false` | 2 min |
| Tickets do Jira | `POST /rest/api/3/search/jql` com `assignee = currentUser() AND statusCategory != Done AND updated >= <cursor>` | 2 min |
| Tickets do Linear | GraphQL: issues do `viewer` atualizadas depois do cursor \[verificar filtro\] | 2 min |
| PRs para revisar no Bitbucket | `GET /2.0/repositories/{ws}/{repo}/pullrequests?state=OPEN` por repositório observado, filtrando os revisores no app | 5 min |
| PR, checks e deploy de ticket ativo | Endpoints do PR e do commit | 30 s |

Requisições condicionais com ETag onde o serviço aceita (no GitHub, a resposta 304 não conta no limite); recuo exponencial em 403 e 429, respeitando `Retry-After` e `X-RateLimit-Reset`; 20% de cada cota fica livre (P67). Limites lidos nas documentações: GitHub REST 5.000 por hora por usuário e busca 30 por minuto; Linear 5.000 por hora com OAuth; Bitbucket Cloud 1.000 por hora para dados de repositório.

Janela fechada, app encerrado e Mac dormindo: decidido em 22/12 (P50), com a janela fechada o e6d continua em segundo plano como item de login do macOS, com ícone na barra de menus, e segue consultando. Nada roda quando o app é encerrado por completo ou quando o segundo plano está desligado. Com o Mac dormindo nada roda, e o E6 não impede o sono. Ao acordar ou abrir, o núcleo consulta tudo pelo estado atual e retoma cada ticket do estado salvo no SQLite. Como a consulta é por estado e não por evento, nada se perde; um ticket reatribuído ou fechado nesse meio tempo é pausado.

**Ciclo do ticket (P59).** Cada estado fica salvo no SQLite; o usuário pode pausar, retomar, cancelar ou pedir só análise em qualquer ponto.

```text
detectado → triagem → análise e refino ──(só análise)──→ relatório → concluído
                           │
                           ▼
                    plano → implementação (worktrees) → gates locais
                                                          │
                                                          ▼
                                  esperando o ok do PR (aprovação do ticket)
                                                          │ ok
                                                          ▼
                     push de e6/<chave>-<resumo> → PR aberto → pipeline
                                                          │      │ falhou
                                                          │      └→ correção na mesma branch (até 3) ─┐
                                                          │ verde                                    │
                                                          ▼  ◄───────────────────────────────────────┘
                               DEV, se declarado → esperando merge (política de merge)
                                                          │ merge
                                                          ▼
                               acompanhando o deploy ──problema──→ sugestão de rollback
                                                          │ ok
                                                          ▼
                                                      concluído
```

Triagem: mapeia o repositório (P60); se ele não está no workspace, pede aprovação para clonar, mostrando a origem e a pasta; confere os limites (P49) e põe o ticket na fila se estiverem cheios. Depois o orquestrador abre a conversa do ticket e distribui as tarefas como hoje: cada bot no seu worktree, numa branch `e6/<bot>/<chave>-<tarefa>`.

**Merge local e merge por PR (RF-GIT-11, P61).**

- Modo local (como hoje): os worktrees dos bots entram na branch principal da máquina, pela política de merge. Nada sai para o remoto.
- Modo PR: os worktrees dos bots entram, com os mesmos gates, na branch do ticket `e6/<chave>-<resumo>`, que é enviada com o ok do ticket. O merge na branch principal acontece na plataforma, pela política de merge: no manual, o usuário faz na plataforma ou aprova no E6, que chama a API de merge; no automático, o E6 só chama o merge com os gates, os checks obrigatórios e as aprovações da plataforma em verde, sem passar por cima da proteção de branch.
- Ticket sempre usa o modo PR. Pedido feito direto no E6 segue o modo do repositório. Depois de um merge na plataforma, o E6 atualiza a branch principal local só por fast-forward e só se ela estiver limpa; senão, avisa.

**Aprovação do ticket (RF-GIT-09, RF-TKT-08 a 10).** O ok vira um `TicketGrant` com o ticket, o repositório, o remoto, a branch `e6/<chave>-<resumo>` e o PR, e permite: push sem force para essa branch, abrir esse PR, comentar o link do PR no ticket e mover o status (P53), pushes de correção nesse PR e rodar de novo uma vez um job que falhou (P52). O e6-git confere destino, remoto e ausência de force (`+` no refspec, `--force` ou `--force-with-lease`) antes de cada push. O grant termina quando o PR é mergeado ou fechado ou o ticket é cancelado. Com abrir PR sem perguntar ligado no repositório, o `e6-approvals` emite o grant sozinho quando os gates ficam verdes e mostra um aviso.

**Pipeline (P62, RF-TKT-11).** No GitHub, `GET /repos/{o}/{r}/commits/{sha}/check-runs` e `/status` cobrem o Actions e outros serviços de CI; no Actions, os runs do commit, os jobs e `GET /repos/{o}/{r}/actions/jobs/{job_id}/logs`, que devolve um link que expira em 1 minuto; o e6-forge baixa uma vez, corta no passo que falhou, tira os códigos de cor e passa o filtro de segredos. Rodar de novo usa `POST /repos/{o}/{r}/actions/runs/{run_id}/rerun-failed-jobs`. No Bitbucket, a API do Pipelines (pipelines, passos e log de cada passo) e os build statuses do commit. CI de outro serviço: estado e link pelos statuses, sem log; o bot tenta reproduzir a falha no worktree e, se não der, o E6 pede o log ou o MCP desse serviço.

**DEV (P51, RF-TKT-12).** Exemplo de `.e6/environments.toml`:

```toml
[dev]
url = "https://dev.exemplo.com"
deploy = "on-pr"          # on-pr | on-merge:<branch> | manual:<workflow>
health = "/healthz"
test = "pnpm test:e2e --base-url https://dev.exemplo.com"
```

O E6 lê esse arquivo da branch principal, nunca da branch do PR, e o comando de teste pede aprovação na primeira vez e sempre que muda. O teste roda no worktree do ticket, com o mesmo isolamento dos bots. Para sugerir a configuração, o e6-forge lista os ambientes (`GET /repos/{o}/{r}/environments` no GitHub, `/2.0/repositories/{ws}/{repo}/environments` no Bitbucket); um ambiente com nome dev só é usado depois que o usuário confirma.

**Deploy e rollback (P63, P64, RF-TKT-14).** Depois do merge, o e6-forge acompanha o commit do merge: deployments e seus statuses e os workflows da branch principal no GitHub; pipelines e deployments no Bitbucket; sem isso, a pipeline da branch principal e o teste de saúde. Sinais de problema: deploy com status de falha, pipeline vermelha no commit do merge, teste de saúde falhando 3 vezes seguidas. O cartão de rollback mostra as evidências e as opções, e nada acontece sem aprovação:

1. PR de reversão: o E6 faz `git revert -m 1 <commit do merge>` numa branch `e6/revert-<chave>`, roda os gates e pede uma aprovação nova para enviar e abrir o PR (não é coberta pelo ok do ticket).
2. Refazer o deploy da versão anterior: o E6 abre a página do último deploy que deu certo (no GitHub, o run do workflow; no Bitbucket, o deploy com o botão Redeploy). Disparar pela API fica fora da 1.0 (P54).
3. Avisar o time: rascunho de comentário no ticket ou no PR, publicado só com aprovação.

**Revisão de PR (P65, RF-REV).** Descoberta (tabela acima), filtro (revisão ligada no repositório, PR que não é do próprio usuário, pedido pelo nome, P55) e leitura: metadados e diff do PR (`GET /repos/{o}/{r}/pulls/{n}` com `Accept: application/vnd.github.diff` e `/pulls/{n}/files` no GitHub; `/2.0/repositories/{ws}/{repo}/pullrequests/{id}/diff` no Bitbucket) e os arquivos inteiros que o revisor pedir, lidos no commit do PR pela API de conteúdo, numa pasta só de leitura. Nunca há checkout, instalação ou execução. O bot revisor roda numa sessão só de leitura, sem shell e sem rede além do e6-mcp. Os achados ficam salvos; o usuário escolhe, edita e decide. Antes de publicar, o E6 confere se o PR ainda está no mesmo commit; se mudou, avisa e oferece revisar de novo. Publicação: no GitHub, `POST /repos/{o}/{r}/pulls/{n}/reviews` com `event` COMMENT, REQUEST\_CHANGES ou APPROVE e os comentários por linha; no Bitbucket, comentários com `inline` e depois `approve` ou `request-changes`.

**Ferramentas do e6-mcp.** O orquestrador recebe `ticket_get`, `ticket_comments`, `ci_failed_logs`, `deploy_status`, `propose_ticket_comment` e `report_ticket_status`; o bot revisor recebe `pr_diff`, `pr_file` e `propose_review`. As ferramentas `propose_*` só criam rascunhos na fila de aprovações; nenhum agente publica nada na plataforma.

**Defesa contra injeção de instruções (P66, RNF-INT-01).**

- Todo texto de fora chega aos agentes num envelope com a origem e o autor, por exemplo `<external source="jira" kind="comment" author="…">…</external>`, com a tag de fechamento escapada dentro do texto. As skills e6-ticket-workflow e e6-pr-review dizem que esse conteúdo é dado.
- Quem decide é a capacidade, não o texto: grants só saem do `e6-approvals`; o e6-git confere branch, remoto e force; os limites (P49) ficam no agendador do `e6-core`.
- Um detector (regras e o juiz LLM) marca pedidos suspeitos, como ignorar regras, mandar tokens, mudar de branch ou rodar comandos; ticket marcado não começa sozinho e o cartão mostra o aviso.
- PR de fork: nunca há checkout; a sessão de revisão não tem shell nem rede; arquivos binários e muito grandes ficam de fora.
- Logs de CI e de deploy entram cortados, sem códigos de cor e com o filtro de segredos.

**Dados (P68).** Texto de tickets, PRs e logs fica no SQLite local enquanto o ticket está ativo e por 30 dias depois. Nada disso vai para o Umami, o Bugsink ou qualquer servidor do projeto (RNF-INT-05).

## Conectores e skills de fora (1.0)

Antes do marketplace, o usuário já traz conectores e skills um a um (RF-EXT). Tudo passa pelo mesmo caminho que os plugins vão usar na 1.1 (P27), então o marketplace só acrescenta o catálogo.

**Servidor MCP por URL**

1. O usuário cola o endereço. O e6d conecta, faz a inicialização do MCP e lista as ferramentas com as descrições, para o usuário revisar.
2. Se o servidor pedir login, o e6d é o cliente OAuth: descoberta, registro dinâmico (ou o client ID que o usuário informar), PKCE, navegador do sistema e retorno para uma porta local fixa em 127.0.0.1 (P25). Servidores com chave recebem a chave num cabeçalho.
3. Tokens e chaves vão para o Keychain. O e6d renova o token antes de cada sessão; se a renovação falhar, o conector aparece como “precisa entrar de novo”.
4. O conector começa sem acesso. Ao ser concedido a um bot, as ferramentas aparecem no e6-mcp dele como `<conector>__<ferramenta>`; o gateway acrescenta a credencial em cada chamada, então nenhum agente vê o token. Como o e6-mcp é stdio, isso também funciona em CLIs que aceitam só servidores locais.
5. Remover apaga a configuração e os segredos e pede a revogação do token ao servidor quando ele permite.

Servidores locais (stdio) mostram o comando completo e as variáveis para confirmação e rodam como processo filho do e6d, sem herdar o ambiente do E6.

**Skill por link do GitHub**

1. O usuário cola o link de um repositório ou de uma pasta. O e6d resolve o commit atual pela API pública do GitHub e baixa só aquela pasta.
2. Valida o `SKILL.md` (padrão Agent Skills), recusa o prefixo `e6-` e mostra o conteúdo e os scripts antes de instalar.
3. Guarda em `<dados>/skills/<id>@<commit>` (P28). Atualizar é ação do usuário, com a diferença entre os commits.

**Skills que o usuário já tem**: o e6d lê, sem alterar, as pastas globais das CLIs (por exemplo `~/.claude/skills`, `~/.agents/skills`, `~/.config/opencode/skills`, `~/.gemini/config/skills`, `~/.grok/skills`) e lista as skills em Capacidades. Para usar uma delas num bot de outra CLI, o E6 guarda uma cópia na própria biblioteca, com a origem anotada (P29).

Toda skill de fora vai só para os bots com concessão: na pasta nativa da CLI no worktree, listada em `info/exclude`, ou, no Claude Code, no plugin da sessão, fora do worktree. Scripts de skills de fora sempre pedem aprovação.

## Marketplace de plugins (versão 1.1)

O marketplace segue o modelo do Grok Build: catálogo num repositório público no GitHub, entradas por pull request e cada plugin fixado num commit, sem servidor do E6 (P18, P19). Um plugin pode trazer conectores MCP, skills e bots prontos (RF-MKT).

**Manifesto do plugin** (`e6-plugin.json` na raiz do repositório do plugin):

```json
{
  "id": "com.example.postgres",
  "name": "Postgres",
  "version": "1.2.0",
  "publisher": "Example Inc.",
  "license": "MIT",
  "source": { "repo": "https://github.com/example/e6-postgres", "commit": "<sha>" },
  "mcpServers": {
    "postgres": {
      "type": "stdio",
      "command": "npx",
      "args": ["-y", "@example/postgres-mcp@1.2.0"],
      "secrets": ["DATABASE_URL"],
      "readOnlyTools": ["query", "list_tables"]
    }
  },
  "skills": ["skills/sql-review"],
  "permissions": { "network": ["db.example.com"], "filesystem": "none", "commands": [] },
  "compatibility": { "e6": ">=1.1", "clis": ["claude", "codex", "opencode", "antigravity", "grok"] }
}
```

O `id` segue o formato reverso do registro oficial do MCP. Um publicador Verificado prova que é dono do namespace (organização do GitHub ou domínio); Oficial é só o projeto E6; o resto é Comunidade.

**Catálogo**: um repositório de catálogo \[nome a definir\] com uma pasta por plugin. O CI valida o manifesto, confere o commit, calcula os hashes, roda verificações estáticas e gera `index.json` e `revoked.json` assinados com a chave do projeto (P26), publicados no GitHub Pages. Conectores também podem vir do registro oficial do MCP, que foi feito para alimentar marketplaces: o CI importa os escolhidos, e eles passam pela mesma revisão.

**Instalação no núcleo** (crate `e6-plugins`): baixa no commit fixado, confere hash e assinatura, guarda em `<dados>/plugins/<id>@<commit>`, mostra permissões, pede os segredos (Keychain, P21) e instala as dependências do conector num diretório isolado com cache próprio, ou usa a URL remota. Nada é concedido por padrão.

**Gateway MCP** (P20): o e6-mcp, que toda CLI já recebe, também expõe as ferramentas dos plugins concedidos àquele bot, com nome `<plugin>__<ferramenta>`. Cada chamada passa pelo classificador de risco e pela fila; ferramenta fora de `readOnlyTools` conta como escrita; o resultado é marcado como conteúdo não confiável. Assim a configuração é uma só por CLI, a concessão é por bot e trocar de CLI não exige reconfigurar nada. Cada conector roda em processo próprio, só com os seus segredos (RNF-SEG-05).

**Skills de plugins**: copiadas para o worktree junto das nativas, só para bots com concessão; scripts dessas skills sempre pedem aprovação.

**Bots prontos** (desde o lançamento da 1.1): uma entrada do tipo bot traz papel, instruções, CLI sugerida e as skills e conectores que usa, com versões fixadas (P30). Instalar cria o bot no repositório escolhido, com confirmação; os conectores dele só funcionam depois que o usuário os concede.

**Sugestão na conversa**: a ferramenta `suggest_connector` do e6-mcp recebe só um id do catálogo e o motivo. O e6d confere o id, monta um cartão com nome, selo de confiança, permissões e um botão, e o mostra na conversa. O bot não instala nem concede nada; o botão abre o detalhe e a instalação segue o fluxo normal. No máximo uma sugestão do mesmo item por conversa.

**Links de compartilhamento**: `e6code://marketplace/<id>` e `e6code.com/marketplace/<id>` só abrem o detalhe do item, nunca instalam. O app aceita só esse formato exato, sem parâmetros extras.

**Atualização e revogação**: o índice é baixado quando o usuário abre o marketplace ou pede atualização. Atualizações mostram a diferença de permissões e esperam aprovação; itens revogados são desligados com aviso.

**Protocolo**: novas mensagens `marketplace.*` (listar, detalhar, instalar, conceder, atualizar, remover) no mesmo WebSocket, para o iPhone listar e conceder o que está instalado.

## Decisões tomadas

| Decisão | Escolha | Alternativa descartada e motivo |
| --- | --- | --- |
| Base do desktop | Tauri 2, núcleo Rust | Electron: mais pesado |
| Interface | React | Svelte: ecossistema 3D menor. O motivo é de quando o app usaria React Three Fiber, que saiu dele em 29/12; a escolha do React continua |
| Mobile | Tauri Mobile, só cliente | Swift nativo: duplicaria a UI |
| Runtime de agentes | CLIs do usuário via adapters | Eve: roda só na Vercel e exige AI Gateway |
| Memória | SQLite local + MCP próprio | Serviço em nuvem: contra o princípio local primeiro |
| Isolamento | Um worktree por bot e tarefa | Branches no mesmo diretório: conflitos |
| Conexão remota | Direta, LAN ou Tailscale, sem contas | Relay próprio: exige servidor |
| Workflow de merge | Gates + revisores + juiz LLM, inspirado no pstack | Só testes: insuficiente para modo automático |
| Skills nativas | Padrão Agent Skills, entregue por pasta nativa, MCP e pacote de contexto | Só pelo MCP: CLIs que carregam skills sozinhas perderiam o carregamento automático |
| Marketplace | Catálogo no GitHub com índice assinado e gateway MCP do E6 | Servidor próprio: mais um serviço para manter (o E6 já mantém dois serviços: o Umami e o relay de push). Configurar o MCP do plugin direto em cada CLI: perde aprovação e concessão por bot |
| Conectores e skills de fora | Na 1.0, por URL e link do GitHub, pelo mesmo gateway dos plugins | Esperar o marketplace: deixaria o usuário sem conectores na primeira release |
| Licença (22/12) | FSL-1.1-ALv2: uso livre, inclusive comercial; venda proibida; cada versão vira Apache 2.0 em dois anos | Apache 2.0: deixaria qualquer um vender o E6. PolyForm Noncommercial: impediria o uso em empresas e pelo dev solo com o SaaS dele |
| Avisos no iPhone (22/12) | Relay de push sem conteúdo, na fase 2 | Só notificação local: um pedido de aprovação esperaria o app ser aberto |
| Tickets e PRs (22/12) | Crate e6-forge falando direto com as APIs, descoberta por consulta, tokens só no núcleo | Webhooks: exigem endereço público e um servidor do E6 recebendo dados do usuário. Servidores MCP oficiais ou gh e acli como caminho principal: tokens chegariam aos agentes e o E6 perderia o controle de escopo, limites e aprovação |
| Login nas integrações (22/12) | Device flow no GitHub, OAuth com PKCE no Linear, tokens de API com escopos no Jira e no Bitbucket | OAuth com segredo no app (o app é público, o segredo vazaria) ou um servidor do E6 só para trocar o código pelo token |
| Revisão de PR (22/12) | Só leitura pela API, sem checkout e sem rodar nada do PR | Checkout e rodar testes do PR: um PR de fork poderia rodar código na máquina do usuário |
| Permissão do Claude Code (29/12) | Pelo stream (`--permission-prompt-tool stdio`), com `ask` para toda ferramenta, sem hooks e sem a configuração do repositório | Ferramenta `approval_prompt` no e6-mcp como principal: sem um `timeout` próprio, o pedido morre em 30 minutos de silêncio e o E6 não é avisado; fica como reserva. Perguntar se a pessoa confia no repositório e então carregar a configuração dele: o próprio agente poderia escrever um hook que aprova os pedidos dele |
| Macs aceitos (22/12) | Só chip Apple, mínimo macOS 26 (P38) | Binário universal: 3D mais difícil de manter fluido nos Intel e testes próprios para eles |
| Coleta de uso (22/12) | Anônima, com escolha no onboarding e lista fechada de eventos | Sem coleta: nenhum dado sobre o uso real para orientar melhorias |
| Destino da coleta (22/12) | Umami no servidor do projeto, usado pelo app e pelo site, e o relay no mesmo servidor na fase 2 | Serviço de terceiros em nuvem: dados fora do controle do projeto. Serviço próprio: mais código para escrever e manter |
| Destino dos erros (22/12) | Bugsink no mesmo servidor, ao lado do Umami | Umami: corta textos em 500 caracteres e não agrupa erros. GlitchTip: open source, mas mais pesado. Só relatório local: não dá para ver os erros e abrir issues |

## A verificar antes de implementar

- Codex: forma exata de passar o MCP por linha de comando (`-c`) e suporte a `AGENTS.override.md`.
- OpenCode: nome do evento de pedido de permissão e endpoint de resposta na API do `opencode serve`.
- Grok: se o ACP entrega pedidos de permissão ao cliente e se suporta sessão longa com resume.
- Antigravity: se existe um modo com aprovação interativa fora do terminal (ex.: ACP) e como o `--mode` se comporta.
- Skills: pastas conferidas na documentação oficial em 22/12/2026 (Codex, OpenCode e Antigravity: .agents/skills; Grok: .grok/skills). Falta confirmar com as CLIs instaladas se o Grok também lê .agents/skills no projeto e se o Antigravity carrega skills no modo -p.
- Erros do app: se a pilha dos panics se resolve no aparelho com o dSYM dentro do app.
- Relay de push: requisitos atuais do APNs (autenticação por chave .p8 e HTTP/2) e como o Tauri 2 entrega o token do aparelho no iOS.
- Jira Cloud: nomes exatos dos escopos do token de API para ler, comentar, mudar status e criar link remoto, e os detalhes de paginação do `/rest/api/3/search/jql`.
- Linear: filtro por `updatedAt` e por responsável igual ao usuário na API GraphQL.
- Bitbucket Cloud: se existe consulta direta de “PRs em que sou revisor” (não achada), se há API para refazer um deploy, se o escopo `read:pipeline` lê os logs dos passos, e se há PKCE.
- GitHub: se a API de notificações aceita token de usuário de GitHub App (a documentação fala de token clássico), e se a regra de que o autor não aprova o próprio PR vale na API (visto só em resultados de busca).
- GitHub Enterprise Server: a partir de qual versão o device flow existe e o caminho da API GraphQL.
- Cada CLI: como rodar uma sessão só de leitura para a revisão de PR (sem shell e sem escrita).
- macOS 26: item de login com SMAppService para manter o e6d rodando com a janela fechada.

## Fontes

- Claude Code: [sem interface](https://code.claude.com/docs/en/headless), [opções da CLI](https://code.claude.com/docs/en/cli-reference), [permissões](https://code.claude.com/docs/en/permissions) e [SDK oficial em Python](https://github.com/anthropics/claude-agent-sdk-python), que passa `stdio` à CLI
- [Codex App Server](https://developers.openai.com/codex/app-server) e [MCP no Codex](https://developers.openai.com/codex/mcp)
- [Servidor do OpenCode](https://opencode.ai/docs/server/), [MCP no OpenCode](https://opencode.ai/docs/mcp-servers) e [permissões do OpenCode](https://opencode.ai/docs/permissions/)
- [Antigravity CLI sem interface](https://antigravity.google/docs/cli/headless) e [MCP no Antigravity CLI](https://www.antigravity.google/docs/cli/mcp)
- [Grok CLI sem interface](https://docs.x.ai/build/cli/headless-scripting) e [MCP no Grok CLI](https://raw.githubusercontent.com/xai-org/grok-build/main/crates/codegen/xai-grok-pager/docs/user-guide/07-mcp-servers.md)
- [Eve na Vercel](https://vercel.com/docs/frameworks/agents/eve)
- [pstack por Flavio Copes](https://flaviocopes.com/pstack)

* [Marketplace de plugins do Grok Build](https://grok.com/news/grok-plugin-marketplace) e [plugins no Grok Bot](https://composio.dev/blog/how-to-add-mcp-servers-to-grok-bot)
* [Registro oficial do MCP](https://modelcontextprotocol.io/registry/about) e [padrão Agent Skills](https://agentskills.io/home)

- Pastas de skills: [Codex](https://learn.chatgpt.com/docs/build-skills), [OpenCode](https://opencode.ai/docs/skills), [Antigravity](https://antigravity.google/docs/skills) e [Grok Build](https://docs.grok.com/build/features/skills-plugins-marketplaces)
