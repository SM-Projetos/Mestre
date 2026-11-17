# Mestre

**Dicionário Multilíngue Offline** — biblioteca linguística digital de consulta totalmente offline, construída com **Rust + Slint** e **SQLite**. Pertence à mesma família visual do Gamefic, com identidade própria voltada à leitura e ao estudo de idiomas.

## Status do projeto

Fase atual: **Fase 1 — Fundação** ✅

| Fase | Escopo | Status |
|------|--------|--------|
| 1 — Fundação | Estrutura Rust + Slint, janela principal, tema claro/escuro, sidebar e navegação | ✅ Concluída |
| 2 — Banco de dados | Esquema SQLite, carregamento de idiomas, ferramentas de validação | ✅ Concluída |
| 3 — Pesquisa e verbetes | Campo de pesquisa, resultados, visualização completa de verbetes | ✅ Concluída (sugestões ao digitar pendentes) |
| 4 — Descobrir palavras | Palavra do dia, palavras pouco conhecidas, curiosas e expressão popular | ✅ Concluída |
| 5 — Recursos pessoais | Favoritos, histórico e preferências | ✅ Concluída |
| 6 — Multilíngue | Gerenciamento de pacotes, painéis paralelos, relações semânticas | ⏳ Pendente |
| 7 — Acabamento | Testes, otimização, acessibilidade e distribuição | ⏳ Pendente |

Telas ainda não implementadas exibem um estado vazio com a fase em que chegarão — não há conteúdo fictício.

## Funcionalidades atuais

- Janela nativa (sem navegador/WebView), com quatro regiões: sidebar, barra superior, área principal e preparação para painéis auxiliares.
- Barra lateral com 8 itens, ícones vetoriais próprios e recolhimento animado.
- Navegação funcional entre: Início, Pesquisar, Dicionário, Idiomas, Explorar palavras, Favoritos, Histórico e Configurações.
- Tema claro e escuro (alternável em Configurações), com azul e lilás como cores de destaque.
- **Banco de dados SQLite por idioma** (Fase 2): esquema relacional versionado com verbetes, acepções, exemplos, relações semânticas, expressões e classificações editoriais.
- **Pesquisa funcional** (Fase 3): consulta por palavra, prefixo ou substring, ignorando acentos e maiúsculas, direto no banco local — com lista de resultados clicável.
- **Verbete completo** (Fase 3): acepções numeradas com exemplos, sinônimos e antônimos, sílabas, pronúncia, classes gramaticais, etimologia e observações — seções ausentes são omitidas.
- **Descobrir palavras** (Fase 4): tela inicial com palavra do dia (estável durante o dia, independente das renovações), palavras pouco conhecidas e curiosas renováveis por seção, e expressão popular — tudo a partir das classificações editoriais do acervo, com seleções persistidas no diretório do usuário.
- **Favoritos e histórico** (Fase 5): verbetes favoritáveis com um clique, tela própria com remoção individual; histórico de pesquisas e verbetes abertos com data e horário, reabertura direta e limpeza total — tudo em um banco pessoal do usuário, separado dos bancos de idiomas.
- **Preferências persistentes** (Fase 5): o tema escolhido é reaplicado na inicialização.
- **Ferramentas de manutenção** (Fase 2): validação estrutural dos JSONL, detecção de duplicatas e construção do banco SQLite por idioma.
- Estrutura modular de componentes Slint, pronta para receber as fases seguintes.

## Requisitos

- Rust (stable) com Cargo
- Linux (Windows e macOS previstos nas fases seguintes)

## Compilação e execução

```bash
cd app
cargo run --release
```

O aplicativo localiza o banco `dictionaries/pt-BR/pt-BR.db` automaticamente. Se ele não existir, construa a partir dos dados editoriais:

```bash
python3 -m tools.build_database pt-BR   # a partir da raiz do repositório
```

O aplicativo localiza o banco `dictionaries/pt-BR/pt-BR.db` automaticamente. Se ele não existir, construa a partir dos dados editoriais:

```bash
python3 -m tools.build_database pt-BR   # a partir da raiz do repositório
```

## Estrutura do projeto

```
Mestre/
├── app/
│   ├── Cargo.toml
│   ├── build.rs
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── core/
│       │   └── mod.rs              # Normalização de texto
│       ├── database/
│       │   └── mod.rs              # Acesso SQLite (rusqlite)
│       └── tests/
│           └── integration.rs      # Fluxo ponta-a-ponta JSONL → SQLite → Rust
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
│       │   ├── search-bar.slint
│       │   ├── discovery-card.slint  # Palavras das seções de descoberta (Fase 4)
│       │   └── expression-card.slint # Expressão popular (Fase 4)
│       └── views/
│           ├── home.slint
│           ├── search.slint          # Resultados da pesquisa (Fase 3)
│           ├── word_view.slint       # Verbete completo (Fase 3)
│           ├── dictionary.slint
│           ├── explore.slint
│           ├── languages.slint
│           ├── favorites.slint
│           ├── history.slint
│           └── settings.slint
├── database/
│   └── schema.sql                  # Esquema SQLite versionado (Fase 2)
│   └── user_schema.sql             # Esquema do banco pessoal do usuário (Fase 5)
├── dictionaries/                   # Dados editoriais por idioma (JSONL + banco)
│   └── pt-BR/
├── metadata/
│   └── languages.json              # Registro central de idiomas
├── tools/
│   ├── lib.py
│   ├── validate_entries.py         # Validação estrutural (Fase 2)
│   ├── check_duplicates.py         # Duplicatas e homônimos (Fase 2)
│   └── build_database.py           # Construção do banco por idioma (Fase 2)
└── tests/                          # (fases seguintes)
```

## Tecnologias

- **Rust** — linguagem principal
- **Slint 1.19** — interface gráfica nativa (sem WebView)
- **SQLite** (rusqlite 0.43, bundled) — banco local independente por idioma
- **JSON/JSONL** — formato de dados editoriais
- **Python 3** — ferramentas de manutenção dos dicionários

## Documentação

- `STYLE_GUIDE.md` — identidade visual e padrões de interface
- `CONTRIBUTING.md` — diretrizes de contribuição
- `CHANGELOG.md` — histórico de alterações

## Licença

GPL-3.0 — consulte [LICENSE](LICENSE).
