# Dados editoriais — pt-BR

Este diretório contém os dados editoriais do idioma português brasileiro.

**Estado atual (Fase 2):** os verbetes presentes são **dados de semeadura**, usados para validar o fluxo de dados (JSONL → validação → banco SQLite → consultas do aplicativo). Todos os registros estão com `editorial_status: "draft"` e devem passar por revisão editorial antes de serem considerados prontos para distribuição.

## Estrutura

```
pt-BR/
├── manifest.json        # Manifesto do pacote (gerado por tools/build_database.py)
├── entries/             # Um arquivo JSONL por letra inicial
│   ├── A.jsonl
│   ├── B.jsonl
│   └── …
├── expressions.jsonl    # Expressões idiomáticas, populares e coloquiais
└── pt-BR.db             # Banco construído (artefato, não versionado)
```

## Regras de identificador

- Verbete: `pt-BR-<palavra-normalizada>` (minúsculas, sem acentos), ex.: `pt-BR-abecedario`.
- Acepção: `<id do verbete>-<número>`, ex.: `pt-BR-abecedario-1`.
- Expressão: `pt-BR-<expressão-normalizada-com-hífens>`, ex.: `pt-BR-pe-de-meia`.

## Lote inicial

O arquivo `entries/LOTE-001.jsonl` contém 100 verbetes iniciais em português brasileiro, um objeto JSON por linha. Os arquivos podem ser organizados por letra ou por lote, desde que permaneçam no formato JSONL e sejam processados pelas ferramentas de validação e construção do banco.

**Estado editorial:** os 100 registros estão marcados como `draft`. São conteúdo inicial gerado para semeadura do acervo e precisam de revisão linguística e conferência de fontes antes de serem considerados revisados ou distribuídos.
