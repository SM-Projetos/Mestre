# Guia de Estilo Visual — Mestre

Este documento define a identidade visual do Mestre. O aplicativo pertence à mesma família do Gamefic, mas com personalidade editorial, adequada à leitura e ao estudo de idiomas.

## Princípios

1. **A leitura é a protagonista.** Pesquisa e verbetes ocupam o centro da interface; todo o resto é apoio.
2. **Menos é mais.** Nada de excesso de cards, botões decorativos ou informações concorrendo pela atenção.
3. **Omissão elegante.** Seções sem informação disponível simplesmente não aparecem — nunca se exibe "vazio" como se fosse obrigatório.
4. **Sem conteúdo fictício.** Funcionalidades não implementadas exibem o estado vazio padrão com a fase de entrega.
5. **Animações discretas e rápidas** (150–200 ms, easing suave). Nada que atrapalhe o uso.

## Paleta

As cores são definidas exclusivamente em `app/ui/theme/colors.slint`.

### Tema claro

| Função | Cor | Uso |
|--------|-----|-----|
| Fundo | `#f6f7f9` | Fundo geral da janela |
| Superfície | `#ffffff` | Cards e painéis |
| Superfície alternativa | `#eef1f5` | Campos, badges e áreas de apoio |
| Borda | `#e2e5ea` | Separadores e contornos sutis |
| Texto principal | `#1a1d21` | Títulos e conteúdo |
| Texto secundário | `#5f6672` | Descrições e apoio |
| Texto terciário | `#949aa3` | Placeholders e informações mínimas |
| Destaque (azul) | `#2f66f0` | Ações principais, item ativo, pesquisa |
| Destaque suave | `#e3ebfd` | Fundo de item ativo, badges |
| Lilás | `#7b64e8` | Cor de apoio, marcadores secundários |

### Tema escuro

| Função | Cor |
|--------|-----|
| Fundo | `#121417` |
| Superfície | `#1b1e24` |
| Superfície alternativa | `#22262e` |
| Borda | `#2a2f38` |
| Texto principal | `#e8eaed` |
| Destaque (azul) | `#5b8bff` |
| Lilás | `#a08bff` |

Regras: nunca introduzir cores fora do tema; estados de erro/aviso/sucesso seguem `Colors.danger/warning/success`.

## Tipografia

Definida em `app/ui/theme/typography.slint`. Fonte padrão da plataforma.

| Token | Tamanho | Uso |
|-------|---------|-----|
| `font-xs` | 11px | Badges e etiquetas |
| `font-sm` | 12px | Notas, metadados |
| `font-md` | 14px | Corpo padrão |
| `font-lg` | 16px | Títulos de seção |
| `font-xl` | 20px | Subtítulos, palavra destacada |
| `font-title` | 26px | Título de tela |
| `font-display` | 32px | Título de página (Início, Configurações…) |

## Espaçamento e raios

Definidos em `app/ui/theme/spacing.slint`.

- Espaçamentos: 4 / 8 / 12 / 16 / 24 / 32 px.
- Raios: `radius-sm` 6px (campos pequenos), `radius-md` 10px (itens de navegação), `radius-lg` 16px (cards), `radius-full` (pílulas e botões redondos).
- Sidebar: 236px expandida / 64px recolhida. Barra superior: 60px.

## Componentes

- **Card** (`components/card.slint`): superfície branca/escura, raio `lg`, borda sutil e sombra suave. É o contêiner padrão de conteúdo.
- **EmptyState** (`components/empty-state.slint`): título + descrição + etiqueta de fase. Usado sempre que uma funcionalidade ainda não existe.
- **Ícones** (`components/icons.slint`): vetoriais, viewBox 24×24, traço 1.8px, sem preenchimento. Herdam a cor do contexto via `stroke`.
- **Sidebar**: item ativo com fundo `accent-soft`, ícone e texto em `accent`; itens inativos em cinza com hover sutil.

## Ícones

Sistema de traço uniforme, desenhado à mão em SVG-path dentro do Slint (sem dependências externas). Novos ícones devem seguir o mesmo padrão: viewBox 24×24, traço 1.8px, formas simples e legíveis em 16–20px.
