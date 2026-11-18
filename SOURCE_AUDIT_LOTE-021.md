# Registro editorial — lote 021 (pt-BR)

## Lote 021 — Etimologias fundadas (sétima leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 25 (227 → **252** verbetes com etimologia documentada)

## Critérios editoriais

- Apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `jurisdição` (ius + dicere, "dizer o direito"), `jurisprudência` (prudentia, "conhecimento"), `justificar` (iustus), `libelo` (libellus, "pequeno livro"), `medíocre` (medius + ocris, "de altura média"), `metrópole` (mētrópolis, "cidade-mãe").
- Candidata descartada por inexistência no corpus: `isótopo` (substituída por `larápio`, lat. latro, "ladrão").

## Verbetes com etimologia acrescida (25)

larápio, idôneo, juramento, jurisdição, jurisprudência, justificar, justo, jucundo, jubilação, lânguido, ledo, letal, libelo, lúmen, lúteo, luxúria, martírio, medíocre, metrópole, micróbio, mimetismo, minúcia, miscelânea, mitigação, moderação

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.
- Idempotência garantida pelo aplicador (segunda execução: 1 verbete preenchido, sem duplicação).

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes · Contagem: 227 → 252
