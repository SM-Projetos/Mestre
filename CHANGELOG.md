# CHANGELOG

Todas as alterações notáveis deste projeto serão registradas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o versionamento segue [Semântico (SemVer)](https://semver.org/lang/pt-BR/).

## [não lançado]

### Adicionado — Fase 5: Recursos pessoais
- **Banco pessoal do usuário** (`user.db`, SQLite) no diretório de dados do usuário (`XDG_DATA_HOME/mestre` ou `~/.local/share/mestre`), separado dos bancos de idiomas — atualizações do acervo nunca afetam dados pessoais. Esquema próprio versionado (v1): `favorites`, `history` e `preferences`.
- **Favoritos**: botão "Favoritar" no cabeçalho do verbete, com estado em tempo real ("Nos favoritos"); tela com a lista salva (palavra, classe gramatical, idioma), remoção individual e abertura direta do verbete.
- **Histórico de pesquisas**: toda consulta é registrada com palavra, idioma, data e horário (exibidos no fuso local); verbetes abertos também são registrados e podem ser reabertos com um clique. Consultas repetidas do mesmo termo atualizam o registro existente em vez de duplicá-lo; botão "Limpar histórico".
- **Preferências**: o tema claro/escuro alternado em Configurações agora persiste e é reaplicado na inicialização.
- Novo módulo `user` (favoritos, histórico, preferências) e `core::paths` (caminhos de dados do usuário, agora compartilhados com o módulo de descoberta).
- 10 novos testes (favoritos, histórico, preferências, versão do esquema pessoal); total de 36 testes.

### Adicionado — Fase 4: Descobrir palavras
- Tela inicial com as quatro seções planejadas, alimentadas pelo acervo real:
  - **Palavra do dia**: card em destaque com palavra, separação silábica, pronúncia, classe gramatical, definição e exemplo, com botão para abrir o verbete completo. A escolha é determinística por (data local, idioma) entre os verbetes marcados com `palavra_do_dia_elegivel`; a seleção persistida prevalece no mesmo dia — reabrir o aplicativo não a altera — e não é afetada pelos botões de renovação das outras seções.
  - **Palavras pouco conhecidas** (três por vez, entre os 35 verbetes marcados) e **palavras curiosas** (três por vez, entre os 8 verbetes marcados): cada seção tem botão de renovação próprio, evita repetir imediatamente as palavras recém-exibidas e renova automaticamente quando o dia muda.
  - **Expressão popular**: expressão do dia com significado visível no card, exemplo, região e contexto de uso.
- Novo módulo `discovery` no Rust: seleção determinística por semente (hash estável de data, idioma e epoch), exclusão de repetições recentes e persistência em JSON no diretório de dados do usuário (`XDG_DATA_HOME/mestre` ou `~/.local/share/mestre`), separado dos bancos de idiomas.
- Esquema do banco elevado à versão 2: a tabela `expressions` agora registra `editorial_status`; expressões em revisão exibem selo de rascunho no card.
- Consultas novas no `database`: verbetes por tag de descoberta (`discovery_tags`), leitura de expressões e listagem completa de ids (fallback da palavra do dia).
- Componentes de interface: `DiscoveryCard`, `ExpressionCard`, ícone de renovação e estados vazios explicativos em todas as seções.
- 8 novos testes do módulo `discovery` (determinismo, exclusão de repetições, estabilidade da palavra do dia, independência da renovação manual e acervo vazio); total de 26 testes.

### Alterado — acervo pt-BR
- Distribuídos os 100 verbetes do lote inicial em arquivos JSONL por letra, de A a Z, mesclados aos sete verbetes de semeadura já existentes.
- Removido o arquivo agregado `LOTE-001.jsonl` após a distribuição, evitando que o construtor importe os mesmos registros duas vezes.
- Acrescentados campos de divisão silábica preliminar aos 100 verbetes.
- Corrigida a grafia da entrada `alvissaras` para `alvíssaras`.
- Documentada a organização alfabética e o estado editorial pendente.

### Revisão lexical e originalidade
- Registrada política para usar dicionários apenas como fontes de conferência factual, sem copiar definições, exemplos ou listas protegidas.
- Redigidas novamente, de forma independente, definições e exemplos de 12 verbetes após cotejo com o Michaelis; languidez também cotejada com Michaelis e Dicio.
- Atualizadas referências individuais em 13 entradas; a auditoria distingue páginas efetivamente consultadas de links ainda pendentes de conferência.

### Pendências editoriais
- Os 100 registros permanecem como `draft`.
- A conferência lexicográfica individual de todas as acepções, relações semânticas e fontes ainda não está concluída.
- As transcrições fonéticas de pronúncia brasileira não foram preenchidas sem confirmação específica; não devem ser inferidas apenas da divisão silábica.

## [0.3.0] — 2026-11-17

### Adicionado — Fase 3: Pesquisa e verbetes
- Pesquisa conectada ao banco SQLite local: consulta por palavra ignorando acentos e maiúsculas, por prefixo (priorizado) e por substring, com escape de curingas.
- Lista de resultados clicáveis na tela de pesquisa (palavra, classe gramatical e prévia da primeira definição).
- Visualização completa de verbetes: cabeçalho com palavra, separação silábica e pronúncia; classes gramaticais em selos; acepções numeradas com exemplos, sinônimos, antônimos, registro e região; etimologia; observações de uso.
- Selo de estado editorial no verbete (rascunho / em revisão), deixando transparente o conteúdo pendente de revisão.
- Seções sem informação disponível são simplesmente omitidas (regra editorial do projeto).
- Consultas novas no módulo `database`: `entry_by_id` e `first_definition`, com testes unitários (13 no total).
- Navegação: barra de pesquisa dispara a consulta (Enter); clicar em um resultado abre o verbete completo; botão "← Voltar aos resultados".
- O aplicativo localiza o banco em locais conhecidos (raiz do repositório ou `app/`) e avisa com instruções quando ele não existe.

### Limitações conhecidas
- Sugestões em tempo real enquanto o usuário digita ainda não implementadas (ficam como refinamento).
- A pesquisa não cobre expressões (chega junto da tela de expressões populares, Fase 4).

## [0.2.0] — 2026-11-16

### Adicionado — Fase 2: Banco de dados
- Esquema relacional SQLite versionado (`database/schema.sql`, `PRAGMA user_version = 1`): verbetes, acepções, exemplos, relações semânticas, tags de descoberta, expressões, fontes e ligações entre acepções de idiomas diferentes (Fase 6).
- Módulo `app/src/core` — normalização de texto (minúsculas, sem acentos, compatível com pt-BR/en/es/fr/de/it).
- Módulo `app/src/database` — acesso SQLite via `rusqlite` (bundled): abertura, verificação de versão de esquema, consulta por palavra (ignorando acentos/maiúsculas), pesquisa por prefixo e substring, listagem alfabética e carregamento de acepções com exemplos e relações.
- Dados de semeadura em `dictionaries/pt-BR/` (7 verbetes + 2 expressões, `editorial_status: "draft"`, identificados como rascunho).
- Registro central de idiomas em `metadata/languages.json`.
- Ferramentas de manutenção em `tools/`: `validate_entries.py`, `check_duplicates.py` e `build_database.py`.

### Corrigido
- `tools/build_database.py`: posições das acepções agora derivadas da ordem no JSONL.

## [0.1.0] — 2026-11-16

### Adicionado — Fase 1: Fundação
- Estrutura do projeto Rust + Slint.
- Janela principal com sidebar, barra superior e área principal.
- Navegação, temas claro e escuro e componentes compartilhados.
- Documentação inicial do projeto.
