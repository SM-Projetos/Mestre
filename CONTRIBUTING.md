# Contribuindo para o Mestre

Obrigado pelo interesse em contribuir! Este projeto é uma biblioteca linguística digital construída com Rust + Slint.

## Fluxo de trabalho

1. Abra uma issue descrevendo a proposta antes de alterações grandes.
2. Trabalhe em fases pequenas e verificáveis (consulte o roadmap no README).
3. Após cada etapa: compile (`cargo build`), teste, atualize `README.md` e `CHANGELOG.md` quando pertinente.
4. Commits curtos e descritivos, em português, no estilo:

   ```
   fase-1: adiciona sidebar recolhível com navegação
   ```

## Regras do projeto

- **Tecnologias obrigatórias:** Rust + Slint para interface; SQLite para dados; JSON/JSONL para dados editoriais. Não usar WebView.
- **Arquitetura:** separar interface, lógica de negócio, pesquisa, gerenciamento de idiomas, banco, configurações e ferramentas.
- **Qualidade editorial:** não inventar etimologias, pronúncias ou significados; registrar incertezas; respeitar licenças das fontes.
- **Sem conteúdo fictício:** funcionalidades não implementadas exibem o estado vazio padrão com a fase correspondente.
- **Estilo visual:** siga o `STYLE_GUIDE.md`. Cores, espaçamentos e tipografia só via globais do tema.
- **Dependências:** só adicione dependências com justificativa; prefira soluções maduras e de código aberto.

## Ambiente de desenvolvimento

```bash
cd app
cargo build       # compila
cargo run         # executa o aplicativo
```

## Contato

Projeto mantido por SM-Projetos — https://github.com/SM-Projetos
