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
