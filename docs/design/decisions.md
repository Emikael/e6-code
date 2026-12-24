# Decisões de design

Aprovado em 23/12/2026. Encerra as histórias P0-1 e P0-2.

Este documento diz como o E6 Code se parece e se move. As capturas estão em [`screens/`](screens/). O protótipo que gerou tudo isto é descartável e fica fora do git: o app parte destes valores e das capturas, nunca do código dele.

- **Aparência, layout, bots e movimento:** vale este documento.
- **Comportamento, requisitos, arquitetura e segurança:** valem `AGENTS.md` e os outros documentos.
- **`docs/04-design-system.md`:** diz o que cada tela resolve, os textos obrigatórios, o orçamento de 3D e a acessibilidade, e aponta para cá na aparência. O plano inicial e o que mudou estão em [Diferenças em relação ao plano inicial](#diferenças-em-relação-ao-plano-inicial).

![Conversa no tema escuro](screens/conversation-dark.webp)

## Princípios

1. **Ordem de atenção:** conversa, depois código, depois PR, testes e terminal, depois o que espera decisão e, por último, os bots. Se algo de baixo chama mais atenção que algo de cima, o desenho está errado.
2. **Âmbar quer dizer "é a sua vez"** e nada mais. Verde e vermelho são só para diff, testes e resultado. As logos das CLIs são a única exceção.
3. **A luz fica atrás dos painéis** e só aparece nos vãos. Nunca passa atrás de texto ou código.
4. **Texto e código em superfície plana e opaca.** Vidro só em menus e na paleta.
5. **O movimento explica.** O que muda de lugar se transforma. Nada aparece do nada.

## Layout

| Parte | Medida | O que tem |
| --- | --- | --- |
| Barra lateral | 240 px; 88 px recolhida | Logo, tema, busca, fila com a contagem, repositórios, tarefas e o time da tarefa aberta |
| Painel da esquerda | 480 px; de 380 a 720 px | Conversa, fila ou revisão de PR |
| Fresta | 18 px | Divide os painéis, redimensiona e acende em âmbar |
| Painel da direita | o resto | A prova: Código, Testes, PR, Terminal e Ticket, em abas |
| Moldura da janela | 10 px | Espaço em cima, embaixo e à direita dos painéis |

- **Ao abrir o app:** a fila "Esperando você". Ao voltar para o app já aberto, a última tarefa no ponto em que parou.
- **Conversa ou decisão à esquerda, prova à direita**, em todas as telas. A fila ocupa o lugar da conversa e mostra à direita a prova do pedido escolhido.
- **Mensagens:** as da pessoa à direita, as dos bots à esquerda.
- **Diff:** unificado ao lado da conversa, lado a lado em tela cheia. A lista de arquivos fica em cima e mostra o bot que mexeu em cada um.
- **Um agente só:** somem o time da barra lateral, os bots do cabeçalho e a autoria dos arquivos. Não fica espaço vazio.
- **Guardado por tarefa:** aba, rolagem, linha do diff e texto não enviado. A largura da conversa sobrevive a fechar o app.

### Fila

- Três grupos, nesta ordem: comandos arriscados, perguntas e decisões, prontos para o seu ok. Cada linha mostra o repositório, o risco em barras neutras e há quanto tempo espera.
- O pedido aberto na fila é o mesmo cartão da conversa. Responder num lugar resolve no outro.
- **Depois:** tira o pedido da contagem e o leva para o fim. Ele volta sozinho quando há novidade.

### Pedido

- Mostra bot, CLI, comando, pasta, risco com o motivo e o que acontece ao aprovar e ao recusar.
- **Pedido refeito:** depois de uma orientação, volta com a recusa anterior e a diferença entre o comando antigo e o novo, e espera outra aprovação.
- **Perguntas com opções:** todas com o mesmo peso. O app não sugere a resposta.
- **Próximo pedido:** uma linha acima do campo de mensagem leva ao seguinte sem passar pela fila.
- Na conversa, o foco vai para o campo de mensagem, para que digitar não responda um pedido sem querer. Na fila, vai para a resposta.

### Outras peças

- **Anel da tarefa:** etapas prontas entre Plano, Código, Testes, PR e Pipeline.
- **Nome no código:** o bot que trabalha num arquivo aparece no fim da linha em que está, sem cobrir código.
- **Cabeçalho da tarefa:** três bots, os mais urgentes primeiro, e "+N".
- **Logo da CLI** ao lado do nome do bot, nas cores oficiais. O nome aparece ao parar o mouse e é lido pelo leitor de tela.

## Cores

Em OKLCH. O tema claro foi desenhado à parte, não invertido.

**Luz de fundo**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `env` | `0.13 0.02 252` | `0.895 0.022 238` | Fundo da janela |
| `light-deep` | `0.34 0.115 264` | `0.865 0.05 244` | Luz longe do raio |
| `light-mid` | `0.62 0.115 238` | `0.875 0.085 226` | Corpo do raio |
| `light-core` | `0.95 0.055 208` | `1 0.008 210` | Núcleo do raio |

**Superfícies**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `talk` | `0.205 0.012 240` | `0.992 0.003 235` | Painel da conversa |
| `talk-raised` | `0.255 0.014 240` | `0.958 0.009 235` | Pedido e tarefa escolhida |
| `talk-hover` | `0.295 0.015 240` | `0.918 0.013 235` | Mensagem da pessoa e item sob o mouse |
| `proof` | `0.168 0.012 240` | `0.975 0.005 235` | Painel da direita, comandos e campo de mensagem |
| `proof-raised` | `0.225 0.014 240` | `0.932 0.011 235` | Arquivo escolhido, comentário e campo no painel da direita |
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

**Texto**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `ink` | `0.95 0.006 230` | `0.23 0.022 245` | Principal |
| `ink-2` | `0.79 0.012 235` | `0.39 0.022 245` | Secundário |
| `ink-3` | `0.67 0.016 238` | `0.48 0.024 245` | Detalhes, horas e atalhos |

**Sua vez**

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `turn` | `0.84 0.165 77` | `0.485 0.12 52` | Texto em âmbar |
| `turn-fill` | `0.84 0.165 77` | `0.79 0.165 70` | Botão preenchido e corpo do bot |
| `turn-glow` | `0.62 0.15 62` | `0.82 0.15 72` | Âmbar no ar, na fresta |
| `turn-hot` | `0.96 0.075 92` | `0.9 0.12 88` | Fio da fresta |
| `turn-dim` | `0.335 0.048 74` | `0.91 0.06 80` | Segure para aprovar, em repouso |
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
| Agente único | `0.86 0.05 235` | `0.6 0.09 240` |
| Concluído | `0.79 0.15 155` | `0.7 0.16 155` |
| Erro | `0.73 0.16 22` | `0.66 0.19 24` |

Ocioso usa a cor do papel com luminosidade 0,46 no escuro e 0,8 no claro, e 60% do croma. Esperando você usa `turn-fill`.

## Luz

Um raio entra pela esquerda, bate na lateral do painel da conversa, abre em curva e escorre pela borda até a quina. Outra luz desce do topo pela fresta e some. É um shader 2D em WebGL. Sem WebGL, fica a cor de fundo lisa.

- **Onde bate:** a 54% da distância entre o fim do texto da barra lateral e o pé da janela. A luz larga só começa abaixo do último texto da barra.
- **Forma:** a meia-espessura do raio é `2.2 + min(espaço, 330) × 2.7 / (distância até o painel + 7)` px.
- **Cor:** a intensidade passa por `1 − exp(−luz)` e percorre `env`, `light-deep`, `light-mid` e `light-core`, misturadas em OKLab. Em telas P3, usa P3.
- **Grão de filme:** até 3,5% nos meios-tons, o que também evita faixas no degradê.
- **Quando desenha:** a janela inteira só quando algo muda. Na barra lateral, a névoa anda a 24 quadros por segundo e para com a janela sem foco ou com movimento reduzido.
- **Sua vez:** a fresta acende em âmbar na altura de cada pedido visível que espera resposta.
- **Borda dos painéis:** um fio de 1 px devolve a luz perto do raio e some longe dele.

## Tipografia

| Uso | Fonte | Tamanho e linha |
| --- | --- | --- |
| Título do painel | Instrument Sans 600 | 16 px |
| Corpo | Instrument Sans 400 | 14/21 px |
| Navegação e botões | Instrument Sans 400 a 600 | 13/20 px |
| Detalhes, horas e atalhos | Instrument Sans 400 | 12 px, o mínimo |
| Código | Commit Mono 400 | 13/20 px |

Exceções: nome do app 15 px, busca da paleta 17 px, título do PR aberto 18/26 px. As duas fontes têm licença OFL 1.1.

## Espaços, raios e controles

- **Espaço interno dos painéis:** 20 px. Cabeçalho com 52 px de altura. Entre mensagens, 18 px.
- **Raios:** painel 14, cartão e campo 10, controle 8, menu 16, paleta 22.
- **Botões:** lisos, de cor chapada, sem relevo, brilho ou sombra. 30 px de altura; 32 px nas respostas em âmbar; 38 px no "Segure para aprovar".
- **Botão principal:** fundo na cor do texto e texto na cor do painel. Não há cor de marca nos controles.
- **Foco:** anel de 2 px na cor do texto, com 72% de opacidade. O campo de mensagem usa um contorno em `ink-3`, e o seletor de tema usa 50% de opacidade.
- **Bots:** 20 px nas listas, 22 px no cabeçalho, 28 px na conversa.
- **Vidro:** desfoque de 24 px em menus e 30 px na paleta, com saturação de 1,5.

## Botões

![Botões e estados no tema escuro](screens/buttons-dark.webp)

| Tipo | Quando usar |
| --- | --- |
| Principal | Um por tela, como "Abrir o PR" |
| Comum | Todo o resto, também recusar |
| Sua vez | A resposta que um pedido espera. Só o texto é âmbar |
| Ícone | Ação repetida e conhecida, sempre com nome para o leitor de tela |
| Enviar | No campo de mensagem |
| Texto | Leva a outro lugar. Não decide nada |
| Caixa | Liga ou desliga uma opção |
| Segure para aprovar | Comando arriscado que um bot pediu |
| Segure para apagar | O que a pessoa começou e não dá para desfazer, como limpar o disco |

| Estado | O que muda |
| --- | --- |
| Mouse em cima | A cor de fundo, em 120 ms. No botão de texto, a cor do texto |
| Apertado | A cor de fundo, na hora, sem transição |
| Foco | O anel de 2 px, só pelo teclado |
| Desativado | 50% de opacidade. O botão de enviar troca de cor em vez disso |
| Em andamento | Um anel girando e o verbo no gerúndio, como "Publicando" |

- **Em andamento** aparece no que sai do computador: push, PR e revisão. O botão mantém a largura e o foco e ignora outro clique. Quando termina, o foco só anda se a pessoa ainda estiver no pedido.
- **Falha:** o botão volta com "Tentar de novo", e o motivo aparece ao lado.
- **Copiar:** o ícone vira um check por um instante.

### Segurar

Os dois controles pedem 600 ms, com o mouse, Espaço ou Enter. O preenchimento avança da esquerda para a direita. No de aprovar, um fio marca a frente, e a luz da fresta ao lado do pedido cresce junto.

- **Soltar antes,** ou acionar pelo leitor de tela, mostra "aprove sem segurar" ou "apague sem segurar".
- **Quem demora a soltar a tecla** não aciona o próximo pedido.
- **Apagar não usa âmbar,** porque ninguém espera por aquilo. Usa as cores dos botões comum e principal.

## Movimento

| Nome | Tempo | Uso |
| --- | --- | --- |
| `fast` | 120 ms | Cor de controles, menus e paleta |
| `slide` | 160 ms | Aba escolhida |
| `panel` | 240 ms | Troca de tela, cartão que muda de lugar, mensagem nova |
| `rare` | 480 ms | Troca de tema e a fresta que acende |
| `hold` | 600 ms | Segurar para aprovar ou apagar; 180 ms para voltar quando solta antes |

- **Curva:** `cubic-bezier(0.2, 0.8, 0.2, 1)`.
- **O pedido** sai da conversa ou da fila e vira a linha resolvida, sem sumir e reaparecer.
- **O tema novo** abre em círculo, a partir do pé da barra lateral.
- **Movimento reduzido:** tudo vira uma transição de até 120 ms, e o que é contínuo para. "Segure para aprovar" continua funcionando.

### Abertura do app

![Abertura no tema escuro, em seis momentos](screens/opening-dark.webp)

Os seis momentos são 0,20, 0,36, 0,54, 0,64 e 0,80 s, e o fim. A sequência leva 1,08 s:

| Tempo | O que acontece |
| --- | --- |
| 0 a 290 ms | O ícone do app surge apagado, com 132 px, no centro da fresta. O raio entra pela esquerda até ele |
| 270 a 430 ms | O raio bate no ícone, toma a forma dele e o acende |
| 440 a 940 ms | O ícone vai para o lugar dele na barra lateral. De onde ele estava, os dois painéis se abrem pela fresta, e o raio acompanha a borda |
| 500 a 960 ms | A luz desce pela fresta. A barra lateral e o conteúdo aparecem |
| 860 a 1.060 ms | O âmbar acende ao lado do que espera a pessoa |

- **Não atrasa nada:** o app já está montado e carregando por baixo. O tempo começa a contar depois que a placa de vídeo prepara a luz.
- **Pular:** qualquer tecla ou clique leva ao fim em cerca de 120 ms. Essa tecla só pula: Espaço e R não respondem um pedido que a pessoa ainda não viu. Atalhos com ⌘, ⌃ ou ⌥ encerram a abertura e já valem.
- **No fim,** o foco vai para a resposta do primeiro pedido.
- **Movimento reduzido:** não há abertura.
- **3D:** o objeto 3D da 1.0 fica aqui, no lugar do ícone, até ele ir para a barra lateral. Será desenhado junto com a logo, na P0-6, dentro do mesmo limite de 1,2 s.

## Bots

![Papéis e estados](screens/bots-dark.webp)

Figuras de feltro com olhos. A silhueta diz o papel, a cor do corpo diz o estado e o texto ao lado sempre repete o estado.

| Papel | Silhueta | Forma, num quadro de 32 px | Olhos: altura e meia distância |
| --- | --- | --- | --- |
| Orquestrador | roda de 10 pontas | raio 13,6; 10 lóbulos de 8% | −0,5 e 4,8 |
| Arquiteto | triângulo macio | raio 13; 3 lóbulos de 16% | 2 e 4,2 |
| Backend | quadrado macio | superelipse de grau 4, raio 13,4 | −1 e 5,2 |
| Frontend | estrela | raio 12,3; 5 lóbulos de 21% | 0,5 e 4,3 |
| QA | oval deitado | raio 11,8; 2 lóbulos de 30% | 0 e 6,6 |
| Segurança | escudo | 26 px de largura por 27,5 px de altura | −2,5 e 4,8 |
| Agente único | almofada | raio 13; 4 lóbulos de 12%, girados 45° | −0,5 e 4,9 |

Com lóbulos, o raio em cada ângulo é `raio × (1 + profundidade × cos(lóbulos × ângulo))`. O pelo são três camadas do mesmo contorno, a 86%, 72% e 52%, com 38, 32 e 24 tufos inclinados para o mesmo lado. As de trás são mais escuras.

| Estado | Corpo | Olhos | Gesto |
| --- | --- | --- | --- |
| Ocioso | cor do papel, apagada | fechados | respira fundo |
| Pensando, acompanhando | cor do papel | olham para cima, de um lado ao outro | balança |
| Trabalhando | cor do papel | leem da esquerda para a direita | batidas curtas; a silhueta gira ou balança |
| Esperando você | âmbar | maiores | dois pulos e um aceno |
| Erro | vermelho, partido ao meio | em X | treme de vez em quando |
| Concluído | verde | sorrindo | um pulo e um balanço, com pausa longa |

- **Ciclos:** 1,4 s, 2,8 s, 4,8 s e 9,6 s, com uma piscada a cada 5,2 s. Cada bot começa num ponto diferente, para não andarem juntos.
- **Quem fala na conversa** fica na cor do papel. A cor de estado aparece só na lista do time, no cabeçalho e no pedido que espera.
- **Ao lado do código e do título,** os bots só piscam. Enquanto a pessoa escreve, os da conversa olham para o campo.

## Atalhos

| Atalho | Ação |
| --- | --- |
| ⌘K | Paleta |
| ⌘⇧A | Fila "Esperando você" |
| ⌘1 a ⌘9 | Repositórios |
| ⌘J | Alternar entre a conversa e o painel da direita |
| ⌘P | PR, com o foco no título; na revisão, o primeiro comentário |
| ⌘B | Recolher a barra lateral |
| ⌘Enter | Enviar a mensagem, o comentário ou a orientação, e abrir o PR a partir do título ou da descrição |
| Espaço ou Enter, segurando | Aprovar o pedido arriscado em foco |
| R e ⇧R | Recusar e recusar com orientação, só com o foco no pedido |
| ↑ ↓ | Andar na fila, nos arquivos e nas linhas do diff |
| C e F | No diff: comentar a linha e abrir em tela cheia |
| Esc | Fechar o que está por cima ou voltar |

Aprovar pela paleta só leva ao botão de segurar. O protótipo repete alguns atalhos com ⌥ porque o navegador pode capturar os de ⌘. O app não precisa disso.

## Recusado

Não propor de novo nem variar.

| O que | Por quê |
| --- | --- |
| Palco 3D no centro, com os bots em volta; bots grandes sentados nos painéis; mapa com bots voando | Os bots tiram o foco da conversa, do código, dos PRs e das issues |
| Uma decisão por vez em tela cheia, como tela principal | Não foi escolhida |
| Bots como cristais, bolhas e esferas com ícone, robôs de brinquedo, criaturas de vidro, insetos, linhas dobradas com rosto, pedras com olhos, cabeças de animais, robôs macios e pessoas | Roubam o foco |
| Bots como chapéus, casinhas, vasos e símbolos de código | Recusados na primeira rodada, sem motivo registrado |
| Bots de perninhas, blocos e piões, e os selos com ondas ou luz | A escolha foi o feltro com olhos |
| Botões com relevo e brilho | Parecem botões de jogo |
| Luz de vidro canelado, faixa diagonal, horizonte, leque e contraluz | A luz precisa parecer um raio de verdade. A escolhida bate no painel e toma a forma dele |
| Todas as mensagens alinhadas à esquerda | Fica difícil separar a pessoa dos bots |
| Cara de template, chat cheio de cartões, gradiente roxo, vidro em tudo, borda em volta de tudo e números grandes de painel | Fora do estilo desde o início |

Também ficaram de fora etiquetas coloridas, porque tiram o sentido do âmbar, do verde e do vermelho, e responder vários pedidos de uma vez, porque enfraquece a decisão sobre comandos arriscados.

## Medições

Feitas em 23/12/2026 num MacBook Air M1 com 8 GB, no Chrome 151 sem janela, com a placa de vídeo real. **Não foram feitas no Tauri:** isso é da P0-3.

| O que | Resultado |
| --- | --- |
| Fluxos automáticos | 178 verificações, 0 falhas |
| Teclado | O dia inteiro sem mouse, sem perder o foco |
| Tamanhos | 21 telas em 1280x800, 1440x900 e 1920x1080, nos dois temas, sem texto cortado por engano nem sobreposto |
| Quadros por segundo com 6 bots | 60 com a tela parada e rolando; 56 a 57 em média ao trocar de tela |
| Pior quadro ao trocar de tela | 33 ms na versão compilada; 50 ms no servidor de desenvolvimento |
| Movimento reduzido | Nada passa de 120 ms, e nada se move sozinho |
| Abertura, versão compilada, 1440x900 em tela de alta densidade | 1,05 s de movimento, a 60 quadros por segundo |
| Preparo da luz antes da abertura | 0,07 a 0,17 s |
| Abertura com o preparo, navegador recém-aberto, 3 vezes | 1,25, 1,15 e 1,15 s. Na primeira, um quadro perto do fim levou 217 ms |
| Pular a abertura | 14 verificações, 0 falhas |

**Contraste.** Todos os pares medidos nos dois temas ficam acima do mínimo de 4,5 para texto e 3 para controles. Os principais:

| Par | Escuro | Claro | Mínimo |
| --- | --- | --- | --- |
| Texto na conversa | 15,48 | 16,51 | 4,5 |
| Texto secundário na conversa | 9,27 | 9,33 | 4,5 |
| Hora no pedido | 5,28 | 5,78 | 4,5 |
| "Sua vez" na conversa | 10,50 | 6,57 | 4,5 |
| Resposta em âmbar no botão | 7,29 | 4,83 | 4,5 |
| Resposta em âmbar, sob o mouse | 6,60 | 7,89 | 4,5 |
| Resposta em âmbar, apertada | 8,99 | 7,12 | 4,5 |
| Botão principal, apertado | 9,27 | 9,33 | 4,5 |
| Atalho no botão principal, apertado | 5,37 | 6,10 | 4,5 |
| Segure para aprovar | 7,67 | 9,20 | 4,5 |
| Atalho no Segure para aprovar | 5,62 | 5,46 | 4,5 |
| Fio do Segure para aprovar sobre o fundo | 10,64 | 3,17 | 3 |
| Código | 14,22 | 13,94 | 4,5 |
| Código em linha nova | 11,76 | 13,01 | 4,5 |
| Código em linha removida | 12,55 | 12,81 | 4,5 |
| Comentário do código em linha nova | 5,10 | 5,19 | 4,5 |
| Teste que passou | 10,46 | 5,47 | 4,5 |
| Teste que falhou | 7,47 | 5,64 | 4,5 |
| Barra lateral sobre a luz, pior caso | 6,07 | 4,75 | 4,5 |
| Anel de foco nos painéis e na barra lateral, pior caso | 7,70 | 5,71 | 3 |
| Contorno do campo de mensagem | 6,01 | 6,39 | 3 |
| Anel de foco no seletor de tema, calculado | 4,38 | 3,25 | 3 |
| Seta de enviar parada | 4,64 | 5,15 | 3 |

**Não testado:**

- WebKit, o motor que o Tauri usa no macOS. O protótipo depende de recursos recentes de CSS e do navegador, como transições de tela, posição por âncora e cor relativa.
- Leitor de tela de verdade.
- Telas de 120 Hz, memória e CPU em repouso.
- Cores dos bots para quem tem daltonismo.
- Textos em inglês e textos 30% mais longos.
- A volta da luz depois de o sistema derrubar o contexto gráfico.

## Diferenças em relação ao plano inicial

### Aparência

A coluna do meio é o que a documentação dizia até 23/12/2026. Ela foi ajustada em 24/12/2026.

| Assunto | Plano inicial | Aprovado |
| --- | --- | --- |
| P0-1 | Três direções, A, B e C, com palco de 6 bots | Uma direção nova, refinada em etapas |
| Centro da tela | Palco 3D | Conversa e código |
| Visão do time | Cena 3D | Linhas de texto sob a tarefa aberta |
| Bots | Cristal hexagonal com acessório por papel, em 3D e sem rosto | Feltro com olhos, em SVG, com a silhueta no lugar do acessório |
| Cor dos bots | 8 matizes de identidade | 6 papéis e o agente único; no aviso de estado, a cor é a do estado |
| Cor de ação | Ciano, com brilho | Nenhuma: o botão principal usa a cor do texto |
| Âmbar | "Aprovação pendente" | Tudo o que espera a pessoa, e só isso |
| Painéis | Vidro | Planos e opacos |
| Fontes | Geist e Geist Mono | Instrument Sans e Commit Mono |
| Raios | 6, 10 e 16 | 8, 10 e 14; 16 em menus e 22 na paleta |
| Botões | Borda animada, atração ao cursor e brilho | Lisos |
| Abertura | Células de luz viram o palco do time, e painéis de vidro deslizam | O raio acende o ícone, e os painéis se abrem de onde ele estava |
| Onde fica o 3D na 1.0 | Palco, bots, animações e notificações | Só na abertura do app |
| Segurar 600 ms | Apagar e recusar, em vermelho, com anel de progresso | Aprovar o que é arriscado, em âmbar, e apagar, em cor neutra. Recusar é um clique |
| Aprovar | Verde, com um check que se desenha | Âmbar; verde só depois, no resultado |
| Resposta de controles | 80 ms | 120 ms |

### Pontos que ainda pedem trabalho ou decisão

| Requisito | O que acontece no design aprovado | Onde se resolve |
| --- | --- | --- |
| Objetos 3D na 1.0 (`docs/01`, M8 e os orçamentos de 3D) | Decidido em 23/12/2026: na 1.0, a cena 3D fica só na abertura do app. Outra tela pode usar uma imagem ou um objeto 3D quando ajuda a explicar (24/12/2026) | P0-6 desenha, junto com a logo |
| RNF-PRF-01: abertura de no máximo 1,2 s | O movimento cabe (1,08 s). Com o preparo da luz, a primeira partida a frio chegou a 1,25 s | P0-3 mede no Tauri |
| RNF-PRF-02: nenhum quadro acima de 32 ms | A troca de tela perde um quadro (33 ms) em cerca de metade das vezes. O caminho mais provável é manter montadas as telas já visitadas | P0-3 mede; M2-4 |
| RNF-PRF-08: nada se redesenha quando nada muda, CPU abaixo de 2% | A névoa e os bots se movem o tempo todo com a janela em foco | P0-3 mede e traz opções |
| RF-BOT-02: 9 modelos de bot | Há 6 papéis desenhados. Faltam design, DevOps e documentação, e a forma dos bots criados pela pessoa | P0-5, rodada 2 |
| RF-APR-02: o pedido mostra o tipo | O tipo só aparece no nome do grupo da fila, não no cartão | P0-5, rodada 1 |
| RF-TKT-08: resumo, diff, gates e texto do PR na aprovação do ticket | O cartão traz a branch e o que acontece. O resto fica nas abas da direita | P0-5, rodada 3 |

As logos das CLIs vêm de desenhos com licença MIT, que não cobre as marcas. As regras de uso de cada empresa precisam ser conferidas antes do lançamento. Os ícones do protótipo são provisórios (Lucide, licença ISC): o conjunto próprio, a logo e o ícone do app são da P0-6.

## Capturas

Em 1440x900, com o dobro da resolução e as animações paradas. Cada nome tem duas versões, `-dark` e `-light`. Todos os dados são inventados.

| Arquivo | Tela |
| --- | --- |
| `opening` | Abertura do app, em seis momentos |
| `queue` | Fila, a primeira tela ao abrir |
| `conversation` | Tarefa aberta, com a conversa e o diff |
| `bot-conversation` | Conversa com um bot |
| `single-agent` | Modo com um agente só |
| `bot-in-code` | Bot na linha em que trabalha |
| `mention` | Eventos abertos e menção com @ |
| `request-revised` | Pedido refeito depois de uma orientação |
| `request-set-aside` | Pedido deixado para depois |
| `diff-full-screen` | Diff lado a lado, com comentário |
| `tests`, `terminal`, `ticket` | Abas do painel da direita |
| `pull-request` | PR antes de abrir |
| `pipeline` | PR aberto, com falha e correção |
| `pr-review` | Revisão do PR de outra pessoa |
| `command-palette` | Paleta de comandos |
| `appearance` | Escolha do tema |
| `sidebar-collapsed` | Barra lateral recolhida |
| `new-task`, `loading`, `error`, `queue-clear` | Vazio, carregando, erro e fila zerada |
| `buttons` | Todos os botões e estados |
| `bots` | Todos os papéis e estados, a 48 e 20 px, e a versão de autor a 28 px |
