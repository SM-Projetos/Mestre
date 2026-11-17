# Dados editoriais — pt-BR

Este diretório contém os dados lexicais originais do português brasileiro.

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

O acervo contém 1.403 entradas nos arquivos JSONL. Os registros permanecem em `draft`: a divisão silábica é preliminar e a revisão linguística completa, incluindo a pronúncia fonética em português brasileiro, exige validação individual.

## Política de autoria e originalidade

Todo o conteúdo textual dos verbetes e expressões deve ser redigido originalmente para este projeto: definições, exemplos, notas, explicações etimológicas e relações semânticas. É proibido copiar ou adaptar de perto redações de outras obras. Não armazenar URLs, nomes de dicionários, créditos bibliográficos ou referências externas nos registros JSONL.

A consulta eventual a materiais externos pode servir apenas como apoio factual durante a revisão, sem transcrição de conteúdo. A informação que não puder ser estabelecida com segurança deve permanecer pendente ou ser omitida; não se deve inventar pronúncias, etimologias ou dados gramaticais.

## Formato e geração

Os arquivos usam JSONL: um objeto JSON completo por linha. Os arquivos JSONL são a fonte editorial do conteúdo; o banco SQLite e o manifesto são artefatos gerados por `tools/build_database.py`. Após alterações nos JSONL, regenere o pacote com `python3 -m tools.build_database pt-BR` antes de distribuir o banco. O manifesto versionado só deve ser atualizado junto dessa regeneração, para não conservar uma contagem ou hash desatualizados.
