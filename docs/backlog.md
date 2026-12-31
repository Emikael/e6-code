# Backlog da fase 1

Lista única de histórias. Cada linha vira uma mudança do OpenSpec só quando chega a vez dela, e cabe em um pull request. Os marcos M3 em diante são quebrados em histórias quando o marco anterior estiver no meio.

Decidido em 22/12/2026: o protótipo (P0) vem antes do M0, cada história é um pull request com merge feito pelo mantenedor, e as histórias ficam neste arquivo, sem espelho em outra ferramenta.

Este arquivo e os documentos `docs/01` a `docs/05` são temporários: a história M12-1 remove todos quando a versão 1.0 estiver pronta. Até lá, cada história atualiza no mesmo pull request o que ela mudar neles.

Estado: ` ` a fazer, `~` em andamento, `x` pronta (com o número do PR).

## P0 — Protótipo (o código é descartável e fica fora do git; os arquivos finais da P0-6 entram)

| | História | Resultado que encerra | Decide |
| --- | --- | --- | --- |
| [x] #5 | P0-1 Direção visual | A direção aprovada em etapas, nos dois temas, com 6 bots, conversa, fila e pedido de aprovação | Identidade e layout principal |
| [x] #7 | P0-2 Abertura e botões | A abertura e os botões com todos os estados, na direção escolhida. O tempo e o desenho da abertura mudaram na P0-5 | Linguagem de movimento |
| [x] #8 | P0-5 Telas principais | Todas as telas da 1.0 desenhadas na direção escolhida, nos dois temas, com dados de exemplo, e o desenho do ícone e da abertura, aprovados pelo mantenedor em três rodadas | O visual e o fluxo de cada tela, o ícone e a abertura |
| [x] #9 | P0-7 Correções da crítica de design | Os problemas achados na crítica das telas da P0-5 corrigidos no protótipo, com as capturas refeitas e as regras em `docs/design/decisions.md` | Quando usar âmbar, onde o erro aparece e o nome de cada coisa |
| [x] #10 | P0-8 Cor do agente que espera | O agente que espera a pessoa mantém a cor do papel e ganha um ponto âmbar, em todas as telas que mostram o estado, com as capturas refeitas | Como o estado "esperando você" aparece no agente |
| [x] #11 | P0-6 Logo e ícones | O logo, os arquivos finais do ícone do app para macOS, o símbolo de uma cor e o conjunto de ícones da v1, aprovados pelo mantenedor e salvos em `assets/` | A marca e os ícones definitivos |
| [x] #12 | P0-3 Visual dentro do Tauri | A tela aprovada com 6 bots e as duas aberturas medidas na janela real do Tauri, no MacBook Air M1: tempo de abertura, fps, memória e CPU em repouso | Se o visual aprovado atende RNF-PRF-01, 02, 06 e 08, e se o app ainda precisa do React Three Fiber |
| [x] #13 | P0-4 Claude Code sem interface | Um script abre uma sessão, recebe o streaming, responde um pedido de permissão e retoma a sessão | Se o caminho de aprovação do M1 e do M6 funciona |

A ordem é a da tabela; as histórias que já existiam mantêm o número. A P0-3 e a P0-4 são testes técnicos. A P0-3 usa a tela e as aberturas aprovadas na P0-5; a P0-4 não depende de nenhuma outra.

**P0-5, telas por rodada** (lista tirada de "Telas e fluxos", em `docs/04-design-system.md`). O mantenedor aprova uma rodada antes da seguinte:

1. **Dia a dia:** onboarding, workspace, time, conversa, plano da tarefa, fila de aprovações e revisão de merge.
2. **Bots e ajustes:** editor de bot, memória, capacidades, adicionar conector, adicionar skill, disco, patrocínio e configurações. Inclui o que faltou nas duas primeiras rodadas:
   - CLI, modelo e esforço em todo lugar onde se escolhe a CLI (RF-BOT-01).
   - Sugestão de outro bot no modo agente único (RF-BOT-05), busca nas conversas (RF-ORQ-07) e anexos na caixa de mensagem.
   - Conflito no merge (RF-GIT-07) e registro das decisões de merge (RF-GIT-10).
   - Pedidos de edição de arquivo e de ferramenta MCP (RF-APR-02).
   - Avisos de bot travado (RF-ORQ-08), CLI que quebrou a integração (RF-CLI-07), pouco disco (RF-DSK-06) e cópias de trabalho que sobraram (RNF-CNF-03), e as diferenças entre as CLIs (RF-CLI-05).
3. **Tickets e revisão de PR:** integrações, caixa de tickets, conversa do ticket, cartão "Abrir o PR", pipeline e deploy, sugestão de rollback, revisão de PR e barra de menus.

- A abertura da P0-2 foi refeita aqui, junto com o ícone: uma galáxia em 3D que vira o ícone do app. O marketplace e o detalhe do plugin ficam para a 1.1, e os dispositivos pareados, para a fase 2.
- Cada tela mostra também os estados que mudam o desenho, como vazio, carregando e erro.
- As telas são só desenho: sem o núcleo e sem código do app. As capturas aprovadas ficam em `docs/design/screens/`, e as histórias de interface partem delas.

**P0-6, arquivos finais.** O mantenedor escolhe entre opções lado a lado, e só o que foi aprovado entra no git:

- `assets/brand/`: o logo (símbolo e logotipo) em SVG, para os dois temas, o símbolo de uma cor, para a barra de menus, e a arte do ícone do app, quadrada e com transparência. O ícone aprovado na P0-5 é uma imagem com milhares de estrelas, que não cabe num SVG: o formato do arquivo se decide aqui.
- `assets/icons/`: o conjunto de ícones em SVG, na grade de 24 px, com todos os que as telas aprovadas na P0-5 e na P0-7 usam.
- Ficam para depois: o ícone do iOS (fase 2) e o favicon, as imagens para redes sociais e o guia da marca (landing page).

Saída: `docs/design/decisions.md`, com as capturas e os números, os arquivos da P0-6 e a seção "Claude Code sem interface" de `docs/03-architecture.md` (P0-4).

As oito histórias do P0 estão encerradas e aprovadas pelo mantenedor, a última em 29/12/2026. O M0 só começa com o ok dele.

## M0 — Fundação

| | História | Resultado que encerra | Depende de |
| --- | --- | --- | --- |
| [x] #15 | M0-1 Workspace | `just setup` e `just check` rodam num clone limpo, com um crate e um pacote de exemplo; as skills geradas pelo `openspec init` entram no repositório | P0 |
| [x] #16 | M0-2 CI | O mesmo `just check` roda no GitHub em macOS, com actions fixadas em commit e sem segredos; passa a ser obrigatório na `main` | M0-1 |
| [x] #17 | M0-3 Limites de dependências | `cargo deny`, `pnpm audit` e Dependabot ligados; uma licença proibida quebra o check, e também um crate ou pacote nosso sem `FSL-1.1-ALv2` ou que aceite ser publicado | M0-1 |
| [x] #18 | M0-4 App vazio | O Tauri abre uma janela com a cor e a fonte escolhidas no P0 e com o ícone do app da P0-6; o lint e os tipos do `just check` passam a cobrir `apps/` | M0-1 |
| [x] #19 | M0-5 Teste do app real | A skill `verify-e6` abre o app, navega, captura a tela e fecha; o caminho do WebdriverIO no macOS está decidido num ADR; um teste permanente confere as permissões da página e as saídas para a rede que a M0-4 fechou | M0-4 |
| [x] #20 | M0-6 Orçamentos de performance | `just bench` mede abertura e fps e falha acima do limite | M0-4 |

## M1 — Núcleo com o Claude Code

| | História | Resultado que encerra | Requisitos | Depende de |
| --- | --- | --- | --- | --- |
| [ ] | M1-1 Protocolo | Tipos em Rust geram o TypeScript; um tipo alterado sem regenerar quebra o check | RF-CLI-02, RNF-MAN-02 | M0 |
| [ ] | M1-2 Núcleo no ar | `e6d serve` abre, aceita um cliente local e fecha sem deixar processo; menos de 80% de cobertura nas crates de domínio quebra o check; a história decide se o desenvolvimento usa uma pasta de dados própria, separada da do app instalado | RF-DSK-02, RNF-MAN-01 | M1-1 |
| [ ] | M1-3 Registro de eventos | Eventos gravados no SQLite sobrevivem a uma queda e o cliente continua de onde parou | RF-ORQ-07, RNF-CNF-02 | M1-2 |
| [ ] | M1-4 CLI falsa | Um binário de teste repete gravações de sessões para todos os testes seguintes | RF-CLI-02 | M1-1 |
| [ ] | M1-5 Detectar CLIs | O núcleo lista as CLIs instaladas, a versão e se há login, sem ler credenciais | RF-ONB-01, RF-CLI-06 | M1-2 |
| [ ] | M1-6 Sessão do Claude Code | Uma conversa real com streaming, interrupção e retomada; a queda da CLI não derruba o núcleo | RF-CLI-01, RF-CLI-03, RNF-CNF-01 | M1-3, M1-4 |
| [ ] | M1-7 Pedido de permissão | Um pedido do Claude Code chega ao cliente, é respondido e a sessão segue | RF-CLI-05, RF-APR-01 | M1-6 |

A M1-5, a M1-6 e a M1-7 partem da seção "Claude Code sem interface" de `docs/03-architecture.md`, que diz o que cada uma precisa resolver.

## M2 — Interface base

| | História | Resultado que encerra | Requisitos | Depende de |
| --- | --- | --- | --- | --- |
| [ ] | M2-1 Tokens e temas | Os tokens do P0 em claro e escuro, com contraste conferido no check; as duas cores `env` usadas no Rust são geradas dos tokens | RF-ONB-06 | M0-4 |
| [ ] | M2-2 Idiomas | Inglês e pt-BR trocados em tempo real; texto fixo no código quebra o check; o menu do macOS também é traduzido | RF-ONB-06 | M0-4 |
| [ ] | M2-3 Componentes base | Botão, campo, cartão e diálogo com teclado, foco e movimento reduzido; os ícones da P0-6 viram componentes React | RF-APR-02 | M2-1 |
| [ ] | M2-4 Casca do app | Barra lateral, conversa e área principal ligadas ao núcleo real; os builds de teste e de medição do app abrem o próprio núcleo, numa pasta própria; o `just bench` passa a medir a resposta ao clique (100 ms), a memória e a CPU, e a história decide o que é "interativo" com o núcleo; a CSP passa a permitir só o endereço do núcleo, e o teste do app real continua barrando os outros | RF-ORQ-07 | M1-3, M2-3, M2-6 |
| [ ] | M2-5 Conversa | Falar com o Claude Code pela interface, com eventos de ferramenta recolhíveis | RF-CLI-02 | M1-6, M2-4 |
| [ ] | M2-6 Página sem quadros | A página não cria quadros e recusa HTML escrito como texto (Trusted Types), o que fecha o resto do WebRTC; um `dns-prefetch` não consulta nome nenhum, conferido num macOS 26; todo pedido de câmera e microfone é negado; o caso entra no teste permanente da M0-5 | RNF-SEG-02 | M0-5, M2-3 |

## M12 — Release 1.0 (histórias já definidas)

As outras histórias do M12 são quebradas quando o marco chegar perto. A que montar o app para distribuir repete nele a busca do `just build` pelo servidor de teste ([ADR 0001](adr/0001-real-app-test-on-macos.md)) e pelo código de medição, mede o tamanho do instalador e confere à mão a abertura a frio num MacBook Air M1.

| | História | Resultado que encerra | Depende de |
| --- | --- | --- | --- |
| [ ] | M12-1 Remover a documentação de produto | `docs/01` a `docs/05` e este arquivo saem do repositório sem deixar referência quebrada, e o `just check` continua verde | Todas as outras histórias da 1.0; é a última antes da tag |
| [ ] | M12-2 Contribuições de fora | O `CLA.md` está publicado e um check obrigatório só passa com o acordo aceito; só então o repositório recebe PR de quem não é colaborador | M0-2 |
| [ ] | M12-3 Licenças dentro do app | O app distribuído leva os avisos de licença do que vai dentro dele: crates, pacotes npm e fonte (RNF-LIC-01) | M0-4 |

O que a M12-1 faz, nesta ordem:

1. Leva para o lugar definitivo o que ainda vale e só existe nesses documentos: os requisitos com os ids `RF-` e `RNF-` para `openspec/specs/`, os orçamentos de performance e de 3D para a configuração que o `just bench` lê, e o modelo de ameaças com a lista de fixtures maliciosos para junto dos testes de segurança. A proposta diz o que vai para onde.
2. Pergunta ao mantenedor onde ficam as histórias da 1.1 e das fases 2 a 4, porque esta lista deixa de existir.
3. Troca tudo o que aponta para esses arquivos: "Read first", "Stories", regras e definição de pronto do `AGENTS.md`, `CLAUDE.md`, os sub-agentes, `openspec/config.yaml`, as skills e os textos do código.
4. Remove os arquivos. `AGENTS.md`, `CLAUDE.md`, os sub-agentes, as skills, os ADRs, `docs/design/` e as specs ficam, porque são mantidos junto com o código.
5. Prova: `git grep -nE "docs/0[1-5]|(^|[^0-9])0[1-5]-[a-z-]+\.md|backlog\.md" -- ':!openspec/changes/archive'` não encontra nada.

Os arquivos removidos continuam no histórico do Git.

## Ordem depois disso

1. **M3 Worktrees e merge manual**, depois **M6 Aprovações**. Com os dois, o E6 Code já serve para desenvolver o próprio E6 Code, com um agente.
2. **M4 Memória, MCP e skills**, depois **M5 Outras CLIs**.
3. **M7 Modo time**. O `just bench` passa a medir os gestos e a memória com seis bots na tela.
4. **M8 Abertura 3D e acabamento** e **M9 Disco, patrocínio e coleta**.
5. **M10 Tickets**, **M11 Revisão de PR** e **M12 Release 1.0**, que termina com a M12-1.
6. **M13 Marketplace (1.1)**.
