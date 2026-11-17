# CHANGELOG

Todas as alterações notáveis deste projeto serão registradas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o versionamento segue [Semântico (SemVer)](https://semver.org/lang/pt-BR/).

## [não lançado]

### Adicionado — Fase 3 (continuação): navegação alfabética do Dicionário
- A tela **Dicionário** deixou de ser um placeholder: no topo, botões redondos de **A a Z** (com quebra de linha em janelas estreitas). A letra selecionada — destacada com a cor de apoio do tema — lista os verbetes do acervo (consulta pela forma normalizada, com acentos ignorados) em **cartões clicáveis**.
- Cada cartão exibe o verbete em destaque tipográfico (fonte maior e em negrito), a separação silábica, a pronúncia (quando disponível), a classe gramatical como etiqueta e a primeira definição como prévia (truncada pelo backend em ~170 caracteres, cortando em limite de palavra).
- Os cartões têm **tamanho flexível**: crescem para preencher a largura da linha (`FlexboxLayout` com `alignment: stretch`, `min-width` 240px e `max-width` 440px), mantêm largura uniforme por linha e acompanham o redimensionamento da janela e a edição do conteúdo.
- Contagem de verbetes da letra no canto superior direito; mensagens próprias para banco ausente e para letra sem verbetes. O conteúdo usa rolagem (`ScrollView`).
- Um clique no cartão abre o verbete completo; o botão "Voltar" do verbete agora retorna à **tela de origem** (Dicionário, Pesquisa etc.), em vez de sempre voltar à Pesquisa.
- A letra selecionada é mantida no estado da interface e recarregada ao trocar o idioma principal.

### Sincronizado com o acervo pt-BR revisado (1.403 verbetes)
- Mesclados os lotes editoriais do acervo pt-BR publicados no repositório remoto: os verbetes de semeadura antigos (`pt-BR-conhecimento`, `pt-BR-biblioteca`, `pt-BR-palavra`, entre outros) não existem mais; o acervo atual soma **1.403 verbetes em `draft`**.
- Validação do acervo sem problemas; zero duplicatas; banco SQLite e manifesto **regenerados** (1.403 verbetes, 2 expressões). O README remoto já registrava a contagem atualizada.
- Correção no validador `entry_id` (`tools/lib.py`): identificadores de locuções agora convertem espaços em hífens, no mesmo padrão já usado para expressões (`pt-BR-nicho-ecologico`). Nenhum id existente foi alterado — ids de palavras únicas permanecem idênticos.
- Relações cruzadas: removidas as três relações pt-BR→en cujas origens desapareceram do acervo (conhecimento, biblioteca, palavra); acrescentada `pt-BR-aforismo-1 → en-aphorism-1`, com nota de correspondência documentada. Relações es→en mantidas.
- Testes de integração atualizados para verbetes do acervo revisado (`acrimônia`, `abnegação`) e para listagem por letra verificada por prefixo; total de **42 testes verdes**.

### Alterado — acervo pt-BR (lote de 50 verbetes)
- Acrescentados 50 verbetes originais aos arquivos alfabéticos: 15 em `A.jsonl`, 15 em `B.jsonl` e 20 em `C.jsonl`.
- Os novos registros foram incorporados diretamente aos arquivos definitivos, preservando o conteúdo anterior e a ordenação alfabética; todos permanecem com `editorial_status: "draft"`.
- Conferidos os arquivos de destino quanto à estrutura JSONL, aos identificadores e à ausência de duplicatas internas.
- Atualizado o total editorial informado em `dictionaries/pt-BR/README.md` para 1.403 entradas.
- O banco SQLite e o manifesto não foram regenerados; executar `python3 -m tools.build_database pt-BR` em checkout local antes de distribuir o pacote atualizado.


### Conferência linguística — pt-BR (lote A-01)
- Iniciada a conferência sistemática de divisão silábica e pronúncia dos dez verbetes do primeiro lote da letra A.
- Corrigida a divisão silábica de `acuidade` para `a-cu-i-da-de`; a sequência ortográfica `u-i` é separada.
- Conferidos como pontos de controle a tonicidade, os encontros vocálicos, a realização de consoantes em coda e as diferenças regionais relevantes.
- As transcrições IPA não foram preenchidas nesta etapa: as referências consultadas apresentam variações regionais e, em alguns casos, dados indicativos ou gerados automaticamente. A inclusão exige seleção explícita de uma transcrição ampla de referência e validação suficiente; não se deve transformar uma variante local em padrão nacional.
- O esquema atual armazena uma única string de pronúncia por verbete. O registro estruturado de múltiplas variantes regionais exigirá evolução do modelo de dados e da interface; por enquanto, nenhuma variante foi inventada ou comprimida em uma transcrição única.
- Os dez verbetes permanecem em `draft`.

### Revisão editorial — pt-BR (lote A-01)
- Revisados os dez primeiros verbetes da letra A: `abecedário`, `acolher`, `acuidade`, `alento`, `alvíssaras`, `alvitre`, `anuência`, `apogeu`, `aprazível` e `ardil`.
- Refinadas definições, distinções entre acepções, exemplos e relações semânticas; removidas relações que não constituíam oposição direta.
- Reorganizadas acepções quando sentidos distintos estavam reunidos ou quando definições eram redundantes; ajustadas as divisões silábicas de `abecedário` e `acuidade`.
- Todos os registros permanecem em `draft`; pronúncia fonética e demais pontos de conferência individual continuam pendentes.
- Não houve regeneração do banco SQLite nem do manifesto.

### Alterado — acervo pt-BR (seleção de 50, posições 11–20)
- Acrescentados nove verbetes novos: `benevolência`, `cautela`, `conjectura`, `consonância`, `contingência`, `convicção`, `cordialidade`, `credibilidade` e `deliberação`.
- A entrada `coerência`, já existente, foi identificada e preservada sem duplicação.
- Atualizados os arquivos alfabéticos existentes `B.jsonl`, `C.jsonl` e `D.jsonl`; registros ordenados e mantidos em `draft`.
- Acrescentadas as referências consultadas e as pendências desta etapa em `SOURCE_AUDIT_LOTE-002.md`.
- O banco SQLite e o manifesto não foram regenerados; executar `python3 -m tools.build_database pt-BR` em checkout local antes de distribuir o pacote atualizado.


### Alterado — acervo pt-BR (Lote 002)
- Incorporados dez verbetes já redigidos em `entries/LOTE-002.jsonl` aos arquivos alfabéticos definitivos: `A.jsonl`, `C.jsonl`, `D.jsonl` e `E.jsonl`.
- Conferida a ausência de duplicatas nos arquivos de destino; os registros foram ordenados alfabeticamente e mantidos com `editorial_status: "draft"`.
- Removido o arquivo temporário `entries/LOTE-002.jsonl` depois da distribuição, evitando importação duplicada.
- Criada a auditoria `SOURCE_AUDIT_LOTE-002.md`, com referências lexicográficas e pendências de validação fonética e editorial.
- O banco SQLite e o manifesto não foram regenerados nesta alteração de fonte; executar `python3 -m tools.build_database pt-BR` antes de distribuir o pacote atualizado.


### Adicionado — Fase 6 (continuação): relações cruzadas e painéis paralelos
- **Relações semânticas entre acepções de idiomas diferentes**: tabela `sense_links` (já presente no esquema v2) agora é preenchida pelas ferramentas editoriais e consultada pelo aplicativo.
- `metadata/relations.json` — registro editorial central de relações cruzadas com `source_language`, `source_sense_id`, `target_language`, `target_entry_id`, `target_sense_id`, `link_type` e nota justificativa. O construtor grava no banco apenas as relações que partem do idioma em construção e verifica se a acepção de origem existe.
- **Seleção de espanhol (`es`)** com semeadura editorial (3 verbetes: *conocimiento*, *biblioteca*, *palabra*), status `seed` no registro central e manifesto gerado.
- **Painel "Em outros idiomas"** na visualização de verbetes: lista as relações cruzadas cujo idioma de destino esteja instalado, com palavra, definição e botão para abrir o verbete no idioma correspondente (troca automática de idioma principal e abertura do verbete).
- Novo construto `SenseLink` e consulta `sense_links_for_entry` no módulo `database`; `fill_word_data` e `open_word` passam a receber as relações cruzadas calculadas a partir do banco do idioma atual.
- 6 novas relações editoriais documentadas (pt-BR→en e es→en), todas do tipo `translation` com nota de correspondência de sentido.
- 1 novo teste (listagem de relações entre acepções de idiomas); total de 42 testes.

### Adicionado — Fase 6: Multilíngue
- **Seleção do idioma principal** na barra superior: a lista mostra apenas os idiomas instalados, e a troca recarrega o banco, a busca, a palavra do dia e as seções de descoberta do idioma escolhido. A preferência `main_language` é persistida e reaplicada na inicialização.
- **Tela de Idiomas real**: cada idioma do registro central aparece com o estado verificado em disco — pacote instalado (contagem de verbetes e expressões lidas do banco) com botão "Definir como principal", ou "pacote ainda não publicado". Nenhum estado fictício: o que importa é o que existe de fato.
- **Módulo `languages`** no Rust: leitura do registro central (`metadata/languages.json`), detecção de idiomas instalados por banco presente e localização do banco de um idioma em locais conhecidos (4 testes, incluindo um que valida o registro real em tempo de compilação).
- **Manifesto do pacote** gerado pelo construtor (`manifest.json`): identificador, nome, variante, versão do pacote, número de verbetes e expressões, versão do esquema, data de atualização e integridade (SHA-256 do banco), conforme a seção 9 das instruções do projeto.
- **Semeadura editorial do inglês (`en`)**: sete verbetes (*aphorism*, *etymology*, *idiom*, *knowledge*, *language*, *library*, *word*) e duas expressões (*break the ice*, *piece of cake*), todos `editorial_status: "draft"`, com definições e etimologias originais e pendências de conferência documentadas em `dictionaries/en/README.md`. O objetivo é validar o fluxo multilíngue de ponta a ponta, não publicar acervo pronto.
- **Seleções da descoberta por idioma**: o arquivo de seleções passou a ser organizado por idioma, de modo que alternar o idioma principal não altera a palavra do dia de cada um. O formato antigo é migrado automaticamente.
- 6 novos testes (registro de idiomas, detecção de instalados, localização de banco, estabilidade da palavra do dia por idioma e relações cruzadas); total de 42 testes.

### Corrigido
- `database/user_schema.sql`: a criação de tabelas e índices do banco pessoal agora usa `IF NOT EXISTS`; reabrir o aplicativo em um banco já criado deixava de funcionar (`table favorites already exists`).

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
