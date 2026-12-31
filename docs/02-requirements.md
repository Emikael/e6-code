# E6 Code — Requisitos funcionais e não funcionais

Versão de 24/12/2026

> Códigos como P15 ou L4 apontam para o registro interno de decisões do projeto, que não faz parte deste repositório.

Este documento lista o que o E6 Code precisa fazer (requisitos funcionais, RF) e com que qualidade (requisitos não funcionais, RNF). Cada requisito tem um id estável para ser citado em propostas OpenSpec, testes e PRs. A coluna Fase diz quando o requisito entra; P1 a P16 remetem às premissas do documento de Visão.

Prioridade: **Obrigatório** bloqueia o release da fase; **Importante** entra na fase se couber; **Desejável** pode ir para a fase seguinte.

## Onboarding

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-ONB-01 | Detectar quais das 5 CLIs estão instaladas, a versão de cada uma e se estão autenticadas, sem pedir credenciais ao usuário. | Obrigatório | 1 |
| RF-ONB-02 | Mostrar, para cada CLI ausente, como instalá-la (comando e link oficial), sem instalar nada por conta própria. | Obrigatório | 1 |
| RF-ONB-03 | Deixar o usuário escolher modo time ou modo agente único na primeira execução, com explicação curta e animada de cada um. | Obrigatório | 1 |
| RF-ONB-04 | No modo time, sugerir um time inicial conforme o tipo de projeto detectado no repositório (ex.: SaaS web, API, app mobile, biblioteca), editável antes de confirmar, inclusive a CLI, o modelo e o esforço de cada bot. | Obrigatório | 1 |
| RF-ONB-05 | Conectar o primeiro repositório local (pasta git) e validar que é um repositório git com working tree limpo ou avisar o que está sujo. | Obrigatório | 1 |
| RF-ONB-06 | Escolher idioma (inglês ou pt-BR) e tema (claro, escuro ou do sistema). | Obrigatório | 1 |
| RF-ONB-07 | Permitir pular o onboarding e voltar a ele depois pelas configurações. | Importante | 1 |
| RF-ONB-08 | Mostrar uma tela de coleta anônima de uso: explica por que manter ligada ajuda no desenvolvimento e nas melhorias do app, diz o que é e o que nunca é coletado, diz que os erros do app também são enviados, sem a mensagem original (P34, P44), e avisa que dá para ligar ou desligar quando quiser nas configurações. A opção aparece ligada; nada é enviado antes de o usuário responder essa tela. Se o onboarding for pulado, a coleta fica desligada até a tela ser respondida (P14). | Obrigatório | 1 |

## Repositórios e workspace

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-REP-01 | Gerenciar vários repositórios no mesmo workspace, cada um com seu time ou agente único. | Obrigatório | 1 |
| RF-REP-02 | Trocar de repositório em um clique, mantendo o estado de cada um (bots rodando, fila, conversas). | Obrigatório | 1 |
| RF-REP-03 | Mostrar por repositório: branch principal, worktrees ativos, tarefas abertas, aprovações pendentes e uso de disco. | Obrigatório | 1 |
| RF-REP-04 | Detectar a branch principal (main, master ou configurada) e permitir trocá-la. | Obrigatório | 1 |

## Bots e times

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-BOT-01 | Criar bot com nome, papel, instruções, capacidades (skills, ferramentas, regras), CLI, modelo, esforço e nível de autonomia. Os níveis de esforço dependem do modelo: o E6 mostra só os que ele aceita e qual é o padrão. Modelo e esforço podem mudar no meio da conversa e valem a partir da próxima mensagem; trocar a CLI segue RF-BOT-06. | Obrigatório | 1 |
| RF-BOT-02 | Oferecer templates de bots: orquestrador, arquiteto, backend, frontend, QA, segurança, design, DevOps e documentação. | Obrigatório | 1 |
| RF-BOT-03 | Salvar cada bot como uma pasta legível (agent.toml, instructions.md, skills/, rules/), no estilo agente como pasta do Eve, para versionar e compartilhar. | Importante | 1 |
| RF-BOT-04 | Só o orquestrador cria, edita ou remove bots. O usuário também pode, pela interface. Nenhum outro bot pode. | Obrigatório | 1 |
| RF-BOT-05 | No modo agente único, o agente é o orquestrador e pode sugerir criar outros bots; a criação só acontece depois da confirmação do usuário. | Obrigatório | 1 |
| RF-BOT-06 | Trocar a CLI de um bot a qualquer momento, inclusive no meio de uma tarefa, sem perder contexto nem capacidades (ver RF-MEM). | Obrigatório | 1 |
| RF-BOT-07 | Pausar, retomar, interromper e reiniciar um bot. | Obrigatório | 1 |
| RF-BOT-08 | Exportar e importar um time inteiro como pasta ou arquivo compactado. | Desejável | 1 |

## Orquestração e comunicação

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-ORQ-01 | O orquestrador recebe o pedido do usuário, quebra em tarefas, atribui a bots e acompanha num plano visível, com o estado, o dono e as dependências de cada tarefa. | Obrigatório | 1 |
| RF-ORQ-02 | No modo time, bots trocam mensagens entre si por um canal do E6 (não pelo terminal) e reportam progresso ao orquestrador. | Obrigatório | 1 |
| RF-ORQ-03 | O orquestrador resolve bloqueios entre bots ou faz uma pergunta ao usuário; perguntas aparecem como cartão com opções quando possível. | Obrigatório | 1 |
| RF-ORQ-04 | Todo agente pode abrir sub-agentes para paralelizar. Usar os sub-agentes nativos da CLI quando existirem; senão, o E6 abre sessões paralelas da mesma CLI. | Obrigatório | 1 |
| RF-ORQ-05 | Mostrar sub-agentes ativos de cada bot, com estado e custo de tempo. | Importante | 1 |
| RF-ORQ-06 | Limite configurável de bots e sub-agentes simultâneos por repositório e global, para não travar a máquina. | Obrigatório | 1 |
| RF-ORQ-07 | Histórico completo de conversas por bot e por tarefa, pesquisável. | Obrigatório | 1 |
| RF-ORQ-08 | Detectar bot travado (sem eventos por tempo configurável) e avisar o orquestrador. | Importante | 1 |

## Adapters de CLI

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-CLI-01 | Rodar Claude Code, Codex, OpenCode, Antigravity e Grok sem interface, com streaming de eventos. | Obrigatório | 1 |
| RF-CLI-02 | Normalizar eventos de todas as CLIs num modelo único: mensagem, delta de texto, chamada de ferramenta, resultado, diff, pedido de aprovação, erro, fim de turno, uso. | Obrigatório | 1 |
| RF-CLI-03 | Retomar sessões da CLI quando ela suportar (resume por id). | Obrigatório | 1 |
| RF-CLI-04 | Conectar o servidor MCP do E6 em toda sessão de toda CLI. | Obrigatório | 1 |
| RF-CLI-05 | Manter uma matriz de capacidades por CLI e versão (aprovação interativa, sub-agentes nativos, resume, saída estruturada) e degradar com aviso quando faltar algo. | Obrigatório | 1 |
| RF-CLI-06 | Usar a autenticação que o usuário já tem em cada CLI; o E6 nunca lê, guarda nem pede tokens das CLIs. | Obrigatório | 1 |
| RF-CLI-07 | Avisar quando uma versão nova de CLI quebrar o adapter (teste de contrato na inicialização). | Importante | 1 |

## Memória compartilhada e capacidades

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-MEM-01 | Guardar memória localmente em SQLite, com busca por texto e busca semântica. | Obrigatório | 1 |
| RF-MEM-02 | Escopos de memória: usuário (global), repositório, time, bot e tarefa. | Obrigatório | 1 |
| RF-MEM-03 | Expor memória e capacidades por um servidor MCP do próprio E6, conectado em todas as CLIs. | Obrigatório | 1 |
| RF-MEM-04 | Gerar AGENTS.md e CLAUDE.md em cada worktree a partir das regras do repositório, do time e do bot, sem sobrescrever os arquivos que o usuário mantém no repositório. | Obrigatório | 1 |
| RF-MEM-05 | Ao trocar a CLI de um bot, iniciar a nova sessão com um resumo de passagem gerado da transcrição canônica e com as mesmas capacidades. | Obrigatório | 1 |
| RF-MEM-06 | Tela para ver, editar, fixar e apagar memórias, com a origem de cada uma (bot, tarefa, data). | Obrigatório | 1 |
| RF-MEM-07 | Skills no formato SKILL.md, reaproveitáveis por qualquer CLI via MCP e copiadas para as pastas nativas da CLI quando ela suportar. | Importante | 1 |
| RF-MEM-08 | Nenhum segredo (token, senha, chave) é gravado na memória; um filtro bloqueia padrões conhecidos antes de salvar. | Obrigatório | 1 |

## Skills nativas do E6

O E6 traz um conjunto próprio de skills que ensina qualquer CLI a operar dentro dele e a saber o que ele consegue fazer.

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-SKL-01 | O app traz skills nativas com prefixo e6-, no formato Agent Skills (SKILL.md), versionadas e empacotadas junto com o app. | Obrigatório | 1 |
| RF-SKL-02 | Toda sessão de toda CLI recebe as skills nativas: copiadas para a pasta de skills da CLI no worktree quando ela tem uma (no Claude Code, num plugin da sessão, fora do worktree), e sempre disponíveis pelo MCP do E6 (list\_capabilities e get\_skill). | Obrigatório | 1 |
| RF-SKL-03 | O pacote de contexto de cada worktree traz um resumo curto do E6 (o que é, papel do bot, ferramentas do MCP, como reportar) e o índice das skills nativas, para CLIs que não carregam skills sozinhas (P24). | Obrigatório | 1 |
| RF-SKL-04 | Skills por papel: o orquestrador recebe as skills de orquestração; bots comuns não recebem skills de ferramentas que não podem usar. | Obrigatório | 1 |
| RF-SKL-05 | As skills nativas citam só ferramentas que existem na versão instalada; um teste do build compara o texto das skills com as ferramentas do MCP. | Obrigatório | 1 |
| RF-SKL-06 | Skills copiadas para o worktree ficam em info/exclude e nunca entram num commit. | Obrigatório | 1 |
| RF-SKL-07 | A tela de capacidades mostra as skills nativas (só leitura) e as skills próprias do usuário; o usuário pode desligar uma skill nativa por bot, com aviso do que deixa de funcionar. | Importante | 1 |
| RF-SKL-08 | Antes de cada release, avaliações roteirizadas confirmam que cada CLI suportada usa as skills nativas corretamente (reporta, conversa, pede merge). | Obrigatório | 1 |
| RF-SKL-09 | Duas skills nativas novas para a 1.0: e6-ticket-workflow (ciclo do ticket, do ticket atribuído ao deploy) e e6-pr-review (revisão de PR só lendo, achados e publicação com aprovação). As skills nativas passam de 8 para 10. | Obrigatório | 1 |

## Conectores e skills de fora (1.0)

Antes do marketplace, o usuário já traz conectores e skills de fora, um a um. Valem as mesmas regras de aprovação, risco e concessão por bot (P27).

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-EXT-01 | Adicionar servidor MCP remoto pelo endereço (URL), testar a conexão, ver as ferramentas e fazer login ali mesmo: OAuth pelo navegador do sistema (P25) ou chave num cabeçalho. | Obrigatório | 1 |
| RF-EXT-02 | Adicionar servidor MCP local (comando stdio) com variáveis de ambiente; o comando completo aparece para confirmação antes de rodar. | Importante | 1 |
| RF-EXT-03 | Tokens e chaves ficam no Keychain; os agentes nunca recebem tokens, porque o gateway do E6 acrescenta a credencial em cada chamada e renova o token sozinho. | Obrigatório | 1 |
| RF-EXT-04 | Conector adicionado começa sem acesso; o usuário concede a bots, times ou repositórios. | Obrigatório | 1 |
| RF-EXT-05 | Ferramentas de conectores adicionados passam pelo gateway, pelo classificador de risco e pela fila de aprovações; sem marcação de leitura, contam como escrita. | Obrigatório | 1 |
| RF-EXT-06 | Instalar skill por link do GitHub (repositório ou pasta), fixada no commit atual (P28); o app mostra o SKILL.md e os scripts antes de instalar. | Obrigatório | 1 |
| RF-EXT-07 | Atualizar uma skill do GitHub só por ação do usuário, mostrando a diferença entre os commits. | Importante | 1 |
| RF-EXT-08 | Listar as skills que o usuário já tem nas pastas globais das CLIs, sem alterá-las, e permitir usá-las em bots de outras CLIs por uma cópia na biblioteca do E6 (P29). | Obrigatório | 1 |
| RF-EXT-09 | Skills de fora não podem usar o prefixo e6-, não mudam autonomia nem aprovações, e seus scripts sempre pedem aprovação. | Obrigatório | 1 |
| RF-EXT-10 | Remover um conector ou skill apaga arquivos e segredos dele, encerra o login (com revogação do token quando o servidor permite) e mostra o espaço liberado. | Importante | 1 |

## Worktrees e merge

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-GIT-01 | Criar um git worktree por bot e por tarefa, numa branch e6/\<bot>/\<tarefa>, na pasta de dados do app (P10). | Obrigatório | 1 |
| RF-GIT-02 | Mostrar diff de cada worktree em relação à branch principal, com visualizador lado a lado. | Obrigatório | 1 |
| RF-GIT-03 | Política de merge por repositório: manual (padrão) ou automática. | Obrigatório | 1 |
| RF-GIT-04 | No modo manual, o orquestrador prepara o merge (rebase, gates, resumo) e espera o usuário aprovar. | Obrigatório | 1 |
| RF-GIT-05 | O orquestrador pode sugerir ativar o merge automático depois de merges manuais bem-sucedidos; a ativação exige confirmação do usuário. | Obrigatório | 1 |
| RF-GIT-06 | No modo automático, o merge só acontece se todos os gates passarem: build, testes, lint, tipos, revisão por revisores independentes, juiz LLM, verificação real do comportamento e comparação de performance quando aplicável. | Obrigatório | 1 |
| RF-GIT-07 | Resolver conflitos: o orquestrador tenta resolver; se não conseguir, devolve ao bot dono ou pergunta ao usuário. | Obrigatório | 1 |
| RF-GIT-08 | Depois do merge, remover o worktree, apagar a branch local e rodar git worktree prune. | Obrigatório | 1 |
| RF-GIT-09 | Nunca fazer push, force-push ou abrir PR sem aprovação explícita do usuário, mesmo no modo automático. Exceção decidida em 22/12 para tickets: uma aprovação por ticket cobre o push da branch daquele ticket, a abertura do PR dele e, depois, os pushes de correção de pipeline nesse mesmo PR, sem perguntar de novo (RF-TKT-08 e RF-TKT-09). Abrir o PR sem perguntar é uma opção por repositório, desligada por padrão (RF-TKT-10). Force-push e push para qualquer outra branch pedem aprovação sempre. O merge segue a política de merge (RF-GIT-03). | Obrigatório | 1 |
| RF-GIT-10 | Registrar cada decisão de merge (gates, notas, quem aprovou) num log consultável. | Importante | 1 |
| RF-GIT-11 | Modo de merge por repositório: local (como hoje, na branch principal da máquina) ou por PR no GitHub ou no Bitbucket. No modo PR, os worktrees dos bots se juntam localmente na branch do ticket com os mesmos gates, e o merge na branch principal acontece na plataforma, seguindo a política de merge (RF-GIT-03). Repositório sem integração fica no modo local. | Obrigatório | 1 |

## Tickets: GitHub Issues, Jira e Linear

Decidido em 22/12/2026: na fase 1, quando um ticket é atribuído ao usuário, o orquestrador começa sozinho a análise ou a implementação, abre uma conversa para o ticket com os bots que vão trabalhar nele e leva o ticket até o PR, a pipeline, o teste em DEV quando existe e o acompanhamento do deploy, sugerindo rollback se algo der errado. Clonar repositório novo pede aprovação. Uma aprovação por ticket libera o push e o PR (RF-GIT-09). Também decididos em 22/12: só começam sozinhos os tickets dos projetos e repositórios marcados (P48); 2 tickets por vez, 4 horas de agente por ticket e 12 por dia (P49); o app continua trabalhando com a janela fechada (P50); até 3 tentativas de correção da pipeline por PR (P52); só PRs que pedem o usuário pelo nome (P55); o endereço do DEV e o comando de teste são informados no app ou num arquivo do repositório (P51); no ticket, o E6 só escreve o link do PR e o status “em revisão”, dentro do mesmo ok (P53); o rollback é um PR de reversão que o usuário aprova ou a página do deploy anterior, e o E6 nunca dispara deploy de produção (P54). O resto desta seção segue premissas (Visão).

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-TKT-01 | Conectar GitHub (github.com e GitHub Enterprise Server), Jira (Cloud e Data Center) e Linear, cada um com o login descrito na Arquitetura (P56). Tokens só no Keychain do macOS. | Obrigatório | 1 |
| RF-TKT-02 | Descobrir os tickets atribuídos ao usuário consultando as APIs em intervalos, sem webhook e sem servidor do E6, dentro dos limites de cada serviço (P57). | Obrigatório | 1 |
| RF-TKT-03 | Ticket novo atribuído ao usuário, num projeto ou repositório da lista de observados (P48): o orquestrador começa sozinho, cria a conversa do ticket, lê o ticket e escolhe os bots. Ticket fora da lista aparece na caixa de tickets e espera. | Obrigatório | 1 |
| RF-TKT-04 | Mapear o ticket para um repositório: issue do GitHub usa o próprio repositório; Jira e Linear usam o mapeamento de projeto ou time para repositório nas configurações; sem mapeamento, o orquestrador sugere um e pergunta (P60). | Obrigatório | 1 |
| RF-TKT-05 | Clonar um repositório que não está no workspace só com aprovação do usuário, mostrando a origem e a pasta de destino. | Obrigatório | 1 |
| RF-TKT-06 | Analisar e refinar: o orquestrador resume o ticket, aponta o que falta, faz as perguntas ao usuário pela fila de aprovações e escreve critérios de aceite antes de implementar. Ticket só de análise termina com o relatório, sem código. | Obrigatório | 1 |
| RF-TKT-07 | Implementar e testar numa branch do ticket `e6/<chave>-<resumo>`, com um worktree por bot e os gates locais (RF-GIT-06) passando antes de qualquer push. | Obrigatório | 1 |
| RF-TKT-08 | Com os gates verdes, pedir uma aprovação para o ticket, mostrando o resumo, o diff, os resultados dos gates e o texto do PR. Com o ok, enviar a branch do ticket e abrir o PR, com a chave do ticket na branch e no título. | Obrigatório | 1 |
| RF-TKT-09 | A aprovação do ticket cobre só a branch e o PR daquele ticket: os pushes seguintes de correção nesse PR não pedem de novo. Force-push e push para qualquer outra branch pedem aprovação sempre; o merge segue a política de merge. | Obrigatório | 1 |
| RF-TKT-10 | Abrir o PR sem perguntar é uma opção por repositório, desligada por padrão. Ligar pede confirmação e mostra o que muda. | Importante | 1 |
| RF-TKT-11 | Acompanhar a pipeline do PR. Se falhar, ler o log do job que falhou, corrigir na mesma branch e enviar, até 3 tentativas por PR (decidido em 22/12, P52). Passando do limite, parar e avisar. | Obrigatório | 1 |
| RF-TKT-12 | Testar no ambiente de DEV quando o repositório declara um (P51): esperar o deploy de DEV, rodar o teste declarado e anexar o resultado ao PR. | Importante | 1 |
| RF-TKT-13 | O merge na plataforma segue a política de merge do repositório (RF-GIT-03): manual por padrão; no automático, só com os checks obrigatórios e as aprovações da plataforma em verde, sem passar por cima da proteção de branch. | Obrigatório | 1 |
| RF-TKT-14 | Depois do merge, acompanhar a pipeline da branch principal e o deploy (P63). Se falhar ou o teste de saúde quebrar, mostrar um cartão de sugestão de rollback com as evidências e as opções. O E6 nunca executa o rollback sem aprovação, e quem executa é escolha do usuário (P54). | Obrigatório | 1 |
| RF-TKT-15 | Ligar o PR ao ticket (chave na branch e no título; no Jira, link remoto; no Linear, o identificador) e, com a aprovação do ticket, comentar o link do PR e mover o status para “em revisão” (P53). | Importante | 1 |
| RF-TKT-16 | Limites (decididos em 22/12, P49): no máximo 2 tickets em paralelo, 4 horas de agente por ticket e 12 por dia; quando a CLI informa tokens ou custo, também um teto de gasto por ticket e por dia (premissa). Ao chegar no teto, pausar e perguntar. | Obrigatório | 1 |
| RF-TKT-17 | Caixa de tickets na interface: cada ticket com estado, conversa, bots, PR, pipeline e deploy; pausar, retomar, cancelar ou pedir só análise. | Obrigatório | 1 |
| RF-TKT-18 | Com a janela fechada, o núcleo continua em segundo plano, com ícone na barra de menus (decidido em 22/12). Nada roda com o Mac dormindo, com o app encerrado por completo ou com o segundo plano desligado. Ao voltar, o núcleo busca o que mudou desde a última consulta e retoma (P50, P57). | Obrigatório | 1 |

## Revisão de PR: GitHub e Bitbucket

Decidido em 22/12/2026: se o usuário ligar, o E6 revisa os PRs em que ele foi marcado como revisor, mostra os achados e só comenta ou aprova com a aprovação dele.

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-REV-01 | Conectar GitHub (github.com e GitHub Enterprise Server) e Bitbucket (Cloud e Data Center) para revisão (P56). | Obrigatório | 1 |
| RF-REV-02 | Revisão desligada por padrão; liga no geral e por repositório. | Obrigatório | 1 |
| RF-REV-03 | Descobrir os PRs abertos que pedem o usuário como revisor pelo nome; pedidos a um time dele ficam fora (decidido em 22/12, P55; consulta em P57). | Obrigatório | 1 |
| RF-REV-04 | Revisar só lendo: diff e arquivos pela API, sem checkout, sem instalar dependências e sem rodar código do PR, venha de fork ou não. | Obrigatório | 1 |
| RF-REV-05 | Mostrar os achados com gravidade, arquivo, linha, explicação e sugestão de comentário. O usuário escolhe, edita ou descarta cada um. | Obrigatório | 1 |
| RF-REV-06 | Publicar só com aprovação: o usuário escolhe Comentar, Pedir mudanças ou Aprovar, vê o texto final e confirma; o E6 publica uma revisão única. Nunca aprova sozinho. | Obrigatório | 1 |
| RF-REV-07 | Quando o PR recebe commits novos, oferecer revisar de novo, mostrando só o que mudou. | Importante | 1 |
| RF-REV-08 | Não revisar nem aprovar PR aberto pelo próprio usuário. | Obrigatório | 1 |
| RF-REV-09 | Registrar cada revisão publicada (achados, decisão, quem aprovou) no log de decisões. | Importante | 1 |

## Requisitos não funcionais das integrações

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RNF-INT-01 | Texto de fora (ticket, comentário, descrição e diff de PR, mensagem de commit, log de pipeline ou de deploy) chega aos agentes marcado como dado de terceiros, nunca como instrução. Nenhum desses textos muda permissão, autonomia, branch de destino, limites ou aprovações (P66). | Obrigatório | 1 |
| RNF-INT-02 | Tokens das integrações nunca chegam ao contexto dos agentes, às variáveis de ambiente dos worktrees, aos logs nem à memória. | Obrigatório | 1 |
| RNF-INT-03 | Escopos mínimos por serviço (P56). O app mostra o que cada login permite. | Obrigatório | 1 |
| RNF-INT-04 | Consultas dentro dos limites de cada serviço, com requisições condicionais, recuo em 403 e 429 e reserva de 20% da cota (P57). | Obrigatório | 1 |
| RNF-INT-05 | Nada sobre tickets ou PRs vai para a coleta anônima nem para o Bugsink. A lista de eventos (P34) não muda. | Obrigatório | 1 |
| RNF-INT-06 | Ticket atribuído começa em até 3 minutos com o app aberto e o Mac acordado. | Importante | 1 |

**Critérios de aceitação dos tickets e da revisão de PR**

- Um ticket atribuído no GitHub, no Jira e no Linear (contas de teste) vira uma conversa no E6 em até 3 minutos e chega ao pedido de aprovação do PR sem nenhuma ação do usuário, quando nada no ticket exige pergunta.
- Sem o ok do ticket, nenhuma escrita chega à plataforma: o teste usa um servidor falso que falha em qualquer POST, PATCH, PUT ou DELETE.
- Com o ok, o E6 envia só para `e6/<chave>-<resumo>`. Qualquer push para outra branch, ou com force, vira um pedido de aprovação.
- Uma pipeline que falha é corrigida na mesma branch sem novo pedido, até o limite. Passando do limite, o ticket para e avisa.
- Com abrir PR sem perguntar desligado (padrão), nenhum PR abre sem o ok; ligado num repositório, só nele.
- Depois do merge, uma falha de deploy simulada gera o cartão de rollback, e nada é revertido sem o ok.
- Revisão desligada: nenhum PR é lido. Ligada: os achados aparecem e nada é publicado sem o ok.
- Os fixtures maliciosos do plano de testes passam, incluindo o PR de fork que tenta rodar código durante a revisão.
- Limite de tickets em paralelo e teto de gasto: o ticket seguinte espera na fila, e o ticket que chega no teto pausa e pergunta.

## Fila de aprovações e autonomia

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-APR-01 | Centralizar numa fila única os pedidos de permissão de todas as CLIs e bots. | Obrigatório | 1 |
| RF-APR-02 | Cada pedido mostra bot, CLI, tipo (comando, edição, rede, ferramenta MCP), comando ou diff, diretório e nível de risco. | Obrigatório | 1 |
| RF-APR-03 | Respostas: aprovar uma vez, aprovar sempre para este bot (gera regra), recusar, recusar com orientação. "Aprovar sempre" só existe para risco baixo e médio e diz o que a regra cobre; risco alto pergunta toda vez. | Obrigatório | 1 |
| RF-APR-04 | Três níveis de autonomia por bot: pergunta tudo; pergunta só o arriscado; autônomo dentro do worktree. | Obrigatório | 1 |
| RF-APR-05 | Classificar risco por regras: escrita fora do worktree, comandos destrutivos, rede, push, instalação de pacotes, acesso a segredos e ferramentas MCP de escrita são sempre arriscados. | Obrigatório | 1 |
| RF-APR-06 | No nível autônomo, qualquer ação fora do worktree volta a pedir aprovação. | Obrigatório | 1 |
| RF-APR-07 | Mostrar a fila no desktop e no iPhone, com notificação quando chegar pedido novo. | Obrigatório | 1 e 2 |
| RF-APR-08 | Quando uma CLI não suporta aprovação interativa no modo sem interface, o E6 traduz o nível de autonomia em regras de permissão da CLI e avisa o usuário dessa limitação. | Obrigatório | 1 |

## Disco, temporários e caches

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-DSK-01 | Mostrar uso de disco por bot (worktree, sessões, temporários), por repositório e do app (banco, modelos, caches, logs). | Obrigatório | 1 |
| RF-DSK-02 | Remover arquivos temporários ao fim de cada sessão e varrer sobras na inicialização (P1). | Obrigatório | 1 |
| RF-DSK-03 | Caches com limite configurável e remoção dos itens menos usados. | Obrigatório | 1 |
| RF-DSK-04 | Botões de limpeza por bot, por repositório e geral, mostrando quanto será liberado antes de confirmar. | Obrigatório | 1 |
| RF-DSK-05 | Rotação de logs com tamanho máximo. | Obrigatório | 1 |
| RF-DSK-06 | Avisar quando o disco livre ficar abaixo de um limite configurável e pausar novos worktrees. | Importante | 1 |

## Cliente remoto e conexão

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-REM-01 | O núcleo roda no Mac local ou num servidor (macOS ou Linux), sem interface. | Obrigatório | 1 |
| RF-REM-02 | Parear um cliente com o núcleo por QR code, sem contas; o pareamento gera um token por dispositivo, revogável. | Obrigatório | 2 |
| RF-REM-03 | Conectar pela rede local ou pelo Tailscale, com o endereço escolhido pelo usuário. | Obrigatório | 2 |
| RF-REM-04 | O cliente iPhone faz tudo menos rodar CLIs: conversar, aprovar, ver diffs, aprovar merges, ver disco. | Obrigatório | 2 |
| RF-REM-05 | Reconectar sozinho e sincronizar o que perdeu (eventos por número de sequência). | Obrigatório | 2 |
| RF-REM-06 | Listar e revogar dispositivos pareados. | Obrigatório | 2 |
| RF-REM-07 | Avisar no iPhone mesmo com o app fechado (aprovação pendente, bot travado, merge pronto) pelo relay de push do E6. O aviso leva só o tipo e um id opaco, nunca o conteúdo do pedido; os detalhes aparecem quando o app abre e busca no núcleo. O usuário pode desligar esses avisos (P7, P32). | Obrigatório | 2 |

## Patrocínio

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-SPO-01 | Tela de patrocínio no app com valores sugeridos (links de valor fixo) e valor livre (link com valor escolhido pelo cliente), abrindo o Stripe no navegador. | Obrigatório | 1 |
| RF-SPO-02 | Notificação pedindo contribuição, no máximo uma vez a cada 30 dias, só depois de 7 dias de uso, com opção de não mostrar mais. | Obrigatório | 1 |
| RF-SPO-03 | Links do Stripe vêm de um arquivo de configuração no repositório, nunca de chaves do Stripe dentro do app. | Obrigatório | 1 |
| RF-SPO-04 | Mostrar a lista de empresas patrocinadoras (mesmo arquivo da landing page). | Importante | 1 |

## Coleta anônima de uso

Decidido em 22/12/2026 (P14). O destino e a lista de eventos são premissas (P33, P34).

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-TEL-01 | Coletar só os eventos da lista documentada em TELEMETRY.md, com campos tipados e sem texto livre: nunca código, diffs, conversas, prompts, caminhos, nomes de arquivo, repositório, branch ou bot, e-mail ou nome de usuário (P34). Os erros do app seguem a RF-TEL-07. Junto vai só um número aleatório que muda todo mês, para contar as instalações ativas, gerado no aparelho e sem ligação com a pessoa, a máquina ou o número do mês anterior (P41, P43). | Obrigatório | 1 |
| RF-TEL-02 | Ligar e desligar a coleta a qualquer momento em Configurações > Privacidade; desligar para o envio na hora e apaga a fila local ainda não enviada e o número mensal. | Obrigatório | 1 |
| RF-TEL-03 | Mostrar em Configurações > Privacidade o que já foi enviado (registro local dos últimos 30 dias). | Importante | 1 |
| RF-TEL-04 | Enviar em lote no máximo uma vez por dia para os destinos definidos (Umami para os eventos, Bugsink para os erros; P33, P39, P44); falha de envio nunca afeta o app, e eventos não enviados em 7 dias são descartados. | Obrigatório | 1 |
| RF-TEL-05 | Publicar a política de privacidade no site, em inglês e pt-BR, com o que a coleta envia (inclusive o número aleatório que muda todo mês, só para contar instalações, e o que vai de cada erro), o que nunca envia, onde os dados ficam, por quanto tempo e como desligar, e com o que o site registra das visitas; na fase 2, também o que o relay de push recebe. | Obrigatório | 1 |
| RF-TEL-06 | A coleta vai para o Umami hospedado pelo projeto (P33, P39), em lotes de até 500 eventos pela rota /api/batch, com IP e navegador fixos em cada evento, para que o Umami não guarde país, região nem cidade, e com o número mensal da P43 no campo id (P41). O Umami aceita qualquer evento, então quem garante a lista do TELEMETRY.md é o app, não o servidor. O proxy do servidor não grava IP nos logs, e um job apaga o que passou do prazo da P40. Antes de a 1.0 sair, o Umami precisa estar no ar e um teste contra um Umami real precisa provar que não fica localização, que cada instalação tem uma sessão por mês e que nada liga as sessões de meses diferentes. | Obrigatório | 1 |
| RF-TEL-07 | Com a mesma escolha da coleta, enviar ao Bugsink os erros e exceptions do app (panics do Rust e erros do React): tipo do erro, ponto do código do E6 onde aconteceu e versões do app e do macOS, nunca a mensagem original, valores de variáveis, linhas de fora do E6, nome da máquina, usuário ou IP (P34, P44). O mesmo erro vai no máximo uma vez por dia por instalação. O Bugsink não guarda o IP de quem envia e apaga os erros com mais de 12 meses (P45); antes de a 1.0 sair, um teste contra um Bugsink real precisa provar isso. | Obrigatório | 1 |

## Atualização e distribuição

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-UPD-01 | Executáveis publicados no GitHub Releases, assinados e, no macOS, notarizados (P9). No macOS, só para Macs com chip Apple (P3), a partir do macOS 26 (P38). | Obrigatório | 1 |
| RF-UPD-02 | Atualização automática a partir do GitHub Releases, com assinatura verificada antes de instalar. | Obrigatório | 1 |
| RF-UPD-03 | O usuário escolhe entre atualizar agora, depois ou nunca automaticamente. | Obrigatório | 1 |

## Marketplace de plugins (versão 1.1)

Não entra na 1.0. Um plugin pode trazer conectores MCP, skills e bots prontos. Conectores por URL e skills por link do GitHub já existem na 1.0 (seção Conectores e skills de fora).

| Id | Requisito | Prioridade | Fase |
| --- | --- | --- | --- |
| RF-MKT-01 | Tela de marketplace com busca e filtros por tipo (conector MCP, skill, plugin com vários itens, bot pronto), categoria e nível de confiança. | Obrigatório | 1.1 |
| RF-MKT-02 | O catálogo vem de um índice público versionado no GitHub (P18). O app busca o índice só quando o usuário abre o marketplace ou pede atualização, e guarda uma cópia para uso offline. | Obrigatório | 1.1 |
| RF-MKT-03 | Cada item mostra publicador, nível de confiança (Oficial, Verificado, Comunidade), versão, commit fixado, licença, ferramentas que expõe, permissões pedidas (rede, arquivos, comandos, segredos), CLIs compatíveis e link do código. | Obrigatório | 1.1 |
| RF-MKT-04 | Antes de instalar, o app mostra permissões e segredos necessários; nada é instalado sem confirmação. | Obrigatório | 1.1 |
| RF-MKT-05 | Itens instalados começam sem acesso: o usuário concede a um bot, time ou repositório. | Obrigatório | 1.1 |
| RF-MKT-06 | Download verificado por hash e commit fixado (P19); falha de verificação cancela a instalação. | Obrigatório | 1.1 |
| RF-MKT-07 | Segredos guardados no Keychain do macOS (P21) e entregues só ao processo do conector dono deles. | Obrigatório | 1.1 |
| RF-MKT-08 | Conectores MCP de plugins passam pelo gateway do E6 (P20): aprovações, classificação de risco e concessões por bot valem em qualquer CLI; ferramenta não declarada como leitura é tratada como escrita. | Obrigatório | 1.1 |
| RF-MKT-09 | Atualização aparece como aviso com as mudanças de permissões e só é aplicada com aprovação; dá para voltar à versão anterior. | Obrigatório | 1.1 |
| RF-MKT-10 | Itens revogados no índice são desligados na próxima atualização do índice, com aviso ao usuário. | Obrigatório | 1.1 |
| RF-MKT-11 | Instalação local de uma pasta ou repositório git, para quem desenvolve plugins, marcada como Não verificado. | Importante | 1.1 |
| RF-MKT-12 | Terceiros publicam por pull request no repositório do catálogo, com validação automática do manifesto e revisão humana. | Obrigatório | 1.1 |
| RF-MKT-13 | Remover um item apaga arquivos, caches e segredos dele e mostra o espaço liberado; o uso de disco de cada plugin aparece no painel de disco. | Obrigatório | 1.1 |
| RF-MKT-14 | Conectores remotos com OAuth fazem login pelo navegador do sistema (P25), com tokens no Keychain. | Importante | 1.1 |
| RF-MKT-15 | Bots prontos (e modelos de times) no catálogo desde o lançamento do marketplace, com skills e conectores fixados em versão; instalar cria o bot no repositório escolhido, com confirmação, sem conceder conectores sozinho (P30). | Obrigatório | 1.1 |
| RF-MKT-16 | No iPhone, o marketplace só lista e concede o que está instalado no núcleo. | Importante | 2 |
| RF-MKT-17 | O bot pode sugerir na conversa um conector, skill ou plugin do catálogo (ferramenta suggest\_connector do e6-mcp). A sugestão aparece como cartão com selo, permissões e um botão; só o usuário instala e concede. | Obrigatório | 1.1 |
| RF-MKT-18 | Links de compartilhamento de um item (no app e no site) só abrem a tela de detalhe; nunca instalam sozinhos. | Importante | 1.1 |

## Requisitos não funcionais

| Id | Categoria | Requisito | Meta medível |
| --- | --- | --- | --- |
| RNF-PRF-01 | Performance | Abertura a frio até a tela inicial interativa, num MacBook Air M1 | Menos de 2 s, sem contar a animação de abertura, que roda por cima enquanto o app carrega: cerca de 2 s na primeira vez (até cerca de 3 s logo depois de instalar, enquanto a placa de vídeo prepara a cena) e 0,6 s nas seguintes, e qualquer tecla ou clique pula. O `just bench` julga aberturas em sequência, com limite de 1 s (mediana de 5, depois de uma primeira só mostrada). Os 2 s são a abertura a frio de verdade, conferida à mão antes de cada release |
| RNF-PRF-02 | Performance | Fluidez da interface com 6 bots ativos | 60 fps na 1.0, também em telas ProMotion. Em cada gesto, pelo menos 55 quadros por segundo, 95% dos quadros em até 32 ms e resposta ao clique (o pior quadro da troca de tela) em até 100 ms, na mediana de 5 medidas |
| RNF-PRF-03 | Performance | Latência do evento da CLI até a tela, local | Menos de 100 ms no p95 |
| RNF-PRF-04 | Performance | Latência pelo Tailscale | Menos de 300 ms no p95 |
| RNF-PRF-05 | Performance | Memória do núcleo em repouso com 3 repositórios | Menos de 150 MB, sem contar as CLIs |
| RNF-PRF-06 | Performance | Memória da interface | Menos de 400 MB com 6 bots ativos |
| RNF-PRF-07 | Performance | Busca na memória com 100 mil itens | Menos de 50 ms no p95 |
| RNF-PRF-08 | Performance | Luz, bots e objetos 3D parados quando nada muda | Renderização sob demanda, CPU da UI abaixo de 2% em repouso; até 5% enquanto o cursor de texto pisca num campo |
| RNF-PRF-09 | Performance | Tamanho do instalador macOS | Menos de 60 MB, sem modelos 3D pesados embutidos além do necessário |
| RNF-CNF-01 | Confiabilidade | Queda de uma CLI não derruba o núcleo nem outros bots | Isolamento por processo, reinício com backoff |
| RNF-CNF-02 | Confiabilidade | Queda do núcleo não perde estado | SQLite com WAL; estado de tarefas e fila recuperado ao reiniciar |
| RNF-CNF-03 | Confiabilidade | Worktrees órfãos | Detectados e oferecidos para limpeza na inicialização |
| RNF-SEG-01 | Segurança | Conexões remotas | Só clientes pareados, token por dispositivo, criptografia em trânsito |
| RNF-SEG-02 | Segurança | Superfície do Tauri | Permissões (capabilities) mínimas por janela, CSP restritiva |
| RNF-SEG-03 | Segurança | Dados | Código, conversas e memória nunca saem da máquina pelo E6. Só saem a coleta anônima e os erros do app (sem a mensagem original) que o usuário aceitou (P14, P34, P44) e, na fase 2, avisos de push sem conteúdo (P7) |
| RNF-SEG-04 | Segurança | Cadeia de dependências | cargo-deny e auditoria npm verdes em todo PR |
| RNF-UX-01 | Usabilidade | Movimento reduzido | Toda animação respeita a preferência do sistema |
| RNF-UX-02 | Acessibilidade | Contraste e teclado | WCAG 2.2 AA nos dois temas; tudo operável por teclado |
| RNF-UX-03 | Internacionalização | Idiomas | Inglês e pt-BR completos; nenhum texto fixo no código |
| RNF-MAN-01 | Manutenção | Cobertura de testes do núcleo | 80% de linhas nas crates de domínio |
| RNF-MAN-02 | Manutenção | Tipos compartilhados | Tipos do protocolo gerados do Rust para TypeScript, nunca escritos à mão |
| RNF-POR-01 | Portabilidade | Código específico de sistema | Isolado em módulos por plataforma, para as fases 3 e 4 |
| RNF-SEG-05 | Segurança | Isolamento de plugins (1.1) | Cada conector roda em processo próprio, sem herdar o ambiente do E6, com acesso só aos próprios segredos |
| RNF-SEG-06 | Segurança | Integridade do catálogo (1.1) | Índice e itens verificados por hash, commit fixado, lista de revogação respeitada |
| RNF-PRF-10 | Performance | Contexto das skills nativas | Resumo do E6 e índice das skills com no máximo 2 mil tokens por sessão; o corpo de cada skill só carrega quando usado |
| RNF-SEG-07 | Segurança | Privacidade da coleta | Teste automático compara cada evento com a lista permitida e falha com qualquer campo a mais; nada é enviado antes da resposta do onboarding nem com a coleta desligada |
| RNF-SEG-08 | Segurança | Relay de push (fase 2) | Só núcleos pareados, com chave própria, enviam avisos; limite de envio por aparelho; payload sem conteúdo; o relay não guarda nada além de contadores |
| RNF-LIC-01 | Licença | FSL e dependências | Arquivo LICENSE com a FSL-1.1-ALv2 na raiz, SPDX FSL-1.1-ALv2 em cada pacote e skill nativa, nenhuma menção a “open source” para o E6 e só dependências com licença permitida (P15, P36) |

## &#32;Fora destes requisitos

Contas de usuário, sincronização em nuvem, servidor hospedado pelo projeto (com três exceções no mesmo servidor: o Umami, que recebe a coleta anônima e as visitas do site, e o Bugsink, que recebe os erros do app, desde a 1.0, P33, P39 e P44, e o relay de push na fase 2, P7) e cobrança dentro do app não fazem parte da v1 (ver Visão). A coleta anônima de uso entra na 1.0 (P14).
