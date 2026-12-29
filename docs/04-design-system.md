# E6 Code — Design system e UX

Versão de 24/12/2026

> Códigos como P15 ou L4 apontam para o registro interno de decisões do projeto, que não faz parte deste repositório.

A referência de design do E6 Code está em dois documentos:

- **[Decisões de design](design/decisions.md)**: a aparência aprovada. Cores, luz, tipografia, espaços, botões, movimento, abertura, bots, layout, atalhos e o que foi recusado, com as [capturas](design/screens/).
- **Este documento**: o que cada tela resolve, os textos obrigatórios, os componentes, o orçamento de 3D, os idiomas e a acessibilidade.

Na aparência, vale sempre o documento de decisões. As direções que estavam aqui até 23/12/2026 (treliça hexagonal, aurora e órbita, com palco 3D) foram recusadas. Todo efeito tem orçamento de performance e respeita a preferência de movimento reduzido.

## Identidade

O nome E6 sugere simetria e encaixe: agentes diferentes que se encaixam num todo. A identidade aprovada junta uma galáxia azul em espiral que forma um 6, superfícies planas e bots de feltro com olhos. A galáxia é o ícone do app e a abertura; os arquivos finais, o símbolo de uma cor e o logotipo estão em `assets/brand/`, e as regras de uso em `docs/design/decisions.md`.

Entregáveis da identidade: logo (símbolo e logotipo), ícone do app para macOS e iOS (e depois Windows, Linux e Android), favicon, imagens para redes sociais, guia curto de uso da marca. Nada pode copiar ou lembrar marcas, personagens ou obras existentes.

## Princípios visuais

Os cinco princípios estão nas [decisões de design](design/decisions.md#princípios). Somam-se a eles:

1. **Rápido é bonito.** Se um efeito derruba o frame rate, ele perde.
2. **Acabamento de produto pronto.** Componentes de qualidade e visual moderno em toda tela, também nos estados vazios, nos avisos e nos erros.
3. **Imagem ou objeto 3D quando ajuda.** Uma tela pode usar uma ilustração ou um objeto 3D para explicar algo ou dar identidade a um momento raro. Nunca atrás de texto ou código, nunca disputando a atenção com a conversa.

## Tokens

- Vivem em `packages/ui/tokens`, como CSS variables geradas de um arquivo único (JSON) e exportadas também para TypeScript e para os shaders.
- Os valores aprovados estão nas decisões de design: [cores](design/decisions.md#cores), [tipografia](design/decisions.md#tipografia), [espaços, raios e controles](design/decisions.md#espaços-raios-e-controles) e [movimento](design/decisions.md#movimento).
- Cores em OKLCH, que mantém o brilho percebido estável entre tons.
- Contraste mínimo AA verificado por script no CI, nos dois temas.
- As cores dos bots são testadas para daltonismo (deuteranopia, protanopia, tritanopia). Cor nunca é o único sinal: a silhueta diz o papel e o texto repete o estado.

## Movimento

Tempos, curva, abertura e gestos dos bots estão nas [decisões de design](design/decisions.md#movimento).

- **Abertura:** cerca de 2 s na primeira vez e 0,6 s nas seguintes (RNF-PRF-01), pode ser pulada com qualquer tecla e nunca atrasa o carregamento real.
- **Movimento reduzido:** transições de no máximo 120 ms, sem abertura e sem efeito contínuo.
- **Plugin concedido a um bot (1.1):** o desenho desse momento é feito junto com as telas do marketplace.

## Componentes

Tipos e estados dos botões estão nas [decisões de design](design/decisions.md#botões). Primitivos acessíveis vêm do Radix UI; o estilo é próprio. Todo componente respeita o foco do teclado (anel visível de 2 px), os estados desabilitado e carregando, e o movimento reduzido.

Inventário: botão, ícone-botão, campo de texto, área de prompt com anexos e menções a bots, seletor, seletor de CLI com modelo e esforço, toggle, abas, menu, paleta de comandos (⌘K), diálogo, folha lateral, toast, pedido de aprovação, linha de tarefa, visualizador de diff, bloco de código, linha do tempo de eventos, bot, medidor de disco, gráfico de uso, QR code de pareamento, cartão de patrocínio, cartão de plugin, selo de confiança (Oficial, Verificado, Comunidade), lista de permissões com risco, estado de login do conector, cartão de sugestão de conector na conversa (1.1).

## 3D

Na 1.0, a única cena 3D ao vivo é a galáxia da primeira abertura do app, descrita nas [decisões de design](design/decisions.md#abertura-do-app). A abertura de todo dia é uma imagem. Não há palco do time nem bots em 3D. Se outra tela precisar de um objeto 3D, a preferência é uma imagem renderizada dele; uma cena ao vivo passa pela mesma aprovação de tela e pelo mesmo orçamento.

Durante o uso, não há luz de fundo. A luz aparece só na abertura e enquanto a pessoa segura para aprovar, como descrito nas [decisões de design](design/decisions.md#luz).

**Pipeline de assets**, para objetos modelados:

1. Modelagem e animação no Blender, arquivos .blend versionados em `assets/source` com Git LFS.
2. Exportação por script Python do Blender sem interface (`blender -b -P export.py`) para glTF.
3. Otimização com gltf-transform: meshopt, texturas KTX2, remoção de dados não usados.
4. Validação no CI: tamanho, número de triângulos e de draw calls dentro do orçamento.

| Orçamento | Valor |
| --- | --- |
| Objeto 3D (com animações) | até 400 KB compactado, até 15 mil triângulos |
| Cena completa | até 8 MB de assets, até 150 draw calls |
| Texturas | KTX2, até 1024 px no desktop e 512 px no iPhone |
| Frame | 16,6 ms a 60 fps; meta de 8,3 ms em telas de 120 Hz |

**Performance**: desenho sob demanda (`frameloop="demand"` quando a cena usa React Three Fiber), DPR adaptativo, descarte de geometrias e texturas ao sair da cena, cena pausada quando a janela não está visível. Se a GPU for fraca ou o movimento reduzido estiver ligado, entra uma imagem parada no lugar da cena.

## Ícones e imagens

- Conjunto próprio de ícones em SVG, grade de 24 px, traço de 1,5 px, cantos arredondados, exportados como componentes React.
- Ícone do app nos formatos de cada sistema (squircle do macOS, iOS com versões clara, escura e tingida).
- Ilustrações para estados vazios, onboarding e erros, na mesma linguagem do app: o feltro dos bots, a luz e as cores aprovadas.
- Os ícones são feitos por código (SVG). As imagens podem ser renderizadas no Blender ou geradas por IA (liberado pelo mantenedor em 24/12/2026). Cada imagem é aprovada com a tela em que aparece, e a origem e a licença ficam registradas.

## Telas e fluxos

| Tela | O que resolve |
| --- | --- |
| Abertura | Marca e carregamento |
| Onboarding | CLIs detectadas, modo time ou único, time sugerido com CLI, modelo e esforço, primeiro repositório, idioma e tema, coleta anônima de uso (P14) |
| Workspace | Lista de repositórios na barra lateral, com status, aprovações e disco |
| Time | Os bots da tarefa aberta, na barra lateral, com o estado de cada um; os detalhes de um bot abrem à direita |
| Conversa | Chat com orquestrador ou com um bot, eventos de ferramenta recolhíveis, menções a bots com @, troca de modelo e esforço, busca nas conversas (RF-ORQ-07) |
| Plano | Aba da tarefa: etapas com estado, dono e dependências (RF-ORQ-01) |
| Fila de aprovações | Pedidos com comando ou diff, risco e ações |
| Revisão de merge | Diff, resultado dos gates, notas dos revisores e do juiz, conflito quando houver, botão aprovar |
| Editor de bot | Papel, instruções, capacidades, CLI, modelo, esforço, autonomia |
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
- **Caixa de tickets**: lista com a chave, o título, a origem (ícone do serviço), o estado do ciclo como uma barra de etapas (análise, código, PR, pipeline, DEV, merge, deploy) e os bots trabalhando; filtros por estado e por serviço; fila de espera quando os limites estão cheios. Ticket marcado como suspeito mostra o aviso em destaque e espera um clique.
- **Conversa do ticket**: a conversa do orquestrador para aquele ticket, com o texto do ticket num bloco com moldura de “conteúdo de fora” (cor e ícone próprios, nunca parecido com uma mensagem do E6), o time da tarefa e as ações pausar, retomar, cancelar e só analisar.
- **Cartão “Abrir o PR”** (o ok do ticket): resumo, diff, gates, título e texto do PR editáveis e a lista “O ok vale para”, com tudo o que ele libera naquele ticket: enviar a branch, abrir o PR, comentar o link do PR no ticket, mudar o estado do ticket e corrigir a pipeline desse PR sem perguntar de novo. Logo abaixo, “Ainda pede ok” diz: merge e qualquer outra branch. Botão “Abrir PR”.
- **Pipeline e deploy**: linha do tempo dos checks com o job que falhou, a tentativa atual de correção (por exemplo 1 de 3) e, depois do merge, o deploy por ambiente.
- **Cartão de sugestão de rollback**: cor de atenção, as evidências (job, status do deploy, teste de saúde) e as opções em lista, cada uma com o seu efeito: voltar ao deploy anterior pela página dele, que é a sugestão, ou preparar o PR que desfaz. “Deixar como está” e “Avisar o time” ficam nos botões. Nenhuma opção executa sem confirmação. Também vira notificação do macOS.
- **Revisão de PR**: diff com os achados presos às linhas, cada achado com gravidade, explicação e o comentário sugerido editável, caixa para escolher, e no rodapé a escolha entre Comentar, Pedir mudanças e Aprovar, mostrando o texto final antes do botão “Publicar no GitHub” ou “Publicar no Bitbucket”. Se o PR mudou desde a revisão, o rodapé avisa e oferece revisar de novo.
- **Barra de menus**: com o segundo plano ligado, um ícone mostra quantos pedidos estão esperando por você.

O [layout do desktop](design/decisions.md#layout) e os [atalhos](design/decisions.md#atalhos) estão nas decisões de design. No iPhone (fase 2), a navegação vai para abas inferiores; o desenho é feito naquela fase.

## Texto e idiomas

- Inglês e pt-BR desde a v1, com i18next, namespaces por área e plurais ICU. Nenhum texto fixo em componente (RNF-UX-03); o lint falha se encontrar.
- Layout preparado para textos 30% mais longos que o inglês.
- Datas, números e tamanhos de arquivo formatados pelo idioma escolhido.
- Voz: direta, calma, sem jargão desnecessário. Erros dizem o que aconteceu e o próximo passo.

## Acessibilidade

- WCAG 2.2 AA nos dois temas, checado por script de contraste e por axe nos testes de componente.
- Tudo operável por teclado, com ordem de foco lógica.
- O estado de cada bot está sempre em texto, lido por leitor de tela. Imagens e objetos 3D decorativos ficam fora da leitura.
- Avisos importantes (aprovação, erro) também por texto, nunca só por cor ou animação.

## Entregáveis do agente de design

- [x] Direção visual, cores, luz, tipografia, botões, bots e movimento aprovados (P0-1 e P0-2)
- [x] Telas da 1.0, desenho do ícone e abertura aprovados em três rodadas (P0-5)
- [x] Logo, arquivos finais do ícone do app para macOS, símbolo de uma cor e conjunto de ícones da v1, em `assets/brand/` e `assets/icons/` (P0-6)
- [ ] Tokens finais (JSON) com contraste verificado nos dois temas
- [ ] Ícone do app para iOS (fase 2)
- [ ] Biblioteca de componentes com estados e variantes
- [ ] Ilustrações de onboarding, estados vazios e erros
- [ ] Imagens para a landing page e redes sociais

* [ ] Telas de marketplace e de detalhe do plugin, selos de confiança e ícones dos tipos de item (versão 1.1)
