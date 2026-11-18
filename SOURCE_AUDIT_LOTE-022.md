# Registro editorial — lote 022 (pt-BR)

## Lote 022 — Etimologias fundadas (oitava leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 24 (252 → **276** verbetes com etimologia documentada)

**Nota de contagem**: o plano `lote022_etimologias.json` contém 24 verbetes (não 25) — 9 em `N.jsonl` e 15 em `O.jsonl`. 252 + 24 = 276, confirmado por `_count_etym.py`. O aplicador idempotente e `git diff` confirmam 24 etimologias adicionadas e nenhuma duplicação.

## Critérios editoriais

- Apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `oxímoro` (oxýs + mōrós, "agudo" + "tolo"), `necrópole` (nekrópolis, "cidade dos mortos"), `nepotismo` (nepos, nepotis, "neto/sobrinho"), `nicho` (nidus, "ninho", pelo italiano), `onipotência` (omnipotentia), `ocaso` (occasus, "queda do sol"), `obediente` (audire, "ouvir").

## Verbetes com etimologia acrescida (24)

navegabilidade, náutico, necrópole, neologismo, nepotismo, nervura, nicho, nocividade, naturalidade, obediência, obediente, ocaso, ociosidade, odorífero, ofício, ofuscar, ofuscamento, oleaginoso, oligarca, onírico, onipresente, onipotência, ovacionar, oxímoro

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.
- Idempotência verificada com segunda execução (0 alterações).

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes · Contagem: 252 → 276
