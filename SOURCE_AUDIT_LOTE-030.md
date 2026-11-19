# Registro editorial — lote 030 (pt-BR)

## Lote 030 — Etimologias fundadas (décima primeira leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 27 (326 → **353** verbetes com etimologia documentada)

## Critérios editoriais

- Apenas derivações gregas, latinas e de línguas de contato de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `xampu` (do hindi, pelo inglês shampoo), `xale` (do persa, pelo inglês), `zumbi` (quimbundo), `zero` (do árabe ṣifr), `zircão` (do persa, pelo árabe), `zepelim` (homenagem ao conde Zeppelin), `xenófobo`/`xenofilia` (xénos), `xerófito` (xērós + phytón).
- Candidatas descartadas por inexistência no corpus: `união`, `único`, `unidade`, `variante`, `variar`, `vândalo` (substituídas por `uniformidade`, `ungir`, `uníssono`, `universalizar`, `uniformizar`, `unificação`, `unanimidade`, `vertiginoso`).

## Verbetes com etimologia acrescida (27)

uniformidade, validade, valioso, xamã, xale, xampu, xilofone, xenófobo, xenofilia, xerófito, xisto, zero, zinabre, zinco, zircão, zéfiro, zoológico, zumbi, zepelim, zigoma, ungir, uníssono, universalizar, uniformizar, unificação, unanimidade, vertiginoso

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.
- Idempotência: segunda execução acrescenta 0.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 58 expressões)
- `cargo test` → 42 testes verdes · Contagem: 326 → 353
