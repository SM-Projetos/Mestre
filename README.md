# Mestre

**Dicionário Multilíngue Offline** — biblioteca linguística digital de consulta totalmente offline, construída com **Rust + Slint** e **SQLite**. Pertence à mesma família visual do Gamefic, com identidade própria voltada à leitura e ao estudo de idiomas.

## Status do projeto

Fase atual: **Fase 1 — Fundação** ✅

| Fase | Escopo | Status |
|------|--------|--------|
| 1 — Fundação | Estrutura Rust + Slint, janela principal, tema claro/escuro, sidebar e navegação | ✅ Concluída |
| 2 — Banco de dados | Esquema SQLite, carregamento de idiomas, ferramentas de validação | ⏳ Pendente |
| 3 — Pesquisa e verbetes | Campo de pesquisa, resultados, visualização completa de verbetes | ⏳ Pendente |
| 4 — Descobrir palavras | Palavra do dia, palavras pouco conhecidas, curiosas e expressão popular | ⏳ Pendente |
| 5 — Recursos pessoais | Favoritos, histórico e preferências | ⏳ Pendente |
| 6 — Multilíngue | Gerenciamento de pacotes, painéis paralelos, relações semânticas | ⏳ Pendente |
| 7 — Acabamento | Testes, otimização, acessibilidade e distribuição | ⏳ Pendente |

Telas ainda não implementadas exibem um estado vazio com a fase em que chegarão — não há conteúdo fictício.

## Funcionalidades atuais

- Janela nativa (sem navegador/WebView), com quatro regiões: sidebar, barra superior, área principal e preparação para painéis auxiliares.
- Barra lateral com 8 itens, ícones vetoriais próprios e recolhimento animado.
- Navegação funcional entre: Início, Pesquisar, Dicionário, Idiomas, Explorar palavras, Favoritos, Histórico e Configurações.
- Tema claro e escuro (alternável em Configurações), com azul e lilás como cores de destaque.
- Campo de pesquisa na barra superior (registra a consulta e abre a tela de pesquisa).
- Estrutura modular de componentes Slint, pronta para receber as fases seguintes.

## Requisitos

- Rust (stable) com Cargo
- Linux (Windows e macOS previstos nas fases seguintes)

## Compilação e execução

```bash
cd app
cargo run --release
```

## Estrutura do projeto

```
Mestre/
├── app/
│   ├── Cargo.toml
│   ├── build.rs
│   └── src/
│       └── main.rs
│   └── ui/
│       ├── app-window.slint        # Janela principal
│       ├── state.slint             # Estado global (navegação)
│       ├── theme/
│       │   ├── colors.slint
│       │   ├── typography.slint
│       │   └── spacing.slint
│       ├── components/
│       │   ├── icons.slint
│       │   ├── card.slint
│       │   ├── empty-state.slint
│       │   ├── sidebar.slint
│       │   └── search-bar.slint
│       └── views/
│           ├── home.slint
│           ├── search.slint
│           ├── dictionary.slint
│           ├── explore.slint
│           ├── languages.slint
│           ├── favorites.slint
│           ├── history.slint
│           └── settings.slint
├── database/                       # Fase 2 — esquema e migrações
├── dictionaries/                   # Fase 2+ — dados editoriais por idioma
├── metadata/                       # Fase 2+ — metadados de idiomas e relações
├── tools/                          # Fase 2 — ferramentas de validação e construção
└── tests/                          # Fase 2+
```

## Tecnologias

- **Rust** — linguagem principal
- **Slint 1.18** — interface gráfica nativa (sem WebView)
- **SQLite** (fase 2) — banco local independente por idioma
- **JSON/JSONL** (fase 2+) — formato de dados editoriais

## Documentação

- `STYLE_GUIDE.md` — identidade visual e padrões de interface
- `CONTRIBUTING.md` — diretrizes de contribuição
- `CHANGELOG.md` — histórico de alterações

## Licença

GPL-3.0 — consulte [LICENSE](LICENSE).
