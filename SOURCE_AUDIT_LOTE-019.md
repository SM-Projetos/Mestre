# Registro editorial — lote 019 (pt-BR)

## Lote 019 — Etimologias fundadas (quinta leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 25 (177 → **202** verbetes com etimologia documentada)

## Critérios editoriais

- Mesmos critérios das levas anteriores: apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `fanatismo` (fanum, "templo"), `fauna` (Fauna, deusa romana), `glifo` (glýphō, "gravar"), `franqueza` (francus, "livre"), `glutão` (glutto, "comilão"), `gastronomia` (gáster + nómos).

## Verbetes com etimologia acrescida (25)

falácia, falível, fanatismo, fauna, fecundo, fervor, fidelidade, filantropia, finitude, flamejante, fomento, forjar, franqueza, glifo, glosa, glutão, governança, gradação, grafia, grafismo, gárrulo, gastronomia, gelidez, geminação, genealogia

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.
- Idempotência garantida pelo aplicador.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes · Contagem: 177 → 202
