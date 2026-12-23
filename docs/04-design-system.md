# E6 Code — Design system e UX

Versão de 23/12/2026

> Códigos como P15 ou L4 apontam para o registro interno de decisões do projeto, que não faz parte deste repositório.

O E6 Code tem uma identidade visual nova, com temas claro e escuro, em inglês e pt-BR. Esta página diz o que já foi decidido, o que foi recusado e o que o próximo protótipo ainda vai definir. Todo efeito tem limite de performance e respeita a preferência de movimento reduzido. É a referência do agente de design e do agente de frontend.

## Situação do design

As três direções da primeira rodada foram recusadas em 22/12/2026, com o layout, os bots e o estilo delas. O design recomeça do zero, a partir deste documento e dos requisitos.

**Nenhuma versão anterior do E6 Code é fonte.** Não use telas, código, cores, bots, componentes ou design systems de versões antigas, nem dos protótipos recusados, nem se estiverem na mesma máquina.

### Decidido

- **O trabalho vem primeiro.** Conversa com os agentes, código e diff, pull requests e issues são o centro do app. Os bots não podem tirar o foco disso.
- **Bots na linha do Grok Bot e do OpenBot.** São uma referência de papel na tela, não de forma: nada pode ser copiado. Eles trazem conforto visual e podem ser simétricos.
- **Clima de cinema**, com luz e cores vivas.
- **Prático para quem programa.** Cada tela é planejada a partir da documentação, de quem é o usuário principal e de como ele trabalha.
- **Identidade nova**, dois temas e dois idiomas.

### Recusado (não propor de novo)

- **Direções:** treliça hexagonal, aurora e órbita, com bots de cristal, bolha ou esfera e um palco 3D do time no centro da tela.
- **Bots:** robôs de brinquedo, criaturas de vidro, insetos, linhas dobradas com rosto, pedras com olhos, animais, robôs macios e pessoas estilizadas.
- **Telas:** bots sentados sobre painéis; uma decisão por vez em tela cheia no lugar do trabalho; bots voando num mapa de cartões; uma linha do tempo única com tudo dentro; o PR ocupando a janela inteira, com a conversa presa às linhas; e trilhas de tempo como num editor de vídeo.

### Em aberto até o mantenedor aprovar o novo protótipo

Layout final, forma dos bots, cores, tipografia, botões, sequência de abertura, logo e onde o 3D aparece. O que este documento traz sobre esses pontos está marcado como **ponto de partida**: pode mudar, desde que respeite o que foi decidido, os limites de performance e a acessibilidade.

## Identidade

Nova e em aberto. Entregáveis da identidade: logo (símbolo e logotipo), ícone do app para macOS e iOS (e depois Windows, Linux e Android), favicon, imagens para redes sociais, guia curto de uso da marca. Nada pode copiar ou lembrar marcas, personagens ou obras existentes.

## Para quem projetamos

Engenheiros que alternam entre muitos repositórios e devs solo que constroem o próprio SaaS (`01-vision-and-scope.md`). Este é o caminho que o app precisa deixar rápido, tirado dos requisitos:

1. Ver o que espera por eles em todos os repositórios (RF-REP-03, RF-APR-01).
2. Pedir algo ao orquestrador, ou encontrar um ticket que já começou sozinho (RF-ORQ-01, RF-TKT).
3. Acompanhar a conversa e, quando quiser, o que cada bot faz (RF-ORQ-02, RF-ORQ-05).
4. Ler o diff e pedir uma mudança (RF-GIT-02).
5. Aprovar ou recusar um pedido, com o comando e o risco à vista (RF-APR-02, RF-APR-03).
6. Abrir o PR e acompanhar a pipeline (RF-TKT-11).
7. Revisar os PRs em que foi marcado (RF-REV).
8. Trocar de repositório e voltar sem perder o contexto (RF-REP-02).

Quem propõe uma tela diz qual desses passos ela melhora.

## Princípios visuais

1. **Trabalho em primeiro plano.** O maior contraste e o maior espaço ficam com conversa, código e diff. A navegação e os bots ficam discretos.
2. **Legível primeiro.** Código, diffs e conversas sempre em superfícies planas e de alto contraste. Nenhum efeito, luz ou objeto 3D atrás de texto.
3. **Cinema com medida.** Luz, profundidade e cores vivas marcam o ambiente e os momentos importantes, sem cansar a vista.
4. **Vivo, mas calmo.** Em repouso, movimento discreto ou nenhum; movimento marcante só quando um estado muda.
5. **Prático antes de bonito.** Menus, campos e listas funcionam como a pessoa já espera, e tudo tem caminho pelo teclado.
6. **Rápido é bonito.** Se um efeito derruba o frame rate, ele perde.

## Tokens

Tokens vivem em `packages/ui/tokens` como CSS variables geradas de um arquivo único (JSON) e exportadas também para TypeScript e, onde houver 3D, para os shaders. Cores em OKLCH, que mantém o brilho percebido estável entre tons.

### Cor semântica

Os papéis de cada token valem; os valores são ponto de partida até o protótipo aprovado definir a paleta. O contraste mínimo AA (4,5 para texto) é verificado por script no CI, nos dois temas.

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `bg.canvas` | oklch(0.16 0.02 265) | oklch(0.98 0.005 265) | Fundo do app |
| `bg.surface` | oklch(0.21 0.02 265) | oklch(1 0 0) | Painéis |
| `bg.elevated` | oklch(0.25 0.02 265) | oklch(1 0 0) | Menus, diálogos |
| `fg.primary` | oklch(0.96 0.01 265) | oklch(0.22 0.02 265) | Texto principal |
| `fg.secondary` | oklch(0.75 0.02 265) | oklch(0.45 0.02 265) | Texto de apoio |
| `accent` | oklch(0.78 0.16 200) | oklch(0.52 0.088 200) | Ação principal, foco |
| `accent.glow` | oklch(0.82 0.18 200 / 0.6) | oklch(0.6 0.18 200 / 0.35) | Luz e brilho, nunca texto |
| `status.attention` | oklch(0.82 0.15 85) | oklch(0.54 0.113 75) | Aprovação pendente |
| `status.success` | oklch(0.8 0.15 155) | oklch(0.52 0.128 155) | Gates verdes, merge |
| `status.danger` | oklch(0.7 0.19 25) | oklch(0.55 0.2 25) | Erro, risco alto |
| `border.subtle` | oklch(1 0 0 / 0.08) | oklch(0 0 0 / 0.08) | Linhas finas |

No tema claro, texto branco sobre `accent`, `status.success` e `status.danger` passa em AA, e as quatro cores também passam como texto sobre `bg.canvas` e `bg.surface`. No tema escuro essas cores são claras: o texto sobre elas usa `bg.canvas`, nunca branco.

| Contraste no tema claro | Com branco | Sobre `bg.canvas` |
| --- | --- | --- |
| `accent` | 5,27 | 4,97 |
| `status.success` | 5,15 | 4,85 |
| `status.attention` | 5,19 | 4,89 |
| `status.danger` | 5,39 | 5,08 |

**Cores de bots**: 8 matizes distintos para identificar bots na lista e nas conversas, testados para daltonismo (deuteranopia, protanopia, tritanopia). Cor nunca é o único sinal: cada bot também tem forma própria e nome.

### Tipografia, espaço e forma

Ponto de partida.

| Token | Valor inicial |
| --- | --- |
| Fonte de interface | Geist (variável), licença aberta (P16) |
| Fonte de código | Geist Mono |
| Escala | 12 · 13 · 14 (base) · 16 · 20 · 24 · 32 · 48 px |
| Espaçamento | Base 4 px: 4 · 8 · 12 · 16 · 24 · 32 · 48 · 64 |
| Raios | 6 (controles) · 10 (cartões) · 16 (painéis) · 999 (pílulas) |
| Elevação | 3 níveis de sombra + brilho de borda no tema escuro |

### Movimento

| Token | Valor | Uso |
| --- | --- | --- |
| `motion.instant` | 80 ms | Hover, foco |
| `motion.quick` | 160 ms | Botões, toggles |
| `motion.base` | 240 ms | Painéis, listas |
| `motion.expressive` | 480 ms | Mudança de tela |
| `spring.snappy` | rigidez 420, amortecimento 32 | Elementos interativos |
| `spring.soft` | rigidez 180, amortecimento 24 | Painéis |
| `ease.out` | cubic-bezier(0.2, 0.8, 0.2, 1) | Entradas |

Com movimento reduzido ligado, transições viram fade de no máximo 120 ms, nada se move sozinho e efeitos contínuos param.

## Movimento e momentos marcantes

**Abertura do app (máximo 1,2 s, RNF-PRF-01).** A sequência está em aberto e sai da P0-2. Ela termina com a interface pronta para usar, pode ser pulada com qualquer tecla e nunca atrasa o carregamento real: roda enquanto o núcleo conecta.

**Momentos que pedem um retorno visual.** A forma de cada um está em aberto. Todos são curtos, acontecem perto do que mudou e nunca cobrem conversa, código ou diff:

- Um bot foi criado.
- Um bot mandou mensagem a outro.
- Uma aprovação está esperando. O ícone da barra de menu também mostra o contador.
- Um merge terminou.
- Um bot parou por erro, sem tremer a tela.
- Um plugin foi concedido a um bot (1.1).

## Botões e componentes

Os botões com efeito são parte da identidade e saem da P0-2. O visual está em aberto; o papel de cada variante vale:

| Variante | Quando usar | Comportamento |
| --- | --- | --- |
| Primário | Uma ação principal por tela | O de maior destaque |
| Secundário | Ações comuns | Discreto, com hover claro |
| Fantasma | Barras de ferramentas | Só texto e ícone |
| Perigo | Apagar, recusar merge, limpar disco | Pede confirmação (ponto de partida: segurar por 600 ms, com o progresso à vista) |
| Aprovar | Fila de aprovações | Resposta imediata ao confirmar (ponto de partida: segurar para aprovar e soltar para desistir) |

Os efeitos se concentram em poucos botões; os outros controles são simples e previsíveis. Todos respeitam foco do teclado (anel de foco visível de 2 px), estados desabilitado e carregando, e movimento reduzido. Primitivos acessíveis vêm do Radix UI; o estilo é próprio.

Inventário de componentes: botão, ícone-botão, campo de texto, área de prompt com anexos e menções a bots, seletor, toggle, abas, menu, paleta de comandos (⌘K), diálogo, folha lateral, toast, cartão de aprovação, cartão de tarefa, visualizador de diff, bloco de código, linha do tempo de eventos, avatar de bot, medidor de disco, gráfico de uso, QR code de pareamento, cartão de patrocínio, cartão de plugin, selo de confiança (Oficial, Verificado, Comunidade), lista de permissões com risco, estado de login do conector, cartão de sugestão de conector na conversa (1.1).

## Bots

- Ajudam a reconhecer quem fala e em que estado está. Ficam ao lado do nome, na lista e na conversa, sem cobrir nem disputar espaço com o trabalho.
- **Papéis:** orquestrador, arquiteto, backend, frontend, QA, segurança, design, DevOps e documentação (RF-BOT-02), reconhecíveis também sem a cor.
- **Estados:** ocioso, pensando, trabalhando, esperando aprovação, travado, erro e concluído. O movimento é discreto, e o estado também aparece em texto.
- **Ponto de partida:** avatares de 20 a 32 px. Uma ideia que o mantenedor levantou e ainda não aprovou em desenho é partir de algo que lembre o desenvolvimento de software.
- No modo agente único aparece só o orquestrador, e os bots que ele sugerir vêm como sugestão na conversa.

## 3D

O E6 Code tem objetos 3D detalhados, mas não um palco nem uma cena que ocupe a tela de trabalho. Onde eles aparecem (abertura, onboarding, botões, notificações, bots) sai do novo protótipo, que também define se os bots são em 3D ou em 2D.

**Pilha**: React Three Fiber, drei, @react-three/postprocessing, shaders GLSL próprios em `packages/three/shaders`.

**Pipeline de assets**

1. Modelagem e animação no Blender, arquivos .blend versionados em `assets/source` com Git LFS.
2. Exportação por script Python do Blender sem interface (`blender -b -P export.py`) para glTF.
3. Otimização com gltf-transform: meshopt, texturas KTX2, remoção de dados não usados.
4. Validação no CI: tamanho, número de triângulos e de draw calls dentro do orçamento.

| Orçamento | Valor |
| --- | --- |
| Cada modelo (com animações) | até 400 KB compactado, até 15 mil triângulos |
| Todo o 3D de uma tela | até 8 MB de assets, até 150 draw calls |
| Texturas | KTX2, até 1024 px no desktop e 512 px no iPhone |
| Frame | 16,6 ms a 60 fps; meta de 8,3 ms em telas de 120 Hz |

**Performance**: `frameloop="demand"` com invalidação por evento, DPR adaptativo e `PerformanceMonitor` reduzindo pós-processamento quando o frame passa do limite, descarte de geometrias e texturas ao sair da tela, 3D pausado quando a janela não está visível. Se a GPU for fraca ou o movimento reduzido estiver ligado, cada objeto 3D tem uma versão 2D parada.

## Ícones e imagens

- Conjunto próprio de ícones em SVG, grade de 24 px, traço de 1,5 px, cantos arredondados, exportados como componentes React.
- Ícone do app nos formatos de cada sistema (squircle do macOS, iOS com versões clara, escura e tingida).
- Ilustrações para estados vazios, onboarding e erros, na linguagem da identidade aprovada.
- O agente de design cria ícones por código (SVG) e imagens por renderização no Blender sem interface; imagens geradas por IA externas só com aprovação do mantenedor e com licença clara.

## Telas e fluxos

Esta lista diz o que cada tela resolve, não como ela se parece.

| Tela | O que resolve |
| --- | --- |
| Abertura | Marca e carregamento |
| Onboarding | CLIs detectadas, modo time ou único, time sugerido, primeiro repositório, idioma e tema, coleta anônima de uso (P14) |
| Workspace | Lista de repositórios na barra lateral, com status, aprovações e disco |
| Time do repositório | Quem está trabalhando em quê, o estado de cada bot e o caminho para a conversa dele. Pode ser parte de outra tela |
| Conversa | Chat com orquestrador ou com um bot, eventos de ferramenta recolhíveis, menções a bots com @, com o código, o diff, o PR e a issue da tarefa à mão |
| Quadro de tarefas | Tarefas por estado, dono e dependências |
| Fila de aprovações | Cartões com comando ou diff, risco e ações |
| Revisão de merge | Diff, resultado dos gates, notas dos revisores e do juiz, botão aprovar |
| Editor de bot | Papel, instruções, capacidades, CLI, modelo, autonomia |
| Memória | Busca, edição, origem, fixar e apagar |
| Disco | Uso por bot, repositório e app; limpeza |
| Dispositivos | QR de pareamento, dispositivos conectados, revogar (fase 2) |
| Patrocínio | Valores sugeridos, valor livre, empresas patrocinadoras |
| Configurações | CLIs, limites, política de merge, idioma, tema, atualizações, Privacidade (coleta anônima e erros: ligar, desligar e ver o que foi enviado), avisos no iPhone com o app fechado (fase 2) |
| Capacidades | Skills nativas e6-\* (só leitura), skills próprias e de plugins, e o que cada bot recebe |
| Marketplace (1.1) | Busca, filtros por tipo e categoria, cartões de plugin e de bots prontos com selo de confiança |
| Detalhe do plugin (1.1) | Itens incluídos, permissões com risco, segredos pedidos, concessão por bot, atualização com diferença de permissões, remover |
| Adicionar conector (1.0) | Colar o endereço, testar, entrar pelo navegador ou informar a chave, revisar as ferramentas e conceder a bots |
| Adicionar skill (1.0) | Colar o link do GitHub, ver o SKILL.md e os scripts, instalar fixada no commit; ou escolher skills que já estão nas CLIs |

**Tela de coleta anônima no onboarding (P14).** Um passo próprio, antes da última tela, com o interruptor já ligado e um botão Continuar. Nada é enviado antes de a pessoa continuar. Texto sugerido para o agente de design ajustar:

- **pt-BR:** “Ajude a melhorar o E6 Code. Com a coleta anônima ligada, o E6 envia contagens de uso e de desempenho e os erros que acontecerem no app (só o tipo e onde ocorreu no código do E6, nunca a mensagem), sem código, conversas, nomes de repositório ou dados pessoais. Junto vai um número aleatório que muda todo mês, só para contarmos quantas instalações estão em uso. Isso mostra o que funciona e o que precisa melhorar. Você pode ligar ou desligar quando quiser em Configurações > Privacidade.”
- **en:** “Help improve E6 Code. With anonymous usage data on, E6 sends usage and performance counts and the errors that happen in the app (only their type and where in E6’s code, never the message), never code, conversations, repository names or personal data. It also sends a random number that changes every month, only so we can count how many installations are in use. It shows us what works and what needs fixing. You can turn it on or off anytime in Settings > Privacy.”

Um link “Ver o que é enviado” abre a lista de eventos, com o número mensal atual e uma frase simples dizendo que ele é aleatório, muda todo mês, não vem de nenhum dado da pessoa ou da máquina e só serve para contar instalações (P41, P43), e com um exemplo de erro como ele é enviado, para mostrar que a mensagem não vai (P44). A tela Privacidade das configurações repete o texto, o interruptor e o registro dos últimos 30 dias.

Em nenhum texto do app ou do site o E6 Code é chamado de “open source”; o termo é “código aberto para consulta e uso” (en: “source-available”), por causa da licença FSL (P15).

**Tickets e revisão de PR (decidido em 22/12; detalhes de tela são premissa).** Telas novas da 1.0, todas com os mesmos tokens, componentes e movimento do resto do app (RF-TKT, RF-REV):

- **Integrações** (Configurações): um cartão por serviço (GitHub, Jira, Linear, Bitbucket) com o estado do login, o que cada login permite em palavras simples, a lista de repositórios, projetos e times observados (P48), o mapeamento de projeto para repositório (P60), os limites (P49), a opção de rodar em segundo plano (P50) e, por repositório, o modo de merge (local ou PR), abrir PR sem perguntar (desligado) e revisão de PR (desligada). No login do GitHub, o código do device flow aparece grande, com botão de copiar e o botão que abre a página oficial.
- **Caixa de tickets**: lista com a chave, o título, a origem (ícone do serviço), o estado do ciclo como uma barra de etapas (análise, implementação, PR, pipeline, DEV, merge, deploy) e os bots trabalhando; filtros por estado e por serviço; fila de espera quando os limites estão cheios. Ticket marcado como suspeito mostra o aviso em destaque e espera um clique.
- **Conversa do ticket**: a conversa do orquestrador para aquele ticket, com o texto do ticket num bloco com moldura de “conteúdo de fora” (cor e ícone próprios, nunca parecido com uma mensagem do E6), os bots do ticket com o estado de cada um e as ações pausar, retomar, cancelar e só analisar.
- **Cartão “Abrir o PR”** (o ok do ticket): resumo, diff, gates, título e texto do PR editáveis e uma frase fixa sobre o que o ok cobre: “Envia a branch e6/\<chave>, abre este PR e deixa o E6 corrigir a pipeline nele sem perguntar de novo. Merge e qualquer outra branch continuam pedindo aprovação.” Botão principal “Abrir PR”.
- **Pipeline e deploy**: linha do tempo dos checks com o job que falhou, a tentativa atual de correção (por exemplo 1 de 3) e, depois do merge, o deploy por ambiente.
- **Cartão de sugestão de rollback**: cor de atenção, as evidências (job, status do deploy, teste de saúde) e as opções lado a lado (preparar PR de reversão, abrir a página do deploy anterior, avisar o time). Nenhuma opção executa sem confirmação. Também vira notificação do macOS.
- **Revisão de PR**: diff com os achados presos às linhas, cada achado com gravidade, explicação e o comentário sugerido editável, caixa para escolher, e no rodapé a escolha entre Comentar, Pedir mudanças e Aprovar, mostrando o texto final antes do botão “Publicar no GitHub” ou “Publicar no Bitbucket”. Se o PR mudou desde a revisão, o rodapé avisa e oferece revisar de novo.
- **Barra de menus**: com o segundo plano ligado, um ícone mostra quantos tickets e revisões estão esperando por você.

**Layout do desktop (em aberto).** Já está decidido que conversa, código e diff, pull requests e issues vêm primeiro, e os bots, por último.

Ponto de partida, ainda não aprovado: com uma tarefa aberta, conversa e código lado a lado, em painéis redimensionáveis; repositórios e tarefas numa barra lateral que recolhe; PR, testes, terminal e ticket no mesmo lugar do código; a fila de aprovações de todos os repositórios aberta por atalho; e o diff também em tela cheia. Uma ideia mais prática pode substituir esta, se for defendida pelo caminho do usuário descrito acima.

No iPhone (fase 2), uma coluna só, com a navegação em abas inferiores. Atalhos: ⌘K paleta de comandos, ⌘1 a ⌘9 repositórios, ⌘⇧A fila de aprovações, ⌘Enter enviar.

## Texto e idiomas

- Inglês e pt-BR desde a v1, com i18next, namespaces por área e plurais ICU. Nenhum texto fixo em componente (RNF-UX-03); o lint falha se encontrar.
- Layout preparado para textos 30% mais longos que o inglês.
- Datas, números e tamanhos de arquivo formatados pelo idioma escolhido.
- Voz: direta, calma, sem jargão desnecessário. Erros dizem o que aconteceu e o próximo passo.

## Acessibilidade

- WCAG 2.2 AA nos dois temas, checado por script de contraste e por axe nos testes de componente.
- Tudo operável por teclado, com ordem de foco lógica.
- O estado de cada bot é lido por leitor de tela, e todo objeto 3D que informa algo tem equivalente em texto.
- Avisos importantes (aprovação, erro) também por texto, nunca só por cor ou animação.

## Entregáveis do agente de design

- [ ] Tela principal no novo layout, aprovada pelo mantenedor antes das outras
- [ ] Bots aprovados em tamanho real, dentro da conversa e da lista, com os sete estados
- [ ] Identidade: logo e paleta
- [ ] Tokens finais (JSON) com contraste verificado nos dois temas
- [ ] Conjunto de ícones da v1
- [ ] Ícone do app para macOS e iOS
- [ ] Sequência de abertura e botões com efeito
- [ ] Objetos 3D dos lugares que o protótipo aprovado definir
- [ ] Biblioteca de componentes com estados e variantes
- [ ] Ilustrações de onboarding, estados vazios e erros
- [ ] Imagens para a landing page e redes sociais

* [ ] Telas de marketplace e de detalhe do plugin, selos de confiança e ícones dos tipos de item (versão 1.1)
