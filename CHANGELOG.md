# CHANGELOG

Todas as alterações notáveis deste projeto serão registradas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o versionamento segue [Semântico (SemVer)](https://semver.org/lang/pt-BR/).

## [0.2.0] — 2026-11-16

### Adicionado — Fase 2: Banco de dados
- Esquema relacional SQLite versionado (`database/schema.sql`, `PRAGMA user_version = 1`): verbetes, acepções, exemplos, relações semânticas, tags de descoberta, expressões, fontes e ligações entre acepções de idiomas diferentes (Fase 6).
- Módulo `app/src/core` — normalização de texto (minúsculas, sem acentos, compatível com pt-BR/en/es/fr/de/it).
- Módulo `app/src/database` — acesso SQLite via `rusqlite` (bundled): abertura, verificação de versão de esquema, consulta por palavra (ignorando acentos/maiúsculas), pesquisa por prefixo e substring, listagem alfabética e carregamento de acepções com exemplos e relações.
- Dados de semeadura em `dictionaries/pt-BR/` (7 verbetes + 2 expressões, `editorial_status: "draft"`, identificados como rascunho).
- Registro central de idiomas em `metadata/languages.json`.
- Ferramentas de manutenção em `tools/`: `validate_entries.py` (validação estrutural sem destruir dados), `check_duplicates.py` (IDs duplicados e palavras repetidas) e `build_database.py` (construção do banco SQLite por idioma, com verificação de integridade).
- Testes de integração `app/tests/integration.rs` — fluxo ponta-a-ponta JSONL → Python → SQLite → Rust (pulados com aviso quando o banco de semeadura não existe).

### Corrigido
- `tools/build_database.py`: posições das acepções agora derivadas da ordem no JSONL (antes todas as acepções eram gravadas com `position = 1`, o que quebrava a ordenação das definições). Posições declaradas inconsistentes com a ordem do arquivo são rejeitadas.

## [0.1.0] — 2026-11-16

### Adicionado — Fase 1: Fundação
- Estrutura do projeto Rust + Slint (crate `app`, compilação de UI via `slint-build`).
- Janela principal com quatro regiões: sidebar, barra superior, área principal (painéis auxiliares planejados para a Fase 6).
- Barra lateral com oito itens de navegação, ícones vetoriais próprios (componente `Path`) e recolhimento animado.
- Tema global dividido em `colors`, `typography` e `spacing`, com temas claro e escuro.
- Alternância funcional de tema nas Configurações.
- Barra de pesquisa na barra superior, que registra a consulta e abre a tela de pesquisa.
- Componentes compartilhados: `card`, `empty-state`, `icons`, `sidebar`, `search-bar`.
- Views: Início (estrutura das quatro seções de descoberta), Pesquisar, Dicionário, Explorar, Idiomas, Favoritos, Histórico e Configurações.
- Estado vazio padrão para telas de fases futuras, sem conteúdo fictício.
- Documentação: README, LICENSE (GPL-3.0), CONTRIBUTING, STYLE_GUIDE e CHANGELOG.
