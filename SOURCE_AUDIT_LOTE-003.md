# Registro editorial — lote 003 (pt-BR)

## Lote 003 — Revisão de acepções

- **Data do lote**: 2026-11-17
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: enriquecimento de acepções — 1 nova acepção acrescentada a verbetes existentes
- **Número de verbetes enriquecidos**: 10
- **Verbetes revisados**:
  - `lacuna` (L.jsonl)
  - `acalentar`, `aclimatar`, `adágio`, `aguilhão`, `alicerce` (A.jsonl)
  - `balbuciar`, `baldio`, `baluarte` (B.jsonl)
  - `cátedra` (C.jsonl)
- **Arquivos alterados**: `A.jsonl`, `B.jsonl`, `C.jsonl`, `L.jsonl` (cada linha editada apenas na lista `senses`, com uma acepção nova no final)
- **Acervo após o lote**: 1.403 verbetes, 2 expressões, `editorial_status: draft`; total de acepções passa de 1.568 para **1.578**

## O que foi feito

Cada um dos 10 verbetes selecionados possuía apenas 1 acepção. A cada um foi acrescentada uma segunda acepção original, com:

- ID estável no padrão `<id-do-verbete>-2`;
- definição original, clara e precisa;
- 2 exemplos originais;
- sinônimos e antônimos por acepção quando presentes.

A acepção existente de cada verbete foi preservada integralmente. IDs, sílabas, notas, etimologias e demais campos não foram alterados. Nenhuma acepção nova foi criada onde o uso é duvidoso; nos casos com acepção já presente na definição (ex.: benigno, "especialmente em contextos médicos"), optou-se por não duplicar sentido — apenas palavras com segunda acepção claramente atestada entraram no lote.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco `dictionaries/pt-BR/pt-BR.db` reconstruído (1.403 verbetes, 2 expressões)
- `cargo test` (integração) → 5 testes verdes; `cargo test` (unitários) → 37 testes verdes
- Diferença de acepções contada diretamente nos arquivos JSONL: 1.568 → 1.578

## Limitações e observações

- Pronúncia fonética não foi acrescentada: o acervo tem 0/1.403 verbetes com pronúncia, e o projeto não registra IPA sem referência explícita.
- Etimologias existentes (72 verbetes) foram preservadas; nenhuma etimologia foi acrescentada neste lote.
- A cobertura deste lote é de 10 dos 1.275 verbetes que tinham apenas 1 acepção (diagnóstico de 2026-11-17). A expansão das demais acepções deve seguir em lotes subsequentes, conforme o §7 do `EDITORIAL_GUIDE.md`.
- O arquivo `apply_lote_003.py` é a ferramenta que aplicou o lote; ele é idempotente (não duplica acepções já gravadas) e pode ser reutilizado/estendido nos próximos lotes.
