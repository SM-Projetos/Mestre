# Registro editorial — lote 032 (pt-BR)

## Lote 032 — Dedup e divisão de acepções amassadas em verbetes com 2+ acepções

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: deduplicação de sentidos redundantes e divisão de amassadas em verbetes com 2+ acepções.
- **Verbetes alterados**: 13 (10 ajustes de texto + 3 divisões: `lacuna`, `lapidar`, `zumbi`)
- **Acepções acrescentadas**: 3 (1.821 → **1.824** no acervo)

## Varredura e resultados

Varredura de todos os verbetes procurando definições com marcadores de acúmulo ("por extensão", "em sentido figurado", "; também", "; em " etc.), incluindo verbetes com 2+ acepções.

- **Trims (remoção de trecho redundante já presente na acepção 2)**: `aguilhão`, `alicerce`, `baluarte` — o trecho "por extensão/figurado" duplicava o sentido que vira acepção 2.
- **Trims de formulação redundante**: `cediço`, `fervor`, `maciço`, `micróbio`, `obnóxio`, `tecelagem`, `valência`.
- **Divisões reais**:
  - `lacuna`: nova acepção 3 — "Em um texto ou conhecimento, omissão ou insuficiência."
  - `lapidar`: acepção 2 estreita para inscrição em pedra; nova acepção 3 — "Conciso, preciso e expressivo (por extensão)."
  - `zumbi`: acepção 1 estreita (figura lendária/ficcional); nova acepção 2 — "No vodu, pessoa submetida a controle sobrenatural."

## Candidatos avaliados e descartados

- `caduco-2`, `garrir-1`, `alhures-1`, `lancinante-1`, `odisseia-2`, `tecelagem` (parcialmente), `beatitude-1`, `cediço` (parcialmente) — trecho redundante, rispidez de escrita, não justificam novas acepções.

## Regras aplicadas

- Acepção 1 preservada sempre que possível; quando estreita, a versão anterior virava duplicata a remover.
- Novas acepções com IDs `<id>-2`/`<id>-3` e 2 exemplos próprios cada.
- Nenhuma acepção inventada.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 58 expressões)
- `cargo test` → 42 testes verdes · Contagem: 1.821 → 1.824
