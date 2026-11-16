# CHANGELOG

Todas as alterações notáveis deste projeto serão registradas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o versionamento segue [Semântico (SemVer)](https://semver.org/lang/pt-BR/).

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
