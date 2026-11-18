# Guia de Estilo Visual — Mestre

Este documento define a identidade visual do Mestre. O aplicativo pertence à mesma família do Gamefic, mas com personalidade editorial, adequada à leitura e ao estudo de idiomas. Os valores exatos e a fonte da verdade são os arquivos em `app/ui/theme/` (`theme.slint`, `spacing.slint`, `typography.slint`).

## Princípios

1. **A leitura é a protagonista.** Pesquisa e verbetes ocupam o centro da interface; todo o resto é apoio.
2. **Menos é mais.** Nada de excesso de cards, botões decorativos ou informações concorrendo pela atenção.
3. **Omissão elegante.** Seções sem informação disponível simplesmente não aparecem — nunca se exibe "vazio" como se fosse obrigatório.
4. **Sem conteúdo fictício.** Funcionalidades não implementadas exibem o estado vazio padrão.
5. **Animações discretas e rápidas** (150 ms para hover/transições de elementos, 300 ms para troca de página e pílula de navegação, easing `ease-out`). Nada que atrapalhe o uso.

## Famílias de cor (tema)

O tema é centralizado em `app/ui/theme/theme.slint` e tem **cinco famílias** selecionáveis em Configurações → Aparência (preferência `familia`, key `familia` no banco pessoal). O modo escuro é derivado da família ativa. O acento padrão das famílias escuras é o ciano do Gamefic; o acento profundo é usado em hover/press.

| Função (token) | Escura (padrão escura) | Clara (padrão clara) |
|---|---|---|
| Fundo da janela (`window-bg`) | `#061a32` | `#ffffff` |
| Barra lateral (`sidebar-bg`) | `#05162d` | `#fbfcfe` |
| Área de conteúdo (`page-bg`) | `#07203b` | `#f9fbfe` |
| Cards (`card-bg`) | `#09233f` | `#e9f4fd` |
| Cards em destaque (`card-bg-highlight`) | `#0c3253` | `#d7eefc` |
| Hover de navegação (`nav-hover`) | `#102e49` | `#edf6fc` |
| Borda (`card-border`) | `#1a3e5e` | `#d5e8f5` |
| Separador (`separator`) | `#193552` | `#e7eef4` |
| Texto principal (`text-main`) | `#f4f8ff` | `#09295d` |
| Texto secundário (`text-muted`) | `#a8c6da` | `#35658c` |
| Destaque (`accent`) | `#16d3e8` | `#0799df` |
| Destaque profundo (`accent-deep`) | `#087fc7` | `#056ba8` |

As demais famílias (Vinho, Verde-escura e Rosa-clara) seguem a mesma estrutura de tokens em `theme.slint`; não introduzir cores fora dos tokens. Erro/aviso/sucesso seguem `Theme.danger`/`Theme.warning`/`Theme.success`.

### Efeito de vidro

Opcional, desligado por padrão (preferência `glass`, interruptor em Configurações → Aparência). Com o vidro ligado, as superfícies pintam com alfa de 68% e o blur de fundo vem do compositor (Wayland `ext-background-effect-v1` ou propriedade do KWin no X11). Sem compositor adequado, o blur é ignorado e resta a transparência — a interface nunca deixa de ser legível: textos, ícones e acentos são sólidos. Não usar gradientes translúcidos.

## Tipografia

Inter, embutida a partir de `app/assets/fonts/` (SIL OFL, pesos 400/500/600/700/800), independente das fontes do sistema. Definida em `app/ui/theme/typography.slint`; os tamanhos escalam pela preferência de tamanho da fonte (Pequeno 0.85 · Médio 1.0 · Grande 1.15 · Muito grande 1.35).

| Token | Tamanho base (Médio) | Uso |
|-------|---------|-----|
| `font-xs` | 13px | Badges e etiquetas |
| `font-sm` | 14px | Notas, metadados |
| `font-md` | 16px | Corpo padrão |
| `font-lg` | 18px | Títulos de seção, nome do app |
| `font-xl` | 22px | Subtítulos, palavra destacada |
| `font-title` | 28px | Título de tela |
| `font-display` | 34px | Título de página (Início, Configurações…) |

Regra: todo texto visível usa `font-family: "Inter"`; nenhum widget com fonte própria fixa (os widgets do std-widgets foram substituídos onde isso importava).

## Espaçamento e raios

Definidos em `app/ui/theme/spacing.slint`.

- Espaçamentos: 4 / 8 / 12 / 16 / 24 / 32 px.
- Raios (escala da família Gamefic): janela `radius-window` 18 · cards `radius-card` 22 · modais/menus `radius-modal` 26 · navegação e cartões secundários `radius-nav`/`radius-secondary` 14 · botões `radius-button` 22 · chips e controles `radius-chip`/`radius-control` 8 · pílulas `radius-full`.
- Compatibilidade com componentes antigos ainda expõe `radius-sm` 6, `radius-md` 10 e `radius-lg` 16; prefira os da escala Gamefic em código novo.
- Durações: `transition-quick` 120ms · `transition-standard` 150ms · `transition-page`/`transition-gentle` 300ms.
- Sidebar: 236px expandida / 64px recolhida (alarga proporcionalmente com a escala da fonte). Barra superior: 60px. Janela preferencial: 1220×780.

## Componentes

- **Card** (`components/card.slint`): padrão AppCard — raio 22px, borda 1px que vai a 2px com o acento no hover interativo, sombra vertical de 7px (blur 12 → 19px no hover), transição de 150ms. Contêiner padrão de conteúdo.
- **EmptyState** (`components/empty-state.slint`): título + descrição + etiqueta de fase. Usado sempre que uma funcionalidade ainda não existe.
- **Ícones** (`components/icons.slint`): vetoriais, viewBox 24×24, traço 1.8px, sem preenchimento. Herdam a cor do contexto via `stroke`.
- **Sidebar**: itens de 52px, raio de navegação de 14px, ícones de 22px; item ativo com destaque no token `active-menu` (pílula saturada) e texto/ícone brancos; a pílula **desliza entre os itens em 300ms** (ease-out). Itens inativos usam `text-main`/`text-muted` com hover `nav-hover`.
- **Botões de ação** (`components/action-button.slint`): primário (acento da família, texto branco), secundário (fundo discreto e borda fina), perigo (vermelho); estados normal/hover/pressionado/desabilitado; raio 22px.
- **TitleBar** (`components/title-bar.slint`): barra de título própria da janela sem moldura — título centrado, botões minimizar/maximizar/fechar, arraste e duplo clique para maximizar/restaurar.
- **EmptyState** e demais componentes de estado seguem os tokens; nunca usar cores cruas.

## Ícones

Sistema de traço uniforme, desenhado à mão em SVG-path dentro do Slint (sem dependências externas). Novos ícones devem seguir o mesmo padrão: viewBox 24×24, traço 1.8px, formas simples e legíveis em 16–22px.
