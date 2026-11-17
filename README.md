# Mestre

**Dicionário Multilíngue Offline** — biblioteca linguística digital de consulta totalmente offline, construída com **Rust + Slint** e **SQLite**. Pertence à mesma família visual do Gamefic, com identidade própria voltada à leitura e ao estudo de idiomas.

## Status do projeto

Fase atual: **Fase 6 — Multilíngue** ✅ Concluída

| Fase | Escopo | Status |
|------|--------|--------|
| 1 — Fundação | Estrutura Rust + Slint, janela principal, identidade Gamefic (5 famílias de cor, vidro), sidebar e navegação | ✅ Concluída |
| 2 — Banco de dados | Esquema SQLite, carregamento de idiomas, ferramentas de validação | ✅ Concluída |
| 3 — Pesquisa e verbetes | Campo de pesquisa, resultados, visualização completa de verbetes | ✅ Concluída (sugestões ao digitar pendentes) |
| 4 — Descobrir palavras | Palavra do dia, palavras pouco conhecidas, curiosas e expressão popular | ✅ Concluída |
| 5 — Recursos pessoais | Favoritos, histórico e preferências | ✅ Concluída |
| 6 — Multilíngue | Idioma principal selecionável, troca em runtime, registro central, bancos por idioma, manifestos, semeadura editorial do inglês/espanhol, relações cruzadas e painéis paralelos | ✅ Concluída |
| 7 — Acabamento | Testes, otimização, acessibilidade e distribuição | ⏳ Pendente |

Telas ainda não implementadas exibem um estado vazio com a fase em que chegarão — não há conteúdo fictício.

## Funcionalidades atuais

- Janela nativa (sem navegador/WebView), com quatro regiões: sidebar, barra superior, área principal e preparação para painéis auxiliares.
- Barra lateral com 8 itens, ícones vetoriais próprios e recolhimento animado.
- Navegação funcional entre: Início, Pesquisar, Dicionário, Idiomas, Explorar palavras, Favoritos, Histórico e Configurações.
- **Identidade visual do Gamefic** (mesma família de aplicativos): janela sem moldura com barra de título própria (minimizar/maximizar/fechar, arraste e duplo clique), cantos de 18px e cinco famílias de cores — Clara, Escura, Vinho, Verde-escura e Rosa-clara — selecionáveis em Configurações → Aparência. Efeito de vidro opcional (transparência real com blur do compositor; Wayland `ext-background-effect-v1` ou propriedade KWin no X11), cards e botões padronizados, tipografia Inter embutida — tudo com as cores, raios, sombras e animações portados do Gamefic.
- **Banco de dados SQLite por idioma** (Fase 2): esquema relacional versionado com verbetes, acepções, exemplos, relações semânticas, expressões e classificações editoriais.
- **Pesquisa funcional** (Fase 3): consulta por palavra, prefixo ou substring, ignorando acentos e maiúsculas, direto no banco local — com lista de resultados clicável.
- **Verbete completo** (Fase 3): acepções numeradas com exemplos, sinônimos e antônimos, sílabas, pronúncia, classes gramaticais, etimologia e observações — seções ausentes são omitidas.
- **Dicionário alfabético** (Fase 3): a tela Dicionário abre com botões redondos de A a Z no topo; a letra selecionada lista os verbetes do acervo (na forma normalizada) em cartões de tamanho flexível — palavra em destaque tipográfico, sílabas, pronúncia, classe gramatical como etiqueta e a primeira definição como prévia — com rolagem e um clique para abrir o verbete completo. A seleção da letra se mantém ao trocar o idioma principal.
- **Descobrir palavras** (Fase 4): tela inicial com palavra do dia (estável durante o dia, independente das renovações), palavras pouco conhecidas e curiosas renováveis por seção, e expressão popular — tudo a partir das classificações editoriais do acervo, com seleções persistidas no diretório do usuário.
- **Favoritos e histórico** (Fase 5): verbetes favoritáveis com um clique, tela própria com remoção individual; histórico de pesquisas e verbetes abertos com data e horário, reabertura direta e limpeza total — tudo em um banco pessoal do usuário, separado dos bancos de idiomas.
- **Preferências persistentes** (Fase 5): a família de cores, o efeito de vidro e o tamanho da fonte escolhidos são reaplicados na inicialização.
- **Tamanho da fonte ajustável** (Configurações): quatro tamanhos predefinidos — Pequeno, Médio, Grande e Muito grande — escolhidos em um menu com marca de seleção. A mudança é aplicada imediatamente a todo o conteúdo (tela inicial, resultados de pesquisa, cards e verbetes), sem reinício; a sidebar alarga proporcionalmente nos tamanhos maiores para não comprimir os rótulos, e a preferência é persistida no banco pessoal e reaplicada ao reabrir o aplicativo.
- **Ferramentas de manutenção** (Fase 2): validação estrutural dos JSONL, detecção de duplicatas e construção do banco SQLite por idioma.
- **Seleção de idioma principal** na barra superior (Fase 6): lista apenas idiomas instalados; ao selecionar, o banco, a pesquisa, a palavra do dia e as seções de descoberta são atualizados para o idioma escolhido. A preferência `main_language` é persistida e reaplicada na inicialização.
- **Tela de Idiomas real** (Fase 6): cada idioma do registro central aparece com o estado verificado em disco — pacote instalado (contagem de verbetes e expressões lidas do banco) com botão "Definir como principal", ou "pacote ainda não publicado". Nenhum estado fictício: o que importa é o que existe de fato.
- **Seleções da descoberta por idioma** (Fase 6): o arquivo de seleções agora é organizado por idioma, de modo que alternar o idioma principal não afeta a palavra do dia de cada um. O formato antigo é migrado automaticamente.
- **Módulo `languages`** no Rust (Fase 6): leitura do registro central (`metadata/languages.json`), detecção de idiomas instalados por banco presente e localização do banco de um idioma em locais conhecidos.
- **Manifesto do pacote** gerado pelo construtor (Fase 6): `manifest.json` com identificador, nome, variante, versão do pacote, número de verbetes e expressões, versão do esquema, data de atualização e integridade (SHA-256 do banco).
- **Acervo editorial do português brasileiro**: desenvolvimento contínuo dos verbetes em `dictionaries/pt-BR/entries/`, com um arquivo JSONL por letra. O acervo possui atualmente **1.403 entradas**, ainda em estado `draft`; a divisão silábica é preliminar e a revisão linguística completa, incluindo pronúncia fonética, depende de validação individual. Os JSONL são a fonte editorial; após alterações, o banco SQLite e o manifesto devem ser regenerados por `python3 -m tools.build_database pt-BR` antes de distribuir o pacote.
- **Semeadura editorial do inglês** (Fase 6): sete verbetes (*aphorism*, *etymology*, *idiom*, *knowledge*, *language*, *library*, *word*) e duas expressões (*break the ice*, *piece of cake*), todos marcados como `draft` com definições e etimologias originais, documentadas em `dictionaries/en/README.md` — o objetivo é validar o fluxo multilíngue de ponta a ponta, não publicar acervo pronto.
- **Semeadura editorial do espanhol** (Fase 6): três verbetes (*conocimiento*, *biblioteca*, *palabra*) em `draft`, com relações cruzadas documentadas em `metadata/relations.json` para demonstrar os painéis paralelos.
- **Relações cruzadas e painéis paralelos** (Fase 6): o verbete aberto exibe uma seção "Em outros idiomas" quando há correspondências registradas e o idioma de destino está instalado — com palavra, definição, nota de justificativa e botão para abrir o verbete nesse idioma.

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
│           ├── dictionary.slint      # Navegação alfabética A–Z (Fase 3)
│           ├── explore.slint
│           ├── languages.slint
│           ├── favorites.slint
│           ├── history.slint
│           └── settings.slint
├── database/
│   └── schema.sql                  # Esquema SQLite versionado (Fase 2)
│   └── user_schema.sql             # Esquema do banco pessoal do usuário (Fase 5)
├── dictionaries/                   # Dados editoriais por idioma (JSONL + banco)
│   ├── pt-BR/
│   ├── en/
│   └── es/                         # Semeadura editorial (Fase 6)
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
