# Dados editoriais — pt-BR

Este diretório contém os dados lexicais do português brasileiro.

## Estrutura

```
pt-BR/
├── manifest.json
├── entries/             # Um arquivo JSONL por letra inicial
│   ├── A.jsonl
│   ├── B.jsonl
│   ├── C.jsonl
│   └── …
├── expressions.jsonl
└── pt-BR.db             # Banco gerado; não versionado
```

Cada arquivo em `entries/` contém verbetes cuja forma de entrada começa pela letra indicada. A divisão é editorial e não exige alteração no aplicativo: `tools/lib.py` lê automaticamente todos os arquivos `entries/*.jsonl`, e o construtor gera um único banco SQLite para o idioma.

## Identificadores

- Verbete: `pt-BR-<palavra-normalizada>` (minúsculas, sem acentos).
- Acepção: `<id do verbete>-<número>`.
- Expressão: `pt-BR-<expressão-normalizada-com-hífens>`.

## Estado editorial

O acervo contém os sete verbetes de semeadura originais e um lote de 100 verbetes distribuídos por letra. Os registros do lote continuam em `draft`: a divisão silábica foi acrescentada como etapa preliminar, mas a pronúncia fonética em português brasileiro e a revisão lexicográfica completa ainda precisam de validação individual.

As fontes devem ser registradas por verbete em `sources`, com nome e referência consultável. Não se deve inferir pronúncia, etimologia, regência ou antônimos sem apoio lexicográfico. Quando a informação não estiver confirmada, o campo deve ser omitido e a pendência documentada em `notes`.

## Auditoria editorial

O estado das consultas de fontes e das pendências está registrado em [SOURCE_AUDIT_LOTE-001.md](SOURCE_AUDIT_LOTE-001.md). Nesta etapa, 21 das 100 entradas têm consulta lexicográfica registrada; as demais continuam pendentes.

## Formato

Os arquivos usam JSONL: um objeto JSON completo por linha. A fonte editorial é o JSONL; o banco SQLite é artefato gerado por `tools/build_database.py`.
