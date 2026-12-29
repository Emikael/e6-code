# Decisões de design

Aprovado em 28/12/2026, com as mudanças da P0-3 aprovadas em 29/12/2026. Reúne as histórias P0-1, P0-2, P0-3, P0-5, P0-6, P0-7 e P0-8.

Este documento diz como o E6 Code se parece e se move. As capturas estão em [`screens/`](screens/). O protótipo que gerou tudo isto é descartável e fica fora do git: o app parte destes valores e das capturas, nunca do código dele.

- **Aparência, layout, bots e movimento:** vale este documento.
- **Comportamento, requisitos, arquitetura e segurança:** valem `AGENTS.md` e os outros documentos.
- **`docs/04-design-system.md`:** diz o que cada tela resolve, os textos obrigatórios, o orçamento de 3D e a acessibilidade, e aponta para cá na aparência. O plano inicial e o que mudou estão em [Diferenças em relação ao plano inicial](#diferenças-em-relação-ao-plano-inicial).

Na interface, o bot se chama **agente**. Aqui, "bot" é a figura e o personagem.

![Conversa no tema escuro](screens/conversation-dark.webp)

## Princípios

1. **Ordem de atenção:** conversa, depois código, depois PR, testes e terminal, depois o que espera decisão e, por último, os bots. Se algo de baixo chama mais atenção que algo de cima, o desenho está errado.
2. **Âmbar quer dizer "é a sua vez"** e nada mais. Verde e vermelho são só para diff, testes e resultado. As logos das CLIs são a única exceção. O âmbar também é raro: ele diz **onde** agir, não quantos nem quem. Se a mesma tela já mostra o pedido, o nome, o estado e a contagem ficam em cor neutra. Há duas exceções: "Esperando você", na barra lateral, é sempre âmbar, porque é o caminho para a fila em qualquer tela; e o bot que espera leva um ponto âmbar, para mostrar quem pediu.
3. **A luz é um momento, não um enfeite.** Ela existe na abertura do app e na fresta, enquanto a pessoa segura para aprovar. Durante o uso, o fundo é liso.
4. **Texto e código em superfície plana e opaca.** Vidro só em menus e na paleta.
5. **O movimento explica.** O que muda de lugar desliza. Nada aparece do nada, e parado nada se mexe.

## Layout

| Parte | Medida | O que tem |
| --- | --- | --- |
| Barra lateral | 268 px; some com ⌘B | Ícone, tema, configurações, busca, fila com a contagem, as áreas do app e os repositórios com as tarefas |
| Painel da esquerda | 47% do espaço; 38% em Configurações e Repositórios, onde a lista é curta; no mínimo 340 px | Conversa, fila ou lista |
| Fresta | 18 px | Divide os painéis, redimensiona e acende em âmbar enquanto a pessoa segura. Dois cliques voltam ao tamanho normal |
| Painel da direita | o resto; no mínimo 380 px; some com ⌥⌘B | A prova: Plano, Código, Testes, PR, Terminal e Ticket, em abas, ou o detalhe da lista. Checagens entra com o pedido de merge e vira Conflito enquanto houver um |
| Moldura da janela | 10 px | Espaço em cima, embaixo e à direita dos painéis |

- **Janela mínima:** 1100 × 700.
- **Cabeçalho do painel da direita:** aperta pelo espaço que sobra, não por uma largura fixa, porque os textos mudam com a tarefa e o idioma. Saem primeiro os traços dos testes, depois quantos rodam, e por fim o resultado vira um sinal: ponto verde ou quadrado vermelho. Se ainda faltar espaço, somem os números e, por último, o botão de ver lado a lado, que continua na tela cheia. Todas as abas ficam visíveis até na janela mínima, de 1100 × 700, e os botões da direita nunca saem da tela.
- **Largura de leitura:** o texto da conversa para em 760 px e fica no meio.
- **Ao abrir o app:** a fila "Esperando você". Ao voltar para o app já aberto, a última tarefa no ponto em que parou.
- **Conversa, decisão ou lista à esquerda, prova ou detalhe à direita**, em todas as telas. A fila ocupa o lugar da conversa e mostra à direita a prova do pedido escolhido.
- **Mensagens:** as da pessoa à direita, as dos bots à esquerda.
- **Diff:** unificado ao lado da conversa, com a lista de arquivos em cima. Em tela cheia, lado a lado, com a lista numa coluna à esquerda. A lista mostra o bot que mexeu em cada arquivo.
- **Um time ou um agente só:** a escolha é de cada repositório (RF-REP-01). Com um agente só, somem dali o time, os rostos e a autoria dos arquivos, sem deixar espaço vazio. Se todos os repositórios forem assim, a área Time passa a se chamar Agentes. O time fica guardado e volta igual.
- **Guardado por tarefa:** aba, rolagem, linha do diff e texto não enviado. A divisão dos painéis sobrevive a fechar o app, com um valor para a conversa e outro para as listas curtas.
- **Linha de código que não cabe** continua com dois caracteres a mais que o recuo dela, para não parecer uma linha nova.
- **Área de clique:** no mínimo 24 × 24 px, também nos botões só de ícone e nos links, mesmo quando o que se vê é menor. O botão de comentar o código só aparece na linha sob o ponteiro, e a área dele passa por cima das linhas vizinhas. Só as divisões entre os painéis são mais finas, com 10 e 18 px: elas têm a altura da janela inteira, e as setas do teclado fazem o mesmo.
- **Rodapé fixo:** o conteúdo some aos poucos nos 24 px acima dele, para mostrar que há mais.

### Barra lateral

- **Áreas:** Tickets e PRs, Time, Memória, Capacidades e Conversas, cada uma com um ícone de cor própria. A cor serve para achar, não para enfeitar. Um número neutro ao lado de Capacidades conta os conectores que esperam o login da pessoa: eles não estão na fila, então não usam âmbar.
- **Repositório:** um grupo com a letra e a cor dele, a contagem de pedidos e as tarefas dentro. A tarefa aberta mostra os bots e o estado de cada um em texto; as outras mostram até três rostos.
- **Ao abrir o app,** só o repositório em uso vem aberto. A contagem é âmbar no repositório fechado, porque é a única pista do que há dentro, e neutra no aberto, porque a tarefa já mostra que é a sua vez.
- **Ordem das tarefas:** primeiro o que espera a pessoa. As concluídas ficam recolhidas.
- **Anel da tarefa:** etapas prontas entre Plano, Código, Testes, PR e Pipeline.

### Fila

- Cinco grupos, nesta ordem: produção, comandos arriscados, edições e ferramentas, perguntas e decisões, prontos para o seu ok. Grupo vazio não aparece. Cada linha mostra o repositório, o risco em barras neutras e há quanto tempo espera. Seis pedidos cabem sem rolar em 1440 × 900, quando não há aviso no pé.
- O pedido aberto na fila é o mesmo cartão da conversa, com um texto mais curto: o que está escrito na linha ou aparece no painel da direita não se repete. "Abrir a conversa" fica junto das respostas. Responder num lugar resolve no outro.
- **Pedido novo:** "1 novo" aparece no cabeçalho da fila e leva até ele.
- **Depois:** tira o pedido da contagem e o leva para o fim. Ele volta sozinho quando há novidade.
- **Avisos do sistema** (bot travado, CLI que mudou, pouco disco, cópias que sobraram) ficam no pé da fila, com a ação que resolve, e não contam como pedido.

### Pedido

- Mostra bot, CLI, o que será feito, tipo, onde roda, risco com o motivo e o que acontece ao aprovar e ao recusar. O lugar se chama "Cópia" quando é a cópia de trabalho do agente, e "Pasta" quando é outra.
- **Alcance:** risco alto diz "Só desta vez" e pede ok sempre. "Sempre aprovar" só aparece em risco baixo ou médio e diz o que a regra cobre (RF-APR-03). Marcada, o botão muda para "Segure para aprovar sempre".
- **Edição e ferramenta (RF-APR-02):** o mesmo cartão, com um diff curto, ou com o conector, a ferramenta e os dados em palavras simples. Escrever fora da cópia de trabalho ou em outro serviço é risco alto.
- **Pedido refeito:** depois de uma orientação, volta com a recusa anterior e a diferença entre o comando antigo e o novo, e espera outra aprovação.
- **Perguntas com opções:** todas com o mesmo peso. O app só marca uma sugestão no conflito de merge e no rollback, com o motivo, e no resultado da revisão de PR, com a palavra "sugerido".
- **Próximo pedido:** uma linha acima do campo de mensagem leva ao seguinte sem passar pela fila. Termina os da tarefa antes de ir para outra.
- **Um gesto nunca responde dois pedidos:** Enter ou clique repetido em menos de 400 ms não alcança o próximo, e um pedido novo não empurra o botão que está sob o ponteiro.
- Na conversa, o foco vai para o campo de mensagem, para que digitar não responda um pedido sem querer. Na fila, vai para a resposta.

### Outras peças

- **Nome no código:** o bot que trabalha num arquivo aparece no fim da linha em que está, sem cobrir código.
- **Cabeçalho da tarefa:** três bots, os mais urgentes primeiro, e "+N".
- **Logo da CLI** ao lado do nome do bot, nas cores oficiais. O nome aparece ao parar o mouse e é lido pelo leitor de tela.
- **Conteúdo de fora:** texto de ticket, comentário ou PR de outra pessoa fica num bloco violeta, com ícone próprio. Nenhum outro bloco de texto usa fundo violeta.

## Telas

As regras valem para todas. As capturas de cada tela estão em [Capturas](#capturas).

### Regras comuns

- **Desfazer.** O que é reversível acontece na hora e mostra "Desfazer" por 6 s, também com ⌘Z. Apagar uma memória entra aqui: ela fica 30 dias em Apagadas.
- **Segurar.** Pede o gesto o que não volta, em dois grupos, descritos em [Segurar](#segurar): o que um agente pediu, e o que a pessoa apaga, remove ou libera.
- **Um clique, sem desfazer.** "Abrir PR" e "Publicar" saem do computador com um clique, porque o texto inteiro está à vista. O botão mostra que está em andamento.
- **Nenhum estado parado** sem o motivo e o próximo passo.
- **Erro no lugar onde aconteceu.** Uma CLI que para vira um aviso no fim da conversa, com o que parou, o que está salvo e o botão que resolve. A conversa, a fila e o campo de mensagem seguem funcionando, e os pedidos dos outros agentes ainda podem ser respondidos.
- **Pedido de um agente cuja CLI fechou.** Continua na fila e na conversa, com tudo o que ajuda a decidir, mas sem os botões de resposta: ela não chegaria a ninguém. No lugar, uma frase diz o motivo e um botão abre a CLI de novo. As respostas voltam em seguida, no mesmo pedido. Ele continua na contagem, porque só a pessoa pode abrir a CLI, mas a barra lateral aponta primeiro o que já dá para responder.
- **Procurar e filtrar:** abas em cima, se houver, depois o campo de busca e, por último, os filtros: ao lado do campo, se couberem, ou na linha de baixo. O campo e o botão de limpar são os mesmos em todas as telas, e o nome de um filtro nunca sai cortado: com quatro, são dois por linha até caberem lado a lado.
- **Gravidade e risco têm desenhos diferentes:** risco é em barras. A gravidade de um comentário é uma seta para cima, um traço ou uma seta para baixo: alta, média ou baixa.
- **Verde só com prova:** um teste ou um resultado.
- **Lista é uma parada só do Tab.** Setas andam, Enter entra, Esc volta.
- **O texto da pessoa** nunca some ao sair da tela e nunca é traduzido.
- **Sem login no serviço,** o pedido diz o que falta e leva até lá, em vez de oferecer um botão que não funciona. Depois do login, um botão volta ao pedido.
- **O bot que tem uma pergunta aberta** aparece como "esperando você" em todas as telas, mesmo que siga trabalhando em outra tarefa.

### Dia a dia

- **Primeiro uso:** seis passos na mesma moldura do app: idioma e tema, CLIs, repositórios, time, dados de uso e pronto. O time vem montado e resumido, com a CLI e o modelo de cada agente: dá para continuar sem decidir nada. Um clique abre só aquele agente, e "Personalizar" mostra os controles do time todo. Idioma e tema começam iguais aos do Mac. "Pular" leva ao app e deixa a coleta desligada, porque a pergunta não foi respondida (RF-ONB-08).
- **Nova tarefa:** um painel só, com três ideias para começar. A ideia escolhida vai para o campo, sem ser enviada. O painel da direita aparece com a primeira mensagem, ou ao abrir o terminal.
- **Repositório:** a pessoa escolhe uma ou várias pastas do Mac. Pasta sem git é dita na hora. O que não pôde ser lido aparece como "Não verificado".
- **Plano da tarefa:** lista com estado, dono e dependências, na aba Plano. Não é um quadro de colunas.
- **Mensagens ricas:** imagens, diagramas, tabelas, código, listas de tarefas, opções clicáveis e anexos de até 10 MB. O anexo grande demais aparece, diz o motivo e não vai junto. Se o modelo não lê imagens, o aviso vem antes do envio.
- **PR de tarefa sem ticket:** com teste falhando ou pedido em aberto, o botão vira "Abrir como rascunho". Rascunho não chama revisores e nunca entra sozinho.
- **Merge:** o pedido só nasce depois que a pipeline passa, com as notas do juiz ao lado do nome de cada critério. Conflito só chega à pessoa quando a regra é dela, com as duas versões, uma embaixo da outra, e o "Como fica" antes do ok.
- **Registro de merges:** no detalhe do repositório, com checagens, notas, quem aprovou e o commit. O que foi barrado também aparece.
- **Comentário no código:** pode ser guardado e enviado com outros, para o bot não parar a cada um.
- **Busca:** ⌘K procura comandos, tarefas, agentes, ajustes e conversas. Com o campo vazio, a primeira opção nunca decide um pedido.

### Agentes e ajustes

- **CLI, modelo e esforço** se escolhem juntos, na mesma janela, em todo lugar onde se escolhe a CLI (RF-BOT-01). Ela tem 680 px de largura, e as listas, 420 px de altura. Os níveis de esforço mudam com o modelo, e a lista vem da CLI.
- **Editor de agente:** é um rascunho até "Salvar". Sair no meio guarda o rascunho.
- **Autonomia:** "Pergunta tudo", "Pergunta só o arriscado" e "Autônomo na cópia dele". Numa CLI que não espera resposta no meio de um comando, os dois primeiros viram "Só lê" e "Bloqueia o arriscado", e a tela diz por quê (RF-APR-08).
- **Criar:** 9 modelos, do zero, ou pedir a uma CLI que escreva o agente. No repositório com um agente só, criar o segundo liga o time ali.
- **Sugestão de outro agente:** um cartão neutro na conversa, fora da fila, porque nada para se a pessoa ignorar.
- **Memória:** grupos que abrem e fecham, busca, filtros e a origem de cada item. A memória fixada aparece só em Fixadas, com o lugar dela escrito embaixo. Segredo é barrado.
- **Conectores e skills:** entram sem acesso para ninguém. O conteúdo dos scripts aparece antes de instalar. "Todo o time, e quem entrar depois" é uma escolha própria; marcar um por um vale só para aqueles.
- **Disco:** a barra tem uma legenda, com o nome e o tamanho de cada parte. "Liberar" apaga só temporários. A limpeza geral usa caixas de marcar e pede para segurar.
- **Patrocínio:** uma faixa no pé da fila, no máximo uma vez a cada 30 dias, só depois de 7 dias de uso, com "Não mostrar mais" (RF-SPO-02).

### Tickets e revisão de PR

- **Etapas do ticket:** Análise, Código, PR, Pipeline, DEV, Merge e Deploy, numa barra curta. Etapa que o repositório não tem não aparece.
- **O ok do ticket** é dado só no pedido, que nasce com os testes verdes e mostra tudo o que ele vale (RF-TKT-08). O botão é "Abrir PR". A aba PR leva até ele.
- **Ticket suspeito:** nada começa até a pessoa ler o trecho marcado e escolher.
- **Depois do merge,** o ticket fica "Em revisão" no serviço. Fechar é da pessoa.
- **Rollback:** as opções ficam em lista, uma por linha, com o efeito de cada uma. A primeira sugestão é voltar ao deploy anterior.
- **Revisão de PR:** comentários presos às linhas, com gravidade que só a pessoa vê. A caixa de publicar fica fixa embaixo, e o texto final aparece sempre antes. Nada muda enquanto ela é enviada.
- **Segundo plano:** ligado por padrão. Sem ele, fechar a janela pararia os tickets sem a pessoa perceber.
- **Barra de menus:** o número é o da fila inteira. Até seis pedidos, o menu mostra todos; com mais, mostra cinco e "Ver os outros N". Produção vem primeiro. O que ficou para depois não conta, e sem pedidos o número some.

### Palavras

Uma coisa tem um nome só, em todas as telas.

| Usar | Quando | Em inglês |
| --- | --- | --- |
| Juntar | A ação, em botões e perguntas: "Segure para juntar na main" | Merge |
| Merge | A etapa e o registro: "Registro de merges" | Merge |
| Cópia de trabalho | A pasta em que o agente trabalha (worktree). "Cópia", depois da primeira vez | Working copy |
| Agente | O bot, na interface | Agent |
| Trabalhando | O agente em ação, no estado dele e nas contagens: "2 de 6 trabalhando" | Working |
| Pedido | O que espera uma resposta da pessoa | Request |

## Cores

Em OKLCH. O tema claro foi desenhado à parte, não invertido.

**Fundo e abertura**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `env` | `0.13 0.02 252` | `0.895 0.022 238` | Fundo da janela |
| `group` | `0.178 0.016 245` | `0.952 0.012 238` | Grupo sobre o fundo da janela, como um repositório |
| `group-line` | `0.245 0.018 245` | `0.87 0.016 238` | Divisória dentro do grupo |
| `space` | `0.155 0.035 268` | igual | Espaço da abertura e do ícone |
| `eye` | `0.994 0.006 95` | igual | Olhos do ícone |
| `light-mid` | `0.62 0.115 238` | `0.755 0.136 230` | Trecho achado na busca, a 34% |
| `light-line` | `0.84 0.09 220` | `0.62 0.14 235` | Traço que corre nos desenhos do primeiro uso |

**Superfícies**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `talk` | `0.205 0.012 240` | `0.992 0.003 235` | Painel da conversa |
| `talk-raised` | `0.255 0.014 240` | `0.958 0.009 235` | Pedido, tarefa escolhida e botão desativado fora do pedido |
| `talk-hover` | `0.295 0.015 240` | `0.918 0.013 235` | Mensagem da pessoa e item sob o mouse |
| `talk-picked` | `0.31 0.017 240` | `0.91 0.014 235` | Item aberto numa lista da esquerda |
| `proof` | `0.168 0.012 240` | `0.975 0.005 235` | Painel da direita, comandos e campo de mensagem |
| `proof-raised` | `0.225 0.014 240` | `0.932 0.011 235` | Comentário e campo no painel da direita |
| `proof-hover` | `0.2 0.013 240` | `0.953 0.008 235` | Item sob o mouse no painel da direita |
| `proof-picked` | `0.265 0.016 240` | `0.917 0.014 235` | Arquivo aberto |
| `line` | `0.29 0.014 240` | `0.86 0.014 235` | Linhas finas e rolagem |
| `rim` | `1 0 0 / 0.09` | `1 0 0 / 0.9` | Borda dos painéis |
| `sheet` | `0.27 0.014 240 / 0.94` | `0.985 0.004 235 / 0.95` | Menus e paleta |

**Controles**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `ctl` | `0.325 0.014 240` | `0.89 0.013 235` | Botão |
| `ctl-hover` | `0.37 0.015 240` | `0.86 0.015 235` | Botão sob o mouse |
| `ctl-press` | `0.29 0.014 240` | `0.83 0.017 235` | Botão apertado |
| `main-hover` | `0.88 0.01 232` | `0.31 0.022 245` | Botão principal sob o mouse |
| `main-press` | `0.79 0.012 235` | `0.39 0.022 245` | Botão principal apertado |
| `field` | `0.2 0.016 245` | `0.955 0.012 235` | Busca e caixa de marcar |
| `ring-off` | `0.42 0.014 240` | `0.76 0.016 235` | Parte vazia do anel e das barras de risco |
| `switch-off` | `0.54 0.014 240` | `0.63 0.018 235` | Interruptor desligado |
| `knob` | `0.95 0.006 230` | `1 0 0` | Bolinha do interruptor |

**Texto**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `ink` | `0.95 0.006 230` | `0.23 0.022 245` | Principal |
| `ink-2` | `0.79 0.012 235` | `0.39 0.022 245` | Secundário |
| `ink-3` | `0.67 0.016 238` | `0.48 0.024 245` | Detalhes, horas e atalhos. No item aberto de uma lista, sobre `talk-picked`, eles passam para `ink-2` |

**Sua vez**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `turn` | `0.84 0.165 77` | `0.485 0.12 52` | Texto em âmbar |
| `turn-fill` | `0.84 0.165 77` | `0.79 0.165 70` | Botão preenchido e etapa do ticket que espera |
| `turn-dot` | `0.84 0.165 77` | `0.6 0.15 58` | Ponto no bot que espera. No claro é mais escuro, para ter contraste de 3 ou mais com o fundo |
| `turn-glow` | `0.62 0.15 62` | `0.82 0.15 72` | Âmbar no ar, na fresta |
| `turn-hot` | `0.96 0.075 92` | `0.9 0.12 88` | Fio da fresta |
| `turn-dim` | `0.335 0.048 74` | `0.91 0.06 80` | Segure para aprovar, em repouso, e fundo da contagem |
| `hold-ink` | `0.86 0.15 80` | `0.34 0.075 52` | Texto do Segure para aprovar, e da resposta em âmbar sob o mouse ou apertada |
| `hold-edge` | `0.96 0.075 92` | `0.6 0.15 58` | Fio na frente do preenchimento do Segure para aprovar |
| `turn-ink` | `0.21 0.045 70` | igual | Texto sobre o âmbar cheio |

**Resultado**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `good` | `0.79 0.15 155` | `0.49 0.125 155` | Passou e linha nova |
| `good-bg` | `0.248 0.036 165` | `0.945 0.045 158` | Fundo da linha nova |
| `bad` | `0.73 0.16 22` | `0.52 0.185 25` | Falhou e linha removida |
| `bad-bg` | `0.236 0.034 16` | `0.95 0.028 20` | Fundo da linha removida |

**Código**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `code` | `0.9 0.008 230` | `0.27 0.02 245` | Texto |
| `code-key` | `0.77 0.105 252` | `0.47 0.15 258` | Palavra-chave |
| `code-type` | `0.85 0.07 208` | `0.46 0.085 215` | Tipo |
| `code-text` | `0.82 0.065 300` | `0.48 0.135 305` | Texto entre aspas |
| `code-note` | `0.66 0.018 238` | `0.5 0.022 245` | Comentário |
| `flag-ink` | `0.2 0.03 250` | igual | Nome do bot na linha |

**Conteúdo de fora e serviços**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `outside` | `0.79 0.1 293` | `0.47 0.15 293` | Ícone e título do que outra pessoa escreveu |
| `outside-bg` | `0.225 0.032 290` | `0.965 0.018 293` | Fundo desse bloco |
| `atlassian` | `0.64 0.19 258` | `0.55 0.21 261` | Marca do Jira e do Bitbucket |
| `linear` | `0.65 0.14 277` | `0.54 0.16 277` | Marca do Linear |

**Repositórios**

Uma cor para cada um, na ordem em que entraram, só no quadrado com a letra. Nenhuma é âmbar, verde ou vermelha. Do sétimo em diante, as cores se repetem. As cinco primeiras servem também aos ícones das áreas: Time, Memória, Capacidades, Tickets e PRs, e Conversas.

| Token | Escuro | Claro |
| --- | --- | --- |
| `repo-1` | `0.74 0.13 252` | `0.52 0.16 256` |
| `repo-2` | `0.77 0.13 342` | `0.55 0.17 345` |
| `repo-3` | `0.8 0.1 205` | `0.52 0.09 212` |
| `repo-4` | `0.72 0.14 295` | `0.51 0.18 293` |
| `repo-5` | `0.83 0.045 240` | `0.47 0.045 245` |
| `repo-6` | `0.76 0.13 318` | `0.53 0.17 320` |
| `repo-ink` | `0.17 0.03 255` | `1 0 0` |

### Bots

Luminosidade, croma e matiz. Os matizes são frios ou rosados, para não invadir âmbar, verde e vermelho.

| Bot | Escuro | Claro |
| --- | --- | --- |
| Orquestrador | `0.93 0.015 230` | `0.52 0.035 245` |
| Arquiteto | `0.78 0.1 258` | `0.66 0.14 260` |
| Backend | `0.8 0.105 226` | `0.7 0.125 228` |
| Frontend | `0.82 0.09 335` | `0.7 0.14 340` |
| QA | `0.8 0.09 298` | `0.66 0.14 300` |
| Segurança | `0.83 0.035 225` | `0.64 0.05 225` |
| Design | `0.81 0.1 316` | `0.67 0.15 318` |
| DevOps | `0.75 0.115 278` | `0.6 0.15 280` |
| Documentação | `0.87 0.065 206` | `0.72 0.09 208` |
| Agente único | `0.86 0.05 235` | `0.6 0.09 240` |
| Losango | `0.84 0.075 350` | `0.7 0.12 352` |
| Cogumelo | `0.86 0.05 285` | `0.66 0.09 288` |
| Arco | `0.89 0.035 215` | `0.62 0.05 218` |
| Folha | `0.79 0.085 243` | `0.64 0.12 245` |
| Concluído | `0.79 0.15 155` | `0.7 0.16 155` |
| Erro | `0.73 0.16 22` | `0.66 0.19 24` |

Ocioso usa a cor do papel com luminosidade 0,46 no escuro e 0,8 no claro, e 60% do croma. Esperando você usa a cor do papel, com o ponto em `turn-dot`.

## Luz

- **Na abertura:** a galáxia do ícone, em 3D. Está em [Abertura do app](#abertura-do-app).
- **Na fresta:** enquanto a pessoa segura para aprovar, um fio âmbar de 2 px nasce ao lado do pedido, com 6 px de luz em volta, e cresce até o fim. Ao soltar, apaga. Parado, não aparece.
- **Durante o uso:** nenhuma luz de ambiente. O raio que cortava a lateral saiu, porque competia com a conversa.

## Tipografia

| Uso | Fonte | Tamanho e linha |
| --- | --- | --- |
| Título do painel | Instrument Sans 600 | 16 px |
| Corpo | Instrument Sans 400 | 14/21 px |
| Navegação e botões | Instrument Sans 400 a 600 | 13/20 px |
| Detalhes, horas e atalhos | Instrument Sans 400 | 12 px, o mínimo |
| Código | Commit Mono 400 | 13/20 px |

Exceções: nome do app 15 px, busca da paleta 17 px, título do PR aberto e do ticket 18/26 px, letra dentro do quadrado do repositório 10 a 16 px. As duas fontes têm licença OFL 1.1.

## Espaços, raios e controles

- **Espaço interno dos painéis:** 20 px. Cabeçalho com 52 px de altura. Entre mensagens, 18 px.
- **Raios:** painel 14, cartão e campo 10, controle 8, menu 16, paleta 22.
- **Botões:** lisos, de cor chapada, sem relevo, brilho ou sombra. 30 px de altura; 32 px nas respostas em âmbar; 38 px no "Segure para aprovar".
- **Botão principal:** fundo na cor do texto e texto na cor do painel. Não há cor de marca nos controles.
- **Foco:** anel de 2 px na cor do texto, com 72% de opacidade. O campo de mensagem usa um contorno em `ink-3`, e o seletor de tema usa 50% de opacidade.
- **Bots:** 18 a 22 px nas listas e no cabeçalho, 28 px na conversa, 44 px na sugestão de um agente novo.
- **Quadrado colorido** da área ou do repositório: 24 px, 28 px no cabeçalho do grupo e 34 px no detalhe.
- **Vidro:** desfoque de 24 px em menus e 30 px na paleta, com saturação de 1,5.

## Botões

![Botões e estados no tema escuro](screens/buttons-dark.webp)

| Tipo | Quando usar |
| --- | --- |
| Principal | Um por tela, como "Abrir PR" na aba PR |
| Comum | Todo o resto, também recusar |
| Sua vez | A resposta que um pedido espera, como "Abrir PR" no pedido do ticket. Só o texto é âmbar |
| Ícone | Ação repetida e conhecida, sempre com nome para o leitor de tela |
| Enviar | No campo de mensagem |
| Texto | Leva a outro lugar. Não decide nada |
| Caixa e interruptor | Ligam ou desligam uma opção |
| Escolha em linha | Uma entre poucas opções, como o filtro do terminal |
| Segure para aprovar | Todo comando e toda ferramenta que um agente pediu, a edição de risco médio ou alto, e o merge |
| Segure para apagar | O que a pessoa começou e não dá para desfazer, como limpar o disco, e ligar uma permissão que dispensa o ok |

| Estado | O que muda |
| --- | --- |
| Mouse em cima | A cor de fundo, em 120 ms. No botão de texto, a cor do texto. No Segure para aprovar, `turn-dim` com 12% de `turn-fill` |
| Apertado | A cor de fundo, na hora, sem transição |
| Foco | O anel de 2 px, só pelo teclado |
| Desativado | Fundo `talk-raised` e texto `ink-3`, que continua legível. Dentro de um pedido, que já tem esse fundo, usa metade da cor do botão. A caixa de marcar fica com 50% de opacidade, e o botão só de ícone, com 40% |
| Em andamento | Um anel girando e o verbo no gerúndio, como "Publicando" |

- **Em andamento** aparece no que sai do computador: push, PR e revisão. O botão mantém a largura e o foco e ignora outro clique. Quando termina, o foco só anda se a pessoa ainda estiver no pedido.
- **Falha:** o botão volta com "Tentar de novo", e o motivo aparece ao lado.
- **Copiar:** o ícone vira um check por um instante.

### Segurar

Os dois controles pedem 600 ms, com o mouse, Espaço ou Enter. O preenchimento avança da esquerda para a direita. No de aprovar, um fio marca a frente, e a luz da fresta cresce junto.

- **Aprovar, em âmbar:** todo comando e toda ferramenta que um agente pede, a edição de risco médio ou alto, e o merge ("Segure para juntar na main"). A edição de risco baixo é um clique em "Aprovar".
- **Apagar, em cor neutra:** apagar de vez uma memória ou as cópias que sobraram, liberar disco além dos temporários, remover conector, skill, agente ou repositório, descartar uma cópia, cancelar um ticket e desconectar um serviço. O primeiro clique, como em "Cancelar" no ticket, só abre esse passo, que diz o que se perde. "Segure para ligar" usa a mesma peça, para a permissão que dispensa o ok.
- **Sem estado desativado:** quando falta algo, como o login ou a mensagem do commit, o pedido diz o que falta no lugar do botão.
- **Soltar antes,** ou acionar pelo leitor de tela, mostra "aprove sem segurar" ou "apague sem segurar". Em risco alto, esse caminho pergunta mais uma vez: "Aprovar mesmo assim?".
- **Cancela:** apertar outra tecla ou trocar de janela no meio.
- **Quem demora a soltar a tecla** não aciona o próximo pedido.
- **Apagar não usa âmbar,** porque ninguém espera por aquilo. Usa as cores dos botões comum e principal.
- **Movimento reduzido:** a barra anda em quatro passos e só termina na hora da aprovação.
- **Mac lento:** vale a hora do gesto, não a hora em que o app o ouviu. Soltar cedo nunca aprova nem apaga, mesmo que a tela tenha travado.

## Movimento

| Nome | Tempo | Uso |
| --- | --- | --- |
| `fast` | 120 ms | Cor de controles, menus e paleta |
| `slide` | 160 ms | Aba escolhida |
| `panel` | 240 ms | Cartão que muda de lugar, mensagem nova |
| `rare` | 480 ms | Troca de tema |
| `hold` | 600 ms | Segurar para aprovar ou apagar; 180 ms para voltar quando solta antes |

- **Curva:** `cubic-bezier(0.2, 0.8, 0.2, 1)`.
- **A troca de tela** é na hora, sem fundir a tela antiga com a nova.
- **O pedido** sai da conversa ou da fila e desliza até virar a linha resolvida, sem sumir e reaparecer.
- **O tema novo** abre em círculo, a partir do botão de tema.
- **Descanso:** depois de 30 s sem mouse nem teclado, os bots param, e nada mais se mexe (RNF-PRF-08). O primeiro toque devolve o movimento: os bots voltam um a um, em até 2,4 s. A exceção é o cursor de texto, que o WebKit continua piscando quando um campo tem o foco.
- **Movimento reduzido:** as trocas são na hora, e o que é contínuo para. "Segure para aprovar" continua funcionando.

### Abertura do app

![Abertura no tema escuro, em nove momentos](screens/opening-dark.webp)

O ícone é a **Horizonte**: uma galáxia azul em espiral que forma um 6, com um centro escuro, um anel dourado e dois olhos. A abertura e o ícone saem do mesmo desenho.

**Primeira vez, 2 s.** Na imagem, os momentos 0,15, 0,5, 0,9, 1,25, 1,6 e 1,9 s:

| Tempo | O que acontece |
| --- | --- |
| 0 a 1.220 ms | A câmera começa dentro da galáxia. O braço de luz entra, se enrola e vira o 6, enquanto a vista recua até caber na placa do ícone |
| 560 a 1.050 ms | O centro acende e escurece, com o anel dourado em volta |
| 1.170 a 1.470 ms | Os olhos abrem e piscam uma vez |
| 1.520 a 1.890 ms | O ícone voa até o lugar dele na barra lateral |
| 1.560 a 1.980 ms | O app, já montado, aparece por baixo |

**Todo dia, 0,6 s.** Na imagem, os momentos 0,06, 0,25 e 0,45 s. O ícone pronto chega, abre os olhos e vai para o lugar. É imagem, sem 3D. Serve também de reserva quando a máquina não desenha a galáxia.

- **Não atrasa nada:** o app carrega por baixo.
- **Pular:** qualquer tecla ou clique termina na hora. Essa tecla só pula, e quem chega digitando não responde um pedido que ainda não viu. Atalhos com ⌘, ⌃ ou ⌥ encerram a abertura e já valem.
- **No fim,** o foco vai para a resposta do primeiro pedido.
- **Desligar:** em Configurações > Geral.
- **Movimento reduzido:** não há abertura.
- **Como é feita:** WebGL2 sem biblioteca, fora da linha principal, com quatro níveis de qualidade. Dois quadros atrasados seguidos descem um nível.

## Bots

![Papéis e estados](screens/bots-dark.webp)

Figuras de feltro com olhos. A silhueta e a cor dizem o papel, e os olhos e o gesto dizem o estado. Quem espera a pessoa ganha um ponto âmbar. Só o erro e o concluído trocam a cor do corpo; o ocioso apenas a apaga. O estado também está sempre em texto: ao lado do bot ou, onde os rostos ficam juntos, na linha ou na dica que aparece com o ponteiro.

| Papel | Silhueta | Forma, num quadro de 32 px | Olhos: altura e meia distância |
| --- | --- | --- | --- |
| Orquestrador | roda de 10 pontas | raio 13,6; 10 lóbulos de 8% | −0,5 e 4,8 |
| Arquiteto | triângulo macio | raio 13; 3 lóbulos de 16% | 2 e 4,2 |
| Backend | quadrado macio | superelipse de grau 4, raio 13,4 | −1 e 5,2 |
| Frontend | estrela | raio 12,3; 5 lóbulos de 21% | 0,5 e 4,3 |
| QA | oval deitado | raio 11,8; 2 lóbulos de 30% | 0 e 6,6 |
| Segurança | escudo | 26 px de largura por 27,5 px de altura | −2,5 e 4,8 |
| Design | gota | 21 px de largura por 28,5 px de altura | 4 e 4,6 |
| DevOps | nuvem de base reta | quatro círculos juntos, cortados a 8,8 px do centro | 0,5 e 4,8 |
| Documentação | folha de papel com um canto cortado | 19,6 px de largura por 28 px de altura | −1 e 4,4 |
| Agente único | almofada | raio 13; 4 lóbulos de 12%, girados 45° | −0,5 e 4,9 |

Agente criado pela pessoa usa a forma do modelo de que partiu. Se ela já está no time, ganha uma destas:

| Forma livre | Forma, num quadro de 32 px | Olhos: altura e meia distância |
| --- | --- | --- |
| Losango | superelipse de grau 1,15, raio 15 | 0 e 4,4 |
| Cogumelo | três círculos no chapéu e um no pé | −3 e 4,9 |
| Arco | três círculos em cima e três pés | −2,5 e 4,6 |
| Folha | duas curvas entre os cantos opostos | 0 e 4,4 |

Com lóbulos, o raio em cada ângulo é `raio × (1 + profundidade × cos(lóbulos × ângulo))`. O pelo são três camadas do mesmo contorno, a 86%, 72% e 52%, com 38, 32 e 24 tufos inclinados para o mesmo lado. As de trás são mais escuras.

| Estado | Corpo | Olhos | Gesto |
| --- | --- | --- | --- |
| Ocioso | cor do papel, apagada | fechados | respira fundo |
| Pensando, acompanhando | cor do papel | olham para cima, de um lado ao outro | balança |
| Trabalhando | cor do papel | leem da esquerda para a direita | batidas curtas; a silhueta gira ou balança |
| Esperando você | cor do papel, com um ponto âmbar | maiores | dois pulos e um aceno |
| Erro | vermelho, partido ao meio | em X | treme de vez em quando |
| Concluído | verde | sorrindo | um pulo e um balanço, com pausa longa |

- **O texto do erro diz a causa:** "sem resposta" quando o bot está preso num comando, "CLI parada" quando a CLI fechou, ou mudou e não passou no teste, e "travado" nos outros casos. Com o nome do agente ao lado, a causa é a mesma: "Backend: CLI parada". Só a contagem junta as três, como "2 travados".
- **Ciclos:** 2,8 s, 4,8 s e 9,6 s, com uma piscada a cada 5,2 s. O ciclo de 1,4 s é dos sinais de andamento, não dos bots. Cada bot começa num ponto diferente, para não andarem juntos.
- **O ponto âmbar** aparece em todo lugar que mostra o estado: pedido aberto, topo da tarefa, time, tickets, repositórios, barra lateral e lista do `@`. Fica no canto de cima, à direita, com 7 px nos bots de até 24 px e 28% da largura nos maiores. Um vão de 1,5 px o separa do pelo, e ele não se mexe quando o bot pula. Nos rostos encostados, o vizinho se afasta para não cobri-lo. O contraste vale também na linha escolhida e sob o ponteiro.
- **Onde o ponto não aparece:** nas linhas fechadas da fila e na barra de menus. Ali o título "Esperando você" já diz isso de todos. Também não aparece onde o bot só identifica alguém, sem mostrar o estado, como no plano, nos arquivos, no terminal, na memória, nas cópias de trabalho e na paleta de comandos.
- **Quem fala na conversa** fica na cor do papel. O verde de concluído aparece na lista do time, no topo da tarefa, nos tickets e na lista do `@`; nos rostos da barra lateral e da lista de repositórios, só os olhos mudam.
- **Quando começam:** só os que estão à vista, um a um. O primeiro pode se mexer cerca de 0,4 s depois que a tela abre, e o último, em até 2,8 s. A demora de cada um é sorteada, para não acordarem juntos.
- **Ao lado do código e do título,** os bots só piscam. Enquanto a pessoa escreve, os da conversa olham para o campo.

## Marca

![Logotipo, símbolo, barra de menus e ícone do app](screens/brand-dark.webp)

O símbolo é a **Órbita**: o 6 da galáxia do ícone em um traço só, com os dois olhos dentro. No logotipo, ele é o próprio 6 de "E6 Code". Os arquivos finais estão em `assets/brand/`:

| Arquivo | O que é |
| --- | --- |
| `symbol-light.svg`, `symbol-dark.svg` | Símbolo, em 96 × 96. O nome diz o tema em que ele entra |
| `logo-light.svg`, `logo-dark.svg` | Logotipo, com 96 de altura |
| `menu-bar.svg` | Símbolo de uma cor, em 18 × 18 pontos, para a barra de menus |
| `E6Code.icon` | Ícone do app, no formato do Icon Composer |
| `app-icon.png` | O mesmo ícone em 1024 × 1024, com transparência fora da placa, para onde o macOS não desenha o ícone |

- **Cor:** a do texto principal (`ink`) de cada tema. O símbolo e o logotipo não usam a galáxia, brilho nem gradiente.
- **Letras:** Instrument Sans, peso 600, já em curvas. A licença dela (OFL 1.1) permite o uso em logotipo.
- **Logotipo a partir de 20 px de altura.** Abaixo disso, só o símbolo, até 16 px.
- **Barra de menus:** o desenho é próprio desse tamanho, com os olhos presos à grade de pixels da tela Retina. Em tela comum, só a base deles perde um pouco de nitidez. Entra como imagem-modelo: só a transparência conta, e o macOS escolhe a cor.
- **Número ao lado do símbolo:** sempre com fundo próprio. Sem o fundo, um 3 ao lado do símbolo se lê "63".
- **Ícone do app:** três camadas, espaço, galáxia e olhos. Só os olhos são vetor, porque a galáxia tem milhares de estrelas. Com esse arquivo, o macOS desenha sozinho as versões escura, transparente e tingida. A escura é igual à padrão. O `actool` gera dele também o `.icns` de reserva.
- **Olhos do ícone:** maiores e mais afastados que no primeiro desenho da galáxia, e olhando para a frente. Continuam visíveis em 16 pontos em tela Retina; em tela comum, nesse tamanho, viram um borrão claro. A abertura termina nesse mesmo desenho.
- **Tamanhos pequenos dentro do app:** acima de 20 e até 40 pontos, o ícone tem menos estrelas, braço mais grosso e olhos maiores. Até 20 pontos, fica sem os olhos.

## Ícones

![Os 90 ícones do app, por área](screens/icons-dark.webp)

São 90, desenhados para o E6 Code, em `assets/icons/`: um arquivo SVG por ícone, com o nome em inglês pelo **sentido**, não pela forma. Todos aparecem em alguma tela aprovada.

- **Desenho:** grade de 24 px, traço contínuo de 1,5, pontas e cantos redondos, formas fechadas sempre que o desenho permite. Usam a cor do texto em volta.
- **Tamanhos no app:** quase todos entre 13 e 16 px.
- **Traço nos tamanhos pequenos:** engrossa no desenho, com `máx(1,5; 30 ÷ tamanho)`, e nunca fica abaixo de 1,25 px na tela.
- **Os olhos do símbolo** aparecem só nos ícones que falam de um agente ou do modelo dele: `team`, `agent`, `add-agent` e `model`.
- **Leitor de tela:** o ícone é decorativo quando há texto ao lado. O botão só de ícone tem nome.
- **Fora do conjunto:** as logos das CLIs e dos serviços, que são marcas de outras empresas.

Um desenho tem um sentido só, o mesmo na tela e na paleta de comandos: `hand` é o que depende do seu ok, `view` é ver sem mudar nada, e `queued` é o que fica para depois. A exceção é o grupo Do E6, em Capacidades, que também usa `view`. Estes são os que se confundem:

| Ícone | Sentido | Não confundir com |
| --- | --- | --- |
| `team` | Os agentes do repositório | `people`, esperando outras pessoas da equipe |
| `hand` | Esperando você | `privacy`, um cadeado |
| `plan` | O plano da tarefa | `list`, todos os comandos |
| `agent` | Trabalhar com um agente só | `person`, a própria pessoa |
| `ticket` | Tickets e PRs | `pull-request`, um PR |
| `connector` | Um conector | `integrations`, os serviços de tickets e PRs |
| `outside` | Texto que outra pessoa escreveu | `open-external`, abrir no navegador |
| `alert` | Um campo ou ajuste para corrigir | `warning`, algo que quebrou em produção, e `suspicious`, conteúdo suspeito |
| `stop` | Parar um agente | `pause`, que dá para retomar |
| `pause` | Pausar | `split`, o diff lado a lado, com barras mais largas |

## Atalhos

| Atalho | Ação |
| --- | --- |
| ⌘K | Buscar comandos, tarefas, agentes, ajustes e conversas |
| ⌘⇧A | Fila "Esperando você" |
| ⌘⇧I | Tickets e PRs |
| ⌘⇧T, ⌘⇧M, ⌘⇧S, ⌘⇧F | Time, Memória, Capacidades e Conversas |
| ⌘0 | Repositórios |
| ⌘1 a ⌘9 | Um repositório da barra lateral |
| ⌘P | PR da tarefa |
| ⌘, | Configurações, e de volta |
| ⌘/ | Lista de atalhos |
| ⌘N | Nova tarefa |
| ⌘J | Alternar entre a conversa e o painel da direita |
| ⌘B e ⌥⌘B | Esconder a barra lateral e esconder o painel da direita |
| ⌘Z | Desfazer a última mudança. Num campo com texto, desfaz o texto |
| ⌘Enter | Enviar a mensagem, o comentário ou a orientação, e seguir no primeiro uso |
| Espaço ou Enter, segurando | Aprovar o pedido em foco, quando ele pede o gesto |
| R e ⇧R | Recusar e recusar com orientação, só com o foco no pedido |
| ↑ ↓, Home e End | Andar em qualquer lista |
| C e F | No diff: comentar a linha e abrir em tela cheia |
| N | Nova memória, na tela Memória |
| ⌘⌫ | Apagar a memória escolhida |
| Esc | Fechar o que está por cima ou voltar |

Quando a aprovação pede o gesto, a paleta só leva ao botão de segurar.

## Recusado

Não propor de novo nem variar.

| O que | Por quê |
| --- | --- |
| Palco 3D no centro, com os bots em volta; bots grandes sentados nos painéis; mapa com bots voando | Os bots tiram o foco da conversa, do código, dos PRs e das issues |
| Uma decisão por vez em tela cheia, como tela principal | Não foi escolhida |
| Bots como cristais, bolhas e esferas com ícone, robôs de brinquedo, criaturas de vidro, insetos, linhas dobradas com rosto, pedras com olhos, cabeças de animais, robôs macios e pessoas | Roubam o foco |
| Bots como chapéus, casinhas, vasos e símbolos de código | Não foram escolhidos |
| Bots de perninhas, blocos e piões, e os selos com ondas ou luz | A escolha foi o feltro com olhos |
| Bot inteiro em âmbar enquanto espera a pessoa | Perde a cor do papel, e fica difícil saber quem é |
| Botões com relevo e brilho | Parecem botões de jogo |
| Luz de vidro canelado, faixa diagonal, horizonte, leque e contraluz | A luz precisa parecer um raio de verdade |
| Raio de luz cortando a lateral durante o uso | Faz sentido na abertura, mas é estranho atravessando o app |
| Fio âmbar sempre aceso na fresta | Com dois pedidos, cortava a tela de cima a baixo |
| Ícone de garça | Não tem relação com o E6 Code |
| Ícone com "E6" sobre uma placa azul, prisma, eclipse, pulso, camadas e fresta | Sem vida, ou parecido com outros apps |
| Ícone de feltro, de fios coloridos, de vidro e de luz | Colorido demais fica infantil; os outros não foram escolhidos |
| Galáxia de fios finos, inclinada ou em nebulosa | Fina demais não parece uma galáxia; a escolha foi a Horizonte |
| Símbolo em forma de horizonte, de braços da galáxia ou de traço único, e logotipo com o símbolo ao lado do nome | A escolha foi a Órbita no lugar do 6 |
| Ícones de linha aberta ou de dois tons | A escolha foi a linha contínua |
| Todas as mensagens alinhadas à esquerda | Fica difícil separar a pessoa dos bots |
| Cara de template, chat cheio de cartões, gradiente roxo, vidro em tudo, borda em volta de tudo e números grandes de painel | Fora do estilo desde o início |

Também ficaram de fora etiquetas coloridas, porque tiram o sentido do âmbar, do verde e do vermelho, e responder vários pedidos de uma vez, porque enfraquece a decisão sobre comandos arriscados.

## Medições

### Na janela real do Tauri

Feitas em 29/12/2026, na P0-3, num MacBook Air M1 com 8 GB, macOS 27.3 e Tauri 2.13.1. Tela de 60 Hz, janela de 1440 × 870, tema escuro, seis bots trabalhando. O app de teste tem só a interface, sem o núcleo em Rust, que ainda vai somar tempo, memória e tamanho.

"Antes" é o protótipo como estava no fim da P0-6. "Agora" é o mesmo desenho com as correções da P0-3. Cada número é a mediana de cinco medidas, com as duas versões alternadas; entre parênteses, a menor e a maior.

| O que | Limite | Antes | Agora |
| --- | --- | --- | --- |
| Abrir até responder, no dia a dia (RNF-PRF-01) | 2 s | 0,83 s | 0,73 s (0,71 a 1,00) |
| Abrir até responder, na primeira vez | 2 s | não medido | 1,01 s (0,72 a 1,15) |
| Abrir até responder, logo depois de instalar, três medidas | 2 s | não medido | 1,35 s (1,16 a 1,82) |
| 95% dos quadros, no pior gesto (RNF-PRF-02) | 32 ms | 40 ms | 29 ms (28 a 32) |
| Pior quadro, voltando a uma tela | 100 ms | 84 ms | 40 ms (36 a 48) |
| Pior quadro, abrindo uma tela pela primeira vez | 100 ms | 89 ms | 70 ms (52 a 81) |
| Memória da interface (RNF-PRF-06) | 400 MB | 352 MB | 260 MB (256 a 270) |
| Memória depois de visitar todas as telas | 400 MB | 494 MB | 292 MB (273 a 306) |
| CPU em repouso, sem foco num campo (RNF-PRF-08) | 2% | não medido | 0,5% (0,4 a 0,6) |
| CPU em repouso, com o cursor piscando num campo | 5% | 7,9% | 4,0% (3,7 a 4,0) |
| CPU com os seis bots trabalhando | sem limite | 59% de um núcleo | 17% (14 a 19) |
| Energia do processador com os seis bots trabalhando | sem limite | 642 mW | 67 mW (41 a 91) |
| Instalador, um `.dmg` feito à mão só com o app (RNF-PRF-09) | 60 MB | não medido | 10,8 MB |

- **O que a conta inclui:** CPU, memória e energia somam os processos do app e do WebKit. A energia é só a do processador: a da placa de vídeo, que passou a mover os bots, não foi medida. Fica de fora também o WindowServer, o processo do macOS que junta as janelas do Mac inteiro. Com os seis bots, ele gastou 44% de um núcleo antes e 48% agora; em repouso, com o cursor piscando, 50% antes e 28% agora.
- **Abrir no dia a dia** não ficou provadamente mais rápido: as faixas de antes e de agora se cruzam.
- **Quadros por segundo:** 59 a 60 rolando, arrastando a divisão e com texto chegando; 57 a 59 trocando de tela sem parar.
- **O quadro longo da troca de tela:** vem no clique, antes de qualquer movimento. O WebKit refaz estilo, layout e pintura da tela nova de uma vez, e nenhuma parte sozinha explica o custo. No tema claro, medido duas vezes, uma troca chegou a 104 ms.
- **Os outros gestos, no pior quadro:** arrastando a divisão, 63 ms (55 a 94), contra 68 ms antes; abrindo a paleta, 42 ms (38 a 73), contra 35 ms antes; rolando, 57 ms (34 a 80), contra 39 ms antes.
- **A rolagem, medida à parte:** o quadro de 57 ms é o salto que o teste dá para começar do topo. Em duas medidas só do meio da rolagem, nenhum dos 1.678 quadros passou de 32 ms.
- **O cursor de texto:** uma página vazia com um campo em foco já gasta 4,0%. `caret-color` transparente não muda nada, e o ajuste de tempo do cursor do macOS (`NSTextInsertionPointBlinkPeriod`) também não. Tirar o foco resolve, mas quebra o ditado do macOS, e por isso o limite subiu para 5% nesse caso.
- **Pico de memória:** visitando todas as telas em sequência, a soma dos picos de cada processo deu 472 MB (661 antes), e a memória desceu em seguida. O limite de 400 MB foi comparado com a memória já estável, não com o pico.
- **A abertura:** 0,60 s no dia a dia e 2,26 s na primeira vez. Logo depois de instalar, 3,1 s, porque a placa de vídeo ainda prepara a galáxia.
- **O caso isolado:** na primeira vez que esse Mac viu o app de teste, antes das correções, ele levou 3,28 s para responder. Não se repetiu em três instalações novas.
- **Num monitor externo de 1920 × 1080 a 60 Hz,** medido duas vezes, os quadros foram parecidos.
- **Ícone:** o Tauri empacotou o `.icon`, e ele aparece certo no Dock.
- **O desenho no motor do Tauri:** 70 telas, nos dois temas, fotografadas num WKWebView à parte, fora da janela do Tauri, e comparadas com as capturas de `screens/`. Não apareceu diferença de cor, ícone, bot ou painel, nem erro de JavaScript. Algumas linhas quebram em outro ponto, algumas alturas mudam poucos pixels, e a fila com um pedido refeito para em outro ponto da rolagem.

### No Chrome

Feitas em 27 e 28/12/2026 no mesmo MacBook, no Chrome 151 com a placa de vídeo real. A abertura foi medida também no WKWebView, o motor que o Tauri usa no macOS. O número de repetições não foi guardado: para tempo, memória e CPU, valem as medidas do Tauri. Os fluxos, os botões e o contraste foram repetidos em 29/12, com as correções da P0-3, e 140 capturas de `screens/` foram comparadas com o protótipo no Chrome: o desenho é o mesmo.

| O que | Resultado |
| --- | --- |
| Fluxos automáticos | 1.013 verificações em português e 1.013 em inglês, 0 falhas |
| Botões, um por vez | 2.055 em 97 telas, nenhum problema, e o foco nunca se perde |
| Teclado | Um dia de uso inteiro sem mouse |
| Tamanhos | 1100 × 700, 1440 × 900 e 1920 × 1080, em português no tema escuro e em inglês no claro: nenhuma aba, filtro ou rótulo cortado; nome comprido termina em reticências |
| Áreas de clique | 70 telas: 24 × 24 px ou mais, menos as divisões entre os painéis |
| Contraste em todas as telas, também com o ponteiro em cima | Mínimo de 4,52 no escuro e 4,60 no claro |
| Primeira abertura no Chrome | 2,1 a 2,4 s com o preparo; 118 quadros, média de 16,4 ms, pior de 30 ms |
| Primeira abertura no WKWebView | 2,2 s; 2,7 s na primeira vez de todas, enquanto o Mac compila. Média de 16,5 ms, pior de 33 ms |
| Abertura de todo dia | 612 a 626 ms no Chrome; 600 a 603 ms no WKWebView |
| Pular a abertura, no Chrome | 17 a 26 ms |

**Contraste.** Os pares principais, calculados a partir dos tokens. O mínimo é 4,5 para texto e 3 para controles:

| Par | Escuro | Claro | Mínimo |
| --- | --- | --- | --- |
| Texto na conversa | 15,48 | 16,49 | 4,5 |
| Texto secundário na conversa | 9,28 | 9,36 | 4,5 |
| Hora no pedido e botão desativado | 5,28 | 5,77 | 4,5 |
| Botão desativado dentro do pedido | 4,71 | 5,22 | 4,5 |
| "Sua vez" na conversa | 10,51 | 6,54 | 4,5 |
| "Sua vez" na barra lateral | 11,81 | 4,91 | 4,5 |
| Detalhe na barra lateral | 6,74 | 4,78 | 4,5 |
| Resposta em âmbar no botão | 7,29 | 4,82 | 4,5 |
| Resposta em âmbar, sob o mouse | 6,61 | 7,90 | 4,5 |
| Resposta em âmbar, apertada | 8,94 | 7,16 | 4,5 |
| Segure para aprovar | 7,67 | 9,19 | 4,5 |
| Código | 14,24 | 14,00 | 4,5 |
| Código em linha nova | 11,81 | 13,01 | 4,5 |
| Código em linha removida | 12,49 | 12,81 | 4,5 |
| Comentário do código em linha nova | 5,13 | 5,17 | 4,5 |
| Teste que passou | 10,52 | 5,46 | 4,5 |
| Teste que falhou | 7,47 | 5,65 | 4,5 |
| Título do conteúdo de fora | 8,67 | 6,55 | 4,5 |
| Letra no quadrado do repositório, pior caso | 7,37 | 5,31 | 4,5 |
| Interruptor desligado, pior caso | 3,55 | 3,24 | 3 |
| Ponto de quem espera, na linha escolhida | 7,66 | 3,18 | 3 |
| Anel de foco, pior caso | 6,99 | 5,68 | 3 |
| Anel de foco no seletor de tema, pior caso | 4,20 | 3,03 | 3 |

**Não testado:**

- A barra de menus e as notificações do macOS, que ainda são desenhos, e os atalhos do menu do app.
- Os fluxos automáticos dentro do WebKit: eles rodam no Chrome. Na janela do Tauri foram medidos abertura, rolagem, arrasto, texto chegando, troca de tela, paleta e repouso.
- Leitor de tela de verdade.
- Um Mac mais fraco que o M1 e telas de 120 Hz.
- A interface junto com o núcleo e com as CLIs rodando.
- Cores dos bots e dos repositórios para quem tem daltonismo. Falta decidir em qual história entra.

## Regras para o app de verdade

O protótipo mostrou estes pontos. Eles não aparecem nas capturas.

- **Identidade do agente:** um identificador próprio, separado do nome, da forma e do papel.
- **Resposta de um teste** (conector, skill, chave): vale só para o endereço, o commit e os dados testados. Mudou um deles, testa de novo.
- **Acesso:** guarda se a pessoa escolheu "estes agentes" ou "o time todo".
- **Dados de uso:** nada é coletado antes da resposta.
- **Pasta escolhida:** o git confirma a raiz e o primeiro commit. O que não foi lido aparece como "Não verificado".
- **Diff lado a lado:** comentar também no lado removido.
- **Troca de tela:** desmonta a antiga e monta a nova. Manter montadas as telas já visitadas não tirou o quadro longo: em 32 trocas de teste, de 44 a 128 ms, com uma de 294 ms.
- **Gestos:** usar a hora do evento, não a hora em que o código rodou. Um segurar que termina atrasado espera mais 100 ms, para ouvir um soltar que ficou na fila.
- **Bots no WebKit:** no macOS 27.3, animação dentro de um SVG não vai para a placa de vídeo. Cada parte que se mexe é um elemento HTML com o próprio SVG dentro, e só nos bots à vista. Com o relógio comum, abaixo, e as outras correções, a CPU caiu de 59% para 17%.
- **Relógio comum:** cada fim de ciclo acorda a página inteira, então os gestos dos bots duram múltiplos de 0,4 s e terminam no mesmo compasso. Os sinais de andamento ainda não seguem isso.
- **Transição nativa de tela:** só na troca de tema. No WebKit, o fim dela refaz o documento inteiro, de 50 a 65 ms. Os cartões deslizam com animação própria.
- **Arrasto:** a variável de CSS que muda a cada quadro não pode ser herdada (`@property` com `inherits: false`), senão a página inteira é recalculada.
- **Campo de texto:** em camada própria, para o cursor piscando redesenhar só ele.
- **Rolagem:** o WebKit não segura a posição quando algo entra acima do que a pessoa lê. O app precisa corrigir.
- **Abertura no WebKit:** um só programa que lê textura (cinco levavam 1.360 ms no preparo a frio, um leva cerca de 700 ms). A página marca o compasso dos quadros, e o worker segue sozinho depois de 34 ms. No máximo dois quadros na placa de vídeo por vez.

## Diferenças em relação ao plano inicial

### Aparência

A coluna do meio é o que a documentação dizia até 23/12/2026.

| Assunto | Plano inicial | Aprovado |
| --- | --- | --- |
| P0-1 | Três direções, A, B e C, com palco de 6 bots | Uma direção nova, refinada em etapas |
| Centro da tela | Palco 3D | Conversa e código |
| Visão do time | Cena 3D | Linhas de texto sob a tarefa aberta, e uma tela com a lista |
| Bots | Cristal hexagonal com acessório por papel, em 3D e sem rosto | Feltro com olhos, em SVG, com a silhueta no lugar do acessório |
| Cor dos bots | 8 matizes de identidade | 9 papéis, o agente único e 4 formas livres. O bot que espera mantém a cor e ganha um ponto âmbar; só o erro e o concluído trocam a cor |
| Cor de ação | Ciano, com brilho | Nenhuma: o botão principal usa a cor do texto |
| Âmbar | "Aprovação pendente" | Tudo o que espera a pessoa, e só isso |
| Painéis | Vidro | Planos e opacos |
| Fontes | Geist e Geist Mono | Instrument Sans e Commit Mono |
| Raios | 6, 10 e 16 | 8, 10 e 14; 16 em menus e 22 na paleta |
| Botões | Borda animada, atração ao cursor e brilho | Lisos |
| Abertura | Células de luz viram o palco do time, em até 1,2 s | Uma galáxia vira o ícone: 2 s na primeira vez, 0,6 s depois |
| Onde fica o 3D na 1.0 | Palco, bots, animações e notificações | Só na abertura do app |
| Biblioteca de 3D no app | React Three Fiber, drei e postprocessing | Nenhuma: a abertura é WebGL2 puro. React Three Fiber fica só na landing page (P0-3) |
| Fluidez | 120 fps em telas ProMotion, sem quadros acima de 32 ms | 60 fps, 95% dos quadros em até 32 ms e resposta ao clique em até 100 ms (P0-3) |
| CPU em repouso | Abaixo de 2% | Abaixo de 2%, ou até 5% com o cursor de texto piscando num campo (P0-3) |
| Luz de fundo | Sempre ligada | Só na abertura e ao segurar para aprovar |
| Segurar 600 ms | Apagar e recusar, em vermelho, com anel de progresso | Aprovar comandos, ferramentas, edições de risco e o merge, em âmbar, e apagar, em cor neutra. Recusar é um clique |
| Aprovar | Verde, com um check que se desenha | Âmbar; verde só depois, no resultado |
| Resposta de controles | 80 ms | 120 ms |
| Etapa do ticket | "Implementação" | "Código", que cabe na linha |
| Opções do rollback | Lado a lado | Em lista, porque cada uma precisa de uma frase sobre o efeito |
| Número na barra de menus | Tickets e revisões que esperam | A fila inteira |

### Pontos que ainda pedem trabalho ou decisão

| Requisito | O que acontece no design aprovado | Onde se resolve |
| --- | --- | --- |
| Ícone do app no formato `.icon` | Funciona no Tauri 2.13.1 e no Dock, provado na P0-3. A documentação do Tauri não cita o formato, então uma versão nova pode mudar isso. A reserva é o `.icns` do mesmo desenho, que o `actool` gera só até 256 px | M0-4 |
| RF-MEM-06: apagar uma memória | Ela para de ser lida na hora, mas fica 30 dias em Apagadas, com "Segure para apagar de vez". O requisito só diz "apagar" | O mantenedor confirma antes da história da memória |
| `docs/04-design-system.md`, orçamento de 3D | Ainda cita 8,3 ms por quadro em telas de 120 Hz e React Three Fiber, que saíram do app na P0-3 | O mantenedor confirma a mudança no arquivo |
| RNF-PRF-01: abertura de cerca de 2 s na primeira vez | Logo depois de instalar, ela leva 3,1 s, porque a placa de vídeo prepara a galáxia. O app já responde em 1,35 s, e qualquer tecla pula | O mantenedor decide se o texto aceita os 3 s |
| Os limites da RNF-PRF-01, 02, 06, 08 e 09 | Cabem só com a interface. Falta medir com o núcleo, as CLIs e dados de verdade | M0-6, para abertura e quadros; M2-4, para o resto |
| 120 quadros por segundo | Há [relato no WebKit](https://bugs.webkit.org/show_bug.cgi?id=294338) de que o WKWebView limita o app a 60, e o contorno conhecido usa uma API privada da Apple. A 1.0 fica em 60 | Depois da 1.0, se a Apple abrir um caminho |

As logos das CLIs vêm de desenhos com licença MIT, que não cobre as marcas, e o mesmo vale para as dos serviços. As regras de uso de cada empresa precisam ser conferidas antes do lançamento. Falta também uma busca de marcas parecidas com o símbolo e com o nome, antes do lançamento.

## Capturas

Em 1440 × 900, com o dobro da resolução e as animações paradas. Cada nome tem duas versões, `-dark` e `-light`. Pessoas, empresas e repositórios são inventados.

| Arquivo | Tela |
| --- | --- |
| `opening` | As duas aberturas, em nove momentos |
| `queue`, `queue-clear` | Fila, a primeira tela ao abrir, e a fila zerada |
| `conversation`, `bot-conversation` | Tarefa aberta, com o time e com um bot |
| `rich-conversation`, `attachments` | Mensagens ricas e anexos |
| `single-agent`, `agent-suggestion` | Repositório com um agente só, e a sugestão de outro |
| `bot-in-code`, `mention` | Bot na linha em que trabalha, e menção com @ |
| `request-revised`, `request-set-aside` | Pedido refeito e pedido deixado para depois |
| `request-edit`, `request-tool` | Pedido de edição e de ferramenta |
| `plan` | Plano da tarefa |
| `diff-full-screen`, `comments-kept` | Diff lado a lado, e comentários guardados para enviar juntos |
| `tests`, `terminal` | Abas do painel da direita |
| `pull-request`, `pipeline` | PR antes de abrir, e PR aberto com falha e correção |
| `merge`, `merge-conflict`, `merge-record` | Pedido de merge, conflito e registro |
| `conversation-search`, `command-palette` | Busca nas conversas e paleta |
| `appearance`, `sidebar-collapsed` | Escolha do tema, e barra lateral escondida |
| `new-task`, `loading`, `error` | Vazio, carregando e erro |
| `notice-stuck-agent`, `notice-cli-changed`, `notice-low-disk`, `notice-leftover-copies` | Avisos do sistema, com a tela que a ação deles abre |
| `onboarding-1-language` a `onboarding-6-done` | Primeiro uso, em seis passos |
| `repositories`, `repository-add` | Repositórios, e adicionar pastas |
| `team`, `agent-editor`, `agent-templates`, `engine-picker` | Time, editor, modelos e a escolha de CLI, modelo e esforço |
| `memory` | Memória |
| `capabilities`, `connector-add`, `skill-add` | Capacidades, adicionar conector e adicionar skill |
| `settings-general`, `settings-clis`, `settings-work`, `settings-disk`, `settings-privacy`, `settings-sponsorship`, `settings-integrations` | Configurações, por seção |
| `github-sign-in` | Entrar no GitHub |
| `tickets`, `ticket`, `ticket-suspicious` | Caixa de tickets, conversa do ticket e ticket suspeito |
| `ticket-open-pr`, `ticket-dev-test`, `ticket-merge`, `rollback` | O ok do ticket, o teste em DEV, o merge e a sugestão de rollback |
| `pr-review`, `pr-review-final-text` | Revisão do PR de outra pessoa, e o texto final antes de publicar |
| `menu-bar`, `mac-notification` | Barra de menus e notificação do Mac |
| `buttons` | Os botões e os estados de cada um |
| `bots` | Todas as formas e estados, e a versão de autor |
| `brand` | Logotipo, símbolo, barra de menus e ícone do app, em vários tamanhos |
| `icons` | Os 90 ícones, por área, com o nome do arquivo |

A linha "Só neste protótipo", em `onboarding-3-repositories` e `repository-add`, existe só no protótipo e não vai para o app.
