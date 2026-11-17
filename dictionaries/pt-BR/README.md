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

O acervo contém sete verbetes de semeadura originais, o lote inicial de 100 verbetes, dez verbetes adicionais incorporados anteriormente e mais nove verbetes das posições 11 a 20 da seleção de 50 (com uma palavra já existente), totalizando 126 entradas. Os registros dos lotes permanecem em `draft`: a divisão silábica é preliminar e a revisão lexicográfica completa, incluindo a pronúncia fonética em português brasileiro, exige validação individual.

As fontes devem ser registradas por verbete em `sources`, com nome e referência consultável. Não se deve inferir pronúncia, etimologia, regência ou antônimos sem apoio lexicográfico. Quando a informação não estiver confirmada, o campo deve ser omitido e a pendência documentada em `notes`.

## Auditoria editorial

O estado das consultas de fontes e das pendências está registrado em [SOURCE_AUDIT_LOTE-001.md](SOURCE_AUDIT_LOTE-001.md) e [SOURCE_AUDIT_LOTE-002.md](SOURCE_AUDIT_LOTE-002.md). No lote inicial, 21 das 100 entradas têm consulta lexicográfica registrada; as demais continuam pendentes. As dez entradas incorporadas anteriormente e os nove novos registros desta etapa têm referências próprias documentadas, mas continuam em revisão editorial.

## Formato

Os arquivos usam JSONL: um objeto JSON completo por linha. A fonte editorial é o JSONL; o banco SQLite e o manifesto são artefatos gerados por `tools/build_database.py`. Após alterações nos JSONL, regenere o pacote com `python3 -m tools.build_database pt-BR` antes de distribuir o banco; o manifesto versionado só deve ser atualizado junto dessa regeneração, para não conservar uma contagem ou hash de banco desatualizados.
