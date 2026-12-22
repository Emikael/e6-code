# E6 Code — Design system e UX

Versão de 22/12/2026

> Códigos como P15 ou L4 apontam para o registro interno de decisões do projeto, que não faz parte deste repositório.

O E6 Code ganha uma identidade visual nova, com temas claro e escuro, movimento leve e objetos 3D detalhados feitos em código (shaders no React Three Fiber) e em Blender (modelos glTF otimizados). Todo efeito tem orçamento de performance e respeita a preferência de movimento reduzido. Este documento é a referência do agente de design e do agente de frontend.

## Identidade

O nome E6 sugere simetria e encaixe (E6 também é um grupo de simetria excepcional da matemática). A identidade parte daí: agentes diferentes que se encaixam num todo. O agente de design explora três direções e apresenta as três ao mantenedor antes de fechar.

| Direção | Ideia | Formas e materiais | Sensação |
| --- | --- | --- | --- |
| A. Treliça hexagonal (ponto de partida sugerido) | Cada bot é uma célula de uma estrutura que cresce | Hexágonos, cristal, vidro fosco, arestas com luz | Precisão, engenharia, time |
| B. Aurora | Inteligência como luz em movimento | Gradientes fluidos, partículas, brilho suave | Leveza, criatividade |
| C. Órbita | Bots orbitam um núcleo, o orquestrador | Esferas, anéis, trilhas de luz | Coordenação, foco |

Entregáveis da identidade: logo (símbolo e logotipo), ícone do app para macOS e iOS (e depois Windows, Linux e Android), favicon, imagens para redes sociais, guia curto de uso da marca. Nada pode copiar ou lembrar marcas, personagens ou obras existentes.

## Princípios visuais

1. **Profundidade com propósito.** O 3D mostra estado (quem está trabalhando, quem espera, o que precisa do usuário), não só enfeita.
2. **Leve.** Superfícies de vidro, muito espaço, poucas cores fortes. A cor forte é reservada para o que pede ação.
3. **Vivo, mas calmo.** Movimento contínuo e sutil em repouso; movimento marcante só em momentos de mudança de estado.
4. **Legível primeiro.** Código, diffs e conversas sempre em superfícies planas e de alto contraste; o 3D fica no palco, nunca atrás de texto longo.
5. **Rápido é bonito.** Se um efeito derruba o frame rate, ele perde.

## Tokens

Tokens vivem em `packages/ui/tokens` como CSS variables geradas de um arquivo único (JSON) e exportadas também para TypeScript e para os shaders (uniformes de cor). Cores em OKLCH, que mantém o brilho percebido estável entre tons.

### Cor semântica

Valores iniciais para o agente de design ajustar; contraste mínimo AA verificado por script no CI.

| Token | Escuro | Claro | Uso |
| --- | --- | --- | --- |
| `bg.canvas` | oklch(0.16 0.02 265) | oklch(0.98 0.005 265) | Fundo do app e do palco 3D |
| `bg.surface` | oklch(0.21 0.02 265 / 0.72) | oklch(1 0 0 / 0.72) | Painéis de vidro |
| `bg.elevated` | oklch(0.25 0.02 265) | oklch(1 0 0) | Menus, diálogos |
| `fg.primary` | oklch(0.96 0.01 265) | oklch(0.22 0.02 265) | Texto principal |
| `fg.secondary` | oklch(0.75 0.02 265) | oklch(0.45 0.02 265) | Texto de apoio |
| `accent` | oklch(0.78 0.16 200) | oklch(0.55 0.17 200) | Ação principal, foco |
| `accent.glow` | oklch(0.82 0.18 200 / 0.6) | oklch(0.6 0.18 200 / 0.35) | Brilhos e bordas animadas |
| `status.attention` | oklch(0.82 0.15 85) | oklch(0.62 0.15 75) | Aprovação pendente |
| `status.success` | oklch(0.8 0.15 155) | oklch(0.55 0.15 155) | Gates verdes, merge |
| `status.danger` | oklch(0.7 0.19 25) | oklch(0.55 0.2 25) | Erro, risco alto |
| `border.subtle` | oklch(1 0 0 / 0.08) | oklch(0 0 0 / 0.08) | Linhas finas |

**Cores de bots**: 8 matizes distintos para identificar bots no 3D, nos avatares e nas conversas, testados para daltonismo (deuteranopia, protanopia, tritanopia). Cor nunca é o único sinal: cada bot também tem forma de acessório e iniciais.

### Tipografia, espaço e forma

| Token | Valor inicial |
| --- | --- |
| Fonte de interface | Geist (variável), licença aberta (P16) |
| Fonte de código | Geist Mono |
| Escala | 12 · 13 · 14 (base) · 16 · 20 · 24 · 32 · 48 px |
| Espaçamento | Base 4 px: 4 · 8 · 12 · 16 · 24 · 32 · 48 · 64 |
| Raios | 6 (controles) · 10 (cartões) · 16 (painéis) · 999 (pílulas) |
| Vidro | blur 24 px, saturação 140%, ruído de 2% para evitar banding |
| Elevação | 3 níveis de sombra + brilho de borda no tema escuro |

### Movimento

| Token | Valor | Uso |
| --- | --- | --- |
| `motion.instant` | 80 ms | Hover, foco |
| `motion.quick` | 160 ms | Botões, toggles |
| `motion.base` | 240 ms | Painéis, listas |
| `motion.expressive` | 480 ms | Mudança de tela, chegada de bot |
| `spring.snappy` | rigidez 420, amortecimento 32 | Elementos interativos |
| `spring.soft` | rigidez 180, amortecimento 24 | Painéis e câmera |
| `ease.out` | cubic-bezier(0.2, 0.8, 0.2, 1) | Entradas |

Com movimento reduzido ligado, transições viram fade de no máximo 120 ms, a câmera 3D não se move sozinha e efeitos contínuos param.

## Movimento e momentos marcantes

**Abertura do app (máximo 1,2 s, RNF-PRF-01)**

1. 0 a 300 ms: o símbolo E6 se monta a partir de células de luz sobre o fundo.
2. 300 a 800 ms: as células se abrem como uma treliça e viram o palco do time; os bots do último repositório entram em suas posições.
3. 800 a 1.200 ms: painéis de vidro deslizam para os lados e a interface fica interativa. A abertura pode ser pulada com qualquer tecla e nunca atrasa o carregamento real: ela roda enquanto o núcleo conecta.

**Outros momentos**

- **Bot nasce**: o orquestrador emite uma célula que se expande no novo bot, com a cor dele.
- **Bot fala com bot**: um feixe de luz curto viaja de um ao outro; a mensagem aparece no painel de conversa.
- **Aprovação pendente**: uma esfera âmbar flutua sobre o bot e pulsa devagar; o ícone da barra de menu mostra o contador.
- **Merge concluído**: as células do worktree se fundem à estrutura principal, com brilho verde curto.
- **Erro**: o bot fica opaco e com contorno vermelho, sem tremer a tela.
- Plugin concedido a um bot (1.1): um anel de luz com a cor do plugin envolve o bot por 1 segundo e o ícone do plugin fica no acessório dele.

## Botões e componentes

| Variante | Efeito | Quando usar |
| --- | --- | --- |
| Primário | Borda com gradiente cônico animado (shader ou CSS), leve atração magnética ao cursor, brilho que segue o mouse, afundamento de 1 px ao clicar | Uma ação principal por tela |
| Secundário | Vidro com borda fina que acende no hover | Ações comuns |
| Fantasma | Só texto e ícone, fundo aparece no hover | Barras de ferramentas |
| Perigo | Vermelho, confirmação segurando o botão por 600 ms com anel de progresso | Apagar, recusar merge, limpar disco |
| Aprovar | Verde com check que se desenha ao confirmar | Fila de aprovações |

Efeitos respeitam foco do teclado (anel de foco visível de 2 px), estados desabilitado e carregando, e movimento reduzido. Primitivos acessíveis vêm do Radix UI; o estilo é próprio.

Inventário de componentes: botão, ícone-botão, campo de texto, área de prompt com anexos e menções a bots, seletor, toggle, abas, menu, paleta de comandos (⌘K), diálogo, folha lateral, toast, cartão de aprovação, cartão de tarefa, visualizador de diff, bloco de código, linha do tempo de eventos, avatar de bot 2D, medidor de disco, gráfico de uso, QR code de pareamento, cartão de patrocínio, cartão de plugin, selo de confiança (Oficial, Verificado, Comunidade), lista de permissões com risco, estado de login do conector, cartão de sugestão de conector na conversa (1.1).

## 3D

**Pilha**: React Three Fiber, drei, @react-three/postprocessing (bloom suave, SMAA), shaders GLSL próprios em `packages/three/shaders`.

**Bots**: cada bot é um personagem abstrato, sem rosto humano, montado de um corpo base (forma de cristal hexagonal) mais um acessório por papel (arquiteto: compasso de luz; QA: lente; segurança: escudo; design: prisma; backend: engrenagens; frontend: moldura). Estados com animação própria: ocioso, pensando, trabalhando, esperando aprovação, travado, erro e concluído. A cor do bot entra como uniforme do shader.

**Palco do time**: cena principal do repositório, com o orquestrador no centro e os bots ao redor; clicar num bot abre a conversa dele. No modo agente único, o palco mostra só o orquestrador, com espaço visível para outros bots sugeridos.

**Pipeline de assets**

1. Modelagem e animação no Blender, arquivos .blend versionados em `assets/source` com Git LFS.
2. Exportação por script Python do Blender sem interface (`blender -b -P export.py`) para glTF.
3. Otimização com gltf-transform: meshopt, texturas KTX2, remoção de dados não usados.
4. Validação no CI: tamanho, número de triângulos e de draw calls dentro do orçamento.

| Orçamento | Valor |
| --- | --- |
| Modelo de bot (com animações) | até 400 KB compactado, até 15 mil triângulos |
| Cena completa do time | até 8 MB de assets, até 150 draw calls |
| Texturas | KTX2, até 1024 px no desktop e 512 px no iPhone |
| Frame | 16,6 ms a 60 fps; meta de 8,3 ms em telas de 120 Hz |

**Performance**: `frameloop="demand"` com invalidação por evento, DPR adaptativo e `PerformanceMonitor` reduzindo pós-processamento quando o frame passa do limite, instancing para partículas e células, LOD nos bots, descarte de geometrias e texturas ao sair da cena, cena pausada quando a janela não está visível. Se a GPU for fraca ou o movimento reduzido estiver ligado, o palco vira uma versão 2D com avatares estáticos.

## Ícones e imagens

- Conjunto próprio de ícones em SVG, grade de 24 px, traço de 1,5 px, cantos arredondados, exportados como componentes React.
- Ícone do app nos formatos de cada sistema (squircle do macOS, iOS com versões clara, escura e tingida).
- Ilustrações para estados vazios, onboarding e erros, renderizadas a partir das mesmas cenas 3D para manter a linguagem.
- O agente de design cria ícones por código (SVG) e imagens por renderização no Blender sem interface; imagens geradas por IA externas só com aprovação do mantenedor e com licença clara.

## Telas e fluxos

| Tela | O que resolve |
| --- | --- |
| Abertura | Marca e carregamento |
| Onboarding | CLIs detectadas, modo time ou único, time sugerido, primeiro repositório, idioma e tema, coleta anônima de uso (P14) |
| Workspace | Lista de repositórios na barra lateral, com status, aprovações e disco |
| Palco do time | Cena 3D do repositório, com bots e estados |
| Conversa | Chat com orquestrador ou com um bot, eventos de ferramenta recolhíveis, menções a bots com @ |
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
- **Conversa do ticket**: a conversa do orquestrador para aquele ticket, com o texto do ticket num bloco com moldura de “conteúdo de fora” (cor e ícone próprios, nunca parecido com uma mensagem do E6), os bots no palco do time e as ações pausar, retomar, cancelar e só analisar.
- **Cartão “Abrir o PR”** (o ok do ticket): resumo, diff, gates, título e texto do PR editáveis e uma frase fixa sobre o que o ok cobre: “Envia a branch e6/\<chave>, abre este PR e deixa o E6 corrigir a pipeline nele sem perguntar de novo. Merge e qualquer outra branch continuam pedindo aprovação.” Botão principal “Abrir PR”.
- **Pipeline e deploy**: linha do tempo dos checks com o job que falhou, a tentativa atual de correção (por exemplo 1 de 3) e, depois do merge, o deploy por ambiente.
- **Cartão de sugestão de rollback**: cor de atenção, as evidências (job, status do deploy, teste de saúde) e as opções lado a lado (preparar PR de reversão, abrir a página do deploy anterior, avisar o time). Nenhuma opção executa sem confirmação. Também vira notificação do macOS.
- **Revisão de PR**: diff com os achados presos às linhas, cada achado com gravidade, explicação e o comentário sugerido editável, caixa para escolher, e no rodapé a escolha entre Comentar, Pedir mudanças e Aprovar, mostrando o texto final antes do botão “Publicar no GitHub” ou “Publicar no Bitbucket”. Se o PR mudou desde a revisão, o rodapé avisa e oferece revisar de novo.
- **Barra de menus**: com o segundo plano ligado, um ícone mostra quantos tickets e revisões estão esperando por você.

Layout do desktop: barra lateral de repositórios à esquerda, palco 3D ao centro, painel de conversa e detalhes à direita, redimensionável. No iPhone, o palco vira um cabeçalho compacto e a navegação vai para abas inferiores. Atalhos: ⌘K paleta de comandos, ⌘1 a ⌘9 repositórios, ⌘⇧A fila de aprovações, ⌘Enter enviar.

## Texto e idiomas

- Inglês e pt-BR desde a v1, com i18next, namespaces por área e plurais ICU. Nenhum texto fixo em componente (RNF-UX-03); o lint falha se encontrar.
- Layout preparado para textos 30% mais longos que o inglês.
- Datas, números e tamanhos de arquivo formatados pelo idioma escolhido.
- Voz: direta, calma, sem jargão desnecessário. Erros dizem o que aconteceu e o próximo passo.

## Acessibilidade

- WCAG 2.2 AA nos dois temas, checado por script de contraste e por axe nos testes de componente.
- Tudo operável por teclado, com ordem de foco lógica.
- O palco 3D tem equivalente acessível: lista de bots com estado, lida por leitor de tela.
- Avisos importantes (aprovação, erro) também por texto, nunca só por cor ou animação.

## Entregáveis do agente de design

- [ ] Três direções de identidade com logo, paleta e um quadro do palco 3D
- [ ] Tokens finais (JSON) com contraste verificado nos dois temas
- [ ] Conjunto de ícones da v1
- [ ] Ícone do app para macOS e iOS
- [ ] Modelo base do bot e 6 acessórios, com as 7 animações de estado
- [ ] Cena do palco e sequência de abertura
- [ ] Biblioteca de componentes com estados e variantes
- [ ] Ilustrações de onboarding, estados vazios e erros
- [ ] Imagens para a landing page e redes sociais

* [ ] Telas de marketplace e de detalhe do plugin, selos de confiança e ícones dos tipos de item (versão 1.1)
