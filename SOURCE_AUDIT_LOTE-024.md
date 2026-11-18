# Registro editorial — lote 024 (pt-BR)

## Lote 024 — Etimologias fundadas (décima leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 25 (301 → **326** verbetes com etimologia documentada)

## Critérios editoriais

- Apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `silogismo` (sýn + lógos), `semiótica` (sēmeîon, "sinal"), `segregar` (se- + grex, "rebanho"), `unânime` (unus + animus, "uma só alma"), `universal` (universus, de unus + vertere), `zodíaco` (zōidiakós, "círculo dos animais"), `zoologia` (zôion + lógos).

## Verbetes com etimologia acrescida (25)

sagacidade, sagaz, salutar, sancionar, sarcasmo, secular, segregar, semiótica, silogismo, simulação, sibilante, tabagismo, temerário, temperança, taciturno, tradição, transação, transcender, trepidar, ufologia, unânime, uniforme, universal, zodíaco, zoologia

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes · Contagem: 301 → 326
