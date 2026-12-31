# E6 Code — Visão e escopo por fase

Versão de 24/12/2026

> Códigos como P15 ou L4 apontam para o registro interno de decisões do projeto, que não faz parte deste repositório.

O E6 Code é um app desktop de código aberto para consulta e uso (licença FSL, P15) em que o desenvolvedor trabalha com um time de agentes de IA especializados, ou com um agente só, sempre com um orquestrador no centro. Os agentes rodam por cima das CLIs que o usuário já tem (Claude Code, Codex, OpenCode, Antigravity e Grok). A fase 1 entrega o app para macOS; depois vêm iPhone, Windows e Linux, e Android.

Este documento é a referência de produto durante a construção e sai do repositório quando a versão 1.0 estiver pronta (história M12-1 do [backlog](backlog.md)). Os detalhes estão nos documentos irmãos: Requisitos, Arquitetura, Design system e UX, CLAUDE.md, Agentes do Claude Code, Plano de testes e segurança e Plano da landing page (interno, fora deste repositório).

| Documento | Para que serve |
| --- | --- |
| [Requisitos](02-requirements.md) | RF e RNF com ids, prioridade e fase |
| [Arquitetura](03-architecture.md) | Núcleo, adapters, memória e MCP, worktrees, fila, protocolo, disco |
| [Design system e UX](04-design-system.md) | Identidade, temas, movimento, 3D, telas, idiomas |
| [CLAUDE.md e AGENTS.md](../AGENTS.md) | Regras para os agentes no repositório |
| [Agentes do Claude Code](../.claude/agents/) | Os 14 sub-agentes especializados |
| [Plano de testes e segurança](05-test-and-security-plan.md) | Níveis de teste, gates, juiz LLM, modelo de ameaças |

## Para quem

- **Engenheiros de software** que alternam entre muitos repositórios e contextos no mesmo dia e perdem tempo reconstruindo contexto em cada CLI.
- **Devs solo construindo o próprio SaaS**, que precisam de um time inteiro (produto, backend, frontend, QA, segurança) e só têm a si mesmos.

## O problema

As CLIs de agentes são fortes, mas cada uma vive isolada: contexto, memória, regras e skills ficam presos a uma ferramenta. Rodar vários agentes em paralelo no mesmo repositório gera conflito de arquivos. Cada CLI pede aprovação no seu próprio terminal, então o usuário fica pulando entre janelas. Não existe um lugar que mostre o que cada agente está fazendo, quanto disco está usando e o que está esperando por ele.

## O que o E6 Code entrega

1. **Time ou agente único, desde o onboarding.** O usuário monta um time especializado (criado por ele ou sugerido pelo app) ou trabalha com um agente só. No modo agente único, esse agente é o orquestrador e pode sugerir criar outros bots.
2. **Orquestrador no centro.** Só o bot principal cria outros bots. No modo time, os bots conversam entre si e respondem ao orquestrador, que resolve ou pergunta ao usuário.
3. **Sub-agentes em qualquer agente.** Todo agente pode abrir sub-agentes para paralelizar tarefas.
4. **Qualquer CLI, troca a qualquer momento.** Cada agente usa uma CLI diferente, e o usuário troca a CLI de um agente quando quiser.
5. **Memória compartilhada.** Contexto e capacidades (skills, ferramentas, regras) ficam no E6 Code, não na CLI. Trocar de CLI não perde nada.
6. **Um worktree por agente.** Cada agente trabalha isolado; o orquestrador faz o merge na branch principal e remove os worktrees.
7. **Merge configurável.** O padrão espera a aprovação do usuário. O orquestrador pode sugerir merge automático para os próximos, e aí segue um workflow de desenvolvimento rígido (revisão, validação, performance e qualidade).
8. **Uma fila de aprovações.** Todos os pedidos de permissão de todas as CLIs caem numa fila só, no desktop e no iPhone, com nível de autonomia por agente.
9. **Experiência visual marcante.** Visual moderno e componentes de qualidade, com luz e movimento próprios, da abertura do app às interações entre bots. Na 1.0, a cena 3D fica na abertura; não há palco 3D (decidido em 23/12).
10. **Performance e disco sob controle.** App fluido, arquivos temporários removidos após o uso, caches gerenciados e uso de disco visível por bot, por repositório e do app.
11. Skills nativas do E6 Code. O app traz skills próprias (e6-\*) que ensinam qualquer CLI a trabalhar dentro do E6: o que o E6 consegue fazer, como reportar, conversar com outros bots, usar a memória e pedir merge.
12. Conectores e skills de fora desde a 1.0. O usuário adiciona um servidor MCP pelo endereço (URL) e faz login ali mesmo, traz skills por link do GitHub ou usa as que já tem nas pastas das CLIs. Na 1.1, o marketplace junta tudo isso num catálogo, com bots prontos.

## Glossário

| Termo | Significado |
| --- | --- |
| Bot ou agente | Uma persona com papel, instruções, capacidades e uma CLI escolhida. |
| Orquestrador | O bot principal. Distribui tarefas, recebe relatórios, resolve conflitos, cria bots e faz merges. |
| Modo time | Vários bots especializados coordenados pelo orquestrador. |
| Modo agente único | Um bot só, que é o próprio orquestrador. |
| Sub-agente | Execução paralela aberta por um agente, de vida curta, sem identidade própria no time. |
| CLI | A ferramenta de agente instalada pelo usuário: Claude Code, Codex, OpenCode, Antigravity ou Grok. |
| Adapter | Módulo do núcleo que conversa com uma CLI específica e traduz eventos para o formato do E6. |
| Núcleo (e6d) | O processo Rust que roda os agentes, a memória e a fila. Roda no Mac do usuário ou num servidor. |
| Cliente | A interface (desktop ou iPhone) que comanda o núcleo. |
| Worktree | Cópia de trabalho git isolada, uma por agente. |
| Memória compartilhada | Base local (SQLite com busca semântica) que todas as CLIs acessam pelo servidor MCP do E6. |
| Capacidades | Skills, ferramentas e regras que o E6 entrega a qualquer CLI. |
| Fila de aprovações | Lista única de pedidos de permissão de todos os agentes. |
| Nível de autonomia | Pergunta tudo, pergunta só o arriscado, ou autônomo dentro do worktree. |
| Política de merge | Manual (padrão) ou automática com workflow de qualidade obrigatório. |
| Skill nativa | Skill que vem com o app (prefixo e6-) e ensina a CLI a operar dentro do E6. |
| Plugin | Pacote instalável do marketplace com conectores MCP, skills e bots prontos (a partir da 1.1). Na 1.0, conectores e skills de fora já entram um a um, sem marketplace. |
| Marketplace | Catálogo de plugins dentro do app, alimentado por um repositório público no GitHub (a partir da 1.1). |

## Princípios do produto

- **Local primeiro.** Código, conversas e memória ficam na máquina do usuário; só as próprias CLIs falam com os seus provedores, e o núcleo fala direto com GitHub, Jira, Linear e Bitbucket quando o usuário liga essas integrações, com os tokens dele guardados no Keychain. O E6 envia apenas a coleta anônima de uso e os erros do app, se a pessoa aceitou (P14, P34) e, na fase 2, avisos de push sem o conteúdo dos pedidos (P7). Sem contas na v1.
- **O usuário decide.** O padrão é pedir aprovação. Autonomia é algo que o usuário liga, por agente.
- **Agnóstico de CLI.** Nenhuma funcionalidade central depende de uma CLI específica.
- **Bonito e rápido ao mesmo tempo.** Todo efeito visual tem orçamento de performance e respeita a preferência de movimento reduzido.
- **Código aberto para consulta e uso.** Código no GitHub sob a licença FSL: qualquer pessoa ou empresa pode usar, ninguém pode vender (P15). Executáveis no GitHub Releases, financiado por patrocinadores.

## Fases

| Fase | Plataforma | O que entrega | Critério de saída |
| --- | --- | --- | --- |
| 1 | macOS 26 ou mais novo (P38), só Macs com chip Apple (P3) | App desktop completo: núcleo, 5 adapters, time e agente único, worktrees, memória, fila, design system, abertura com objeto 3D, disco, patrocínio | Release assinado e notarizado no GitHub Releases, com atualização automática e todos os gates do plano de testes verdes |
| 1.1 | macOS | Marketplace de plugins: conectores MCP, skills e bots prontos de terceiros, instalados e concedidos por bot; o bot sugere conectores na conversa | Catálogo público no GitHub, instalação verificada por hash, permissões por bot e conectores passando pelo gateway do E6 com aprovações |
| 2 | iPhone | Cliente que comanda o núcleo do Mac ou de um servidor, pela rede local ou Tailscale, com avisos mesmo com o app fechado (relay de push, P7) | App aprovado no TestFlight, pareamento por QR code e fila de aprovações funcionando fora de casa via Tailscale |
| 3 | Windows e Linux | App desktop com o mesmo núcleo e a mesma UI | Instaladores assinados (MSI e AppImage, deb, rpm) no GitHub Releases e testes E2E nos dois sistemas |
| 4 | Android | Cliente igual ao do iPhone | App publicado na Play Store (teste interno) e APK no GitHub Releases |
| Paralela | Web | Nova landing page em e6code.com com seção de patrocinadores | Site novo no ar substituindo a v1, depois da aprovação do mantenedor |

## Fase 1 — macOS

**Dentro do escopo**

- Onboarding: detecta CLIs instaladas, escolhe modo time ou agente único, sugere um time por tipo de projeto, conecta o primeiro repositório.
- Workspace com vários repositórios; cada repositório tem seu time ou agente.
- Criação e edição de bots, com troca de CLI, modelo e esforço; templates de bots (arquiteto, backend, frontend, QA, segurança, design, DevOps, docs).
- Orquestrador com o plano de cada pedido à vista (tarefas, donos e dependências), mensagens entre bots e perguntas ao usuário.
- Sub-agentes paralelos (nativos da CLI quando ela suporta; senão, sessões paralelas abertas pelo E6).
- Adapters para Claude Code, Codex, OpenCode, Antigravity e Grok, com matriz de capacidades.
- Memória compartilhada com servidor MCP próprio e geração de AGENTS.md e CLAUDE.md por worktree.
- Worktree por agente, merge manual ou automático, limpeza automática.
- Fila de aprovações com nível de autonomia por agente.
- Painel de disco (por bot, por repositório e do app), limpeza de temporários e caches.
- Design system completo, temas claro e escuro, abertura com objeto 3D, inglês e pt-BR.
- Patrocínio no app com Stripe Payment Links.
- Atualização automática pelo GitHub Releases.
- Modo servidor: o mesmo núcleo roda sem interface num Mac ou Linux remoto (preparação para a fase 2).
- Skills nativas e6-\* entregues a todas as CLIs: na pasta de skills da CLI quando ela tem uma, e sempre pelo MCP do E6.
- Conectores e skills de fora: servidor MCP pelo endereço (URL) com login ali mesmo, skills por link do GitHub fixadas num commit e uso das skills que o usuário já tem nas CLIs, tudo pelo gateway do E6 com aprovações e concessão por bot.
- Coleta anônima de uso: o onboarding pergunta se a pessoa quer manter ligada, explica por que ajuda a melhorar o app e avisa que dá para mudar quando quiser nas configurações (P14, P33, P34).
- Tickets do GitHub Issues, do Jira e do Linear (decidido em 22/12): um ticket atribuído a você faz o orquestrador começar sozinho, com uma conversa e bots para o ticket; ele analisa, refina, implementa, testa, abre o PR com uma aprovação sua por ticket, corrige a pipeline, testa em DEV quando existe, acompanha o deploy depois do merge e sugere rollback se algo der errado (P48 a P64).
- Revisão de PR no GitHub e no Bitbucket (decidido em 22/12): se você ligar, o E6 revisa os PRs em que você foi marcado como revisor, mostra os achados e só comenta ou aprova com a sua aprovação (P55, P65).

**Fora do escopo da fase 1**: app de iPhone, Windows, Linux desktop, contas de usuário, sincronização em nuvem, marketplace de plugins (entra na versão 1.1).

## Versão 1.1 — Marketplace de plugins

Depois da 1.0, o app do macOS ganha um marketplace onde o usuário encontra e instala plugins: conectores MCP, skills e bots prontos. Um plugin pode trazer vários itens juntos, como no Grok Build e no Grok Bot (ex.: “1 conector, 2 skills”).

Entra na 1.1: catálogo público no GitHub, sem servidor próprio; busca e filtros; níveis de confiança (Oficial, Verificado, Comunidade); tela de permissões antes de instalar; concessão por bot, time ou repositório; segredos no Keychain; atualizações só com aprovação; revogação de itens perigosos; instalação local para quem desenvolve plugins; bots prontos desde o lançamento; o bot sugere um conector na conversa e o usuário liga com um botão. Conectores por URL e skills por link do GitHub já existem desde a 1.0; o marketplace reúne e organiza tudo isso.

Fica fora: avaliações e comentários de usuários e venda de plugins, porque exigem contas e servidor. As fases 2, 3 e 4 herdam o marketplace; no iPhone, ele só mostra e concede o que já está instalado no núcleo.

## Fase 2 — iPhone

O app do iPhone é só um cliente: não roda agentes. Ele comanda o núcleo que está no Mac ou num servidor, pela rede local ou pelo Tailscale, sem contas. Entra: pareamento por QR code, lista de repositórios e bots, conversa com o orquestrador e com cada bot, fila de aprovações, diffs e merge, notificações e painel de disco. As notificações chegam também com o app fechado, por um pequeno servidor do E6 (relay de push) que só repassa o aviso à Apple, sem o conteúdo do pedido (P7, P32). Fica fora: editar código no celular e rodar CLIs no celular.

## Fase 3 — Windows e Linux

Mesmo núcleo e mesma UI. O trabalho é empacotamento, assinatura, caminhos de arquivos, shells (PowerShell e bash) e diferenças de cada CLI nesses sistemas. Entra também o teste E2E com WebDriver, que o Tauri suporta nesses sistemas.

## Fase 4 — Android

Cliente igual ao do iPhone, reaproveitando a mesma UI React pelo Tauri Mobile.

## Fora do escopo da v1

- Contas, login e sincronização em nuvem (pode vir depois, se o app crescer).
- Servidor hospedado pelo projeto, com três exceções no mesmo servidor: o Umami, que recebe desde a 1.0 a coleta anônima do app e as visitas do site (P33, P39), o Bugsink, que recebe os erros do app desde a 1.0 (P44), e o relay de push, na fase 2 (P7). Nenhum deles recebe código, conversas ou o conteúdo dos pedidos. O núcleo remoto é sempre do próprio usuário.
- Coleta de conteúdo: código, diffs, conversas, prompts, caminhos e nomes de repositório nunca saem pelo E6. A coleta anônima de uso entra na 1.0, com escolha no onboarding (P14).
- Cobrança dentro do app. Patrocínio é por links do Stripe abertos no navegador.
- Webhooks e qualquer servidor do E6 para as integrações: tickets e PRs são descobertos por consulta (P57). GitLab, Azure DevOps e o Bitbucket Issues, que a Atlassian removeu, ficam para depois. Executar rollback ou deploy de produção sozinho também fica fora (P54).

## Métricas de sucesso

| Métrica | Fonte | Meta inicial |
| --- | --- | --- |
| Downloads por release | GitHub Releases | Acompanhar a cada versão |
| Estrelas e forks | GitHub | Acompanhar mensalmente |
| Issues de bug abertas por versão | GitHub Issues | Queda a cada release |
| Tempo de abertura do app | Benchmark interno no M1 | Menos de 2 s até a tela inicial, sem contar a animação de abertura (RNF-PRF-01) |
| Fluidez | Benchmark interno | 60 fps na conversa com 6 bots ativos |
| Patrocinadores ativos | Painel do Stripe | Primeiro patrocinador empresa |
| Uso por função, CLIs mais usadas, abertura e FPS em máquinas reais | Coleta anônima, só de quem deixou ligada (P14) | Acompanhar a cada versão |

## Marcos da fase 1

| Marco | Entrega | Depende de |
| --- | --- | --- |
| P0 | Protótipo descartável: identidade, movimento, telas da 1.0, o visual aprovado medido dentro do Tauri e Claude Code sem interface; logo, ícone do app e conjunto de ícones finais (decidido em 22/12) | — |
| M0 | Repositório, workspace Cargo, monorepo pnpm, CI, CLAUDE.md, agentes, OpenSpec | P0 |
| M1 | Núcleo e6d, protocolo cliente-servidor, adapter do Claude Code de ponta a ponta | M0 |
| M2 | Casca da UI, design system base, temas, i18n | M0 |
| M3 | Worktrees, merge manual, limpeza | M1 |
| M4 | Memória SQLite, busca semântica, servidor MCP do E6, AGENTS.md por worktree, skills nativas e6-\*, MCP por URL com login e skills por link do GitHub | M1 |
| M5 | Adapters de Codex, OpenCode, Antigravity e Grok, troca de CLI | M1, M4 |
| M6 | Fila de aprovações, níveis de autonomia, classificador de risco | M1 |
| M7 | Modo time: orquestrador, mensagens entre bots, sub-agentes, merge automático com gates | M3 a M6 |
| M8 | Abertura do app com objeto 3D, luz, animações, polimento visual | M2 |
| M9 | Painel de disco, gestão de caches, patrocínio no app, coleta anônima com escolha no onboarding | M1, M2 |
| M10 | Tickets: logins e consultas do GitHub Issues, do Jira e do Linear, caixa de tickets, ciclo do ticket com conversa e bots, modo de merge por PR, uma aprovação por ticket para o push e o PR, correção da pipeline, teste em DEV, acompanhamento do deploy, sugestão de rollback, limites e fixtures maliciosos | M3, M6, M7 |
| M11 | Revisão de PR no GitHub e no Bitbucket: descoberta dos PRs, revisão só lendo, tela de achados, publicação com aprovação, PR de fork malicioso no teste | M10 |
| M12 | Assinatura, notarização, atualização automática, Umami no ar no servidor do projeto, teste de privacidade da coleta passando (P41), Bugsink no ar com o teste de privacidade dos erros passando (P45), remoção dos documentos de produto e do backlog do repositório (decidido em 22/12, história M12-1), release 1.0 no GitHub | Todos |
| M13 | Versão 1.1: marketplace de plugins (catálogo, instalação verificada, permissões, gateway, atualizações, revogação) | M12 |

## O que a pesquisa mostrou

- **Eve, da Vercel, existe** e foi lançado em 17 de junho de 2026, com licença Apache 2.0. É um framework TypeScript (Node 24+) que trata cada agente como uma pasta (modelo, instructions.md, tools/, skills/, subagents/), com sessões duráveis, políticas de aprovação por ferramenta (never, once, always, auto) e sub-agentes declarados. Hoje ele roda só na Vercel e depende de AI Gateway, Workflows e Sandbox. Por isso o E6 não usa o Eve como runtime, mas copia três ideias dele: agente como pasta, políticas de aprovação por ferramenta e sub-agentes declarados com descrição de quando delegar.
- **pstack** é um plugin de Lauren Tan no repositório cursor/plugins, com versão oficial para Claude Code. Ele roteia cada pedido para um playbook (bug fix, feature, refactor, perf e outros), exige verificação real do resultado, revisão por vários revisores e ship em worktree isolado. O workflow de merge automático do E6 segue esse modelo.
- **As cinco CLIs rodam sem interface e aceitam MCP**, mas cada uma de um jeito. O detalhe está no documento de Arquitetura.
- Grok Build tem um marketplace de plugins desde 11 de junho de 2026. Cada plugin junta skills, comandos, agentes, hooks e servidores MCP; o catálogo é um repositório no GitHub que aceita pull requests, e cada plugin fica fixado num commit verificado na instalação. No Grok Bot, cada plugin traz conector e skills juntos e conecta por OAuth. O marketplace do E6 segue esse modelo de catálogo no GitHub, sem servidor.

## Fontes

- [Eve na Vercel](https://vercel.com/docs/frameworks/agents/eve) e [lançamento do Eve no The New Stack](https://thenewstack.io/vercel-launches-eve-an-open-source-framework-that-treats-agents-as-directories/)
- [Análise do pstack por Flavio Copes](https://flaviocopes.com/pstack)
- [Stripe: deixar o cliente escolher o valor](https://docs.stripe.com/payments/checkout/pay-what-you-want)

* [Marketplace de plugins do Grok Build](https://grok.com/news/grok-plugin-marketplace) e [como o Grok Bot adiciona plugins e servidores MCP](https://composio.dev/blog/how-to-add-mcp-servers-to-grok-bot)
* [Registro oficial do MCP](https://modelcontextprotocol.io/registry/about) e [padrão Agent Skills](https://agentskills.io/home)
* [FSL-1.1-ALv2 no registro SPDX](https://spdx.org/licenses/FSL-1.1-ALv2.html) e [site da Functional Source License](https://fsl.software/)
* [Apple: atualizações de segurança](https://support.apple.com/en-us/100100)
* [Umami: variáveis de ambiente](https://docs.umami.is/docs/environment-variables), [configuração do script do site](https://docs.umami.is/docs/tracker-configuration) e o código da versão 3.5.1 ([localização](https://raw.githubusercontent.com/umami-software/umami/v3.5.1/src/lib/detect.ts), [envio](https://raw.githubusercontent.com/umami-software/umami/v3.5.1/src/app/api/send/route.ts), [sessão](https://raw.githubusercontent.com/umami-software/umami/v3.5.1/src/lib/collection-session.ts))
