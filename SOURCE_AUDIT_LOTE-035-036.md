# Registro editorial — lotes 035 e 036 (pt-BR)

## Lote 035 — Reingresso das expressões de semeadura com edição completa

- **Data do lote**: 2026-11-19
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Tipo de edição**: adição ao `expressions.jsonl` — 2 registros de semeadura com `$comment` (substituídos no lote 009) reingressam com edição completa: significado objetivo, 2 exemplos próprios, região "Brasil", contexto "coloquial".
- **Expressões**: `quebrar um galho` e `pé de meia`
- **Total de expressões**: 58 → **60**

## Lote 036 — Quarta rodada de tags de descoberta (adição, não substituição)

- **Data do lote**: 2026-11-19
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Tipo de edição**: marcação `discovery` aditiva em verbetes identificados nas varreduras recentes.
- **Verbetes com tags acrescentadas**: 20 (11 palavras do plano já possuíam a tag; todas as 31 localizadas)
- **Candidata descartada**: `pleonasmo` (inexistente no corpus).
- **Cobertura de `discovery`**: 718 → **755** verbetes com ≥1 tag

## Distribuição do plano

| Tag | Verbetes |
|---|---|
| `pouco_conhecida` | 21 (canícula, condescendência, dádiva, devaneio, elucubração, emolumento, enlevo, estirpe, exordial, facínora, faina, impetuoso, inócuo, idiossincrasia, leniência, loquaz, marasmo, oblíquo, perene, querela, luxúria) |
| `vocabulário_especializado` | 8 (cabotagem, dicotomia, equidade, exegese, entreato, falácia, necrópole, xamã) |
| `curiosa` | 2 (imbróglio, nimbo) |

## Verificações executadas

- `python3 apply_lote_036.py` → tags acrescentadas em 20 verbetes; segunda execução idempotente (0).
- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, **60 expressões**)
- `cargo test` → 42 testes verdes
