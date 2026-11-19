# Registro editorial — lote 031 (pt-BR)

## Lote 031 — Etimologias fundadas (décima segunda leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 24 (353 → **377** verbetes com etimologia documentada)

## Critérios editoriais

- Apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `hecatombe` (hekatómbē, "sacrifício de cem bois"), `hermético` (relativo a Hermes Trismegisto, pela alquimia), `hipótese` (hypóthesis, "base, fundamento"), `hégira` (do árabe hijra, marca do calendário islâmico), `obtuso` (obtundere, "romper a ponta"), `nauseante` (nausía, "enjoo", de naûs, "navio").
- Candidatas descartadas por inexistência no corpus: `acender`, `ambição`, `ímpar`, `impecável`, `laico`, `lápis`, `tépido` (substituídas pelas constantes no registro).

## Verbetes com etimologia acrescida (24)

frequência, fluidez, fluir, gradual, hecatombe, hégira, herança, herético, hermético, hipótese, hipotético, ilícito, igualdade, imaterial, juízo, obviar, omisso, nauseante, nausear, níveo, obtuso, nacarado, labor, laborar, abundância

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 58 expressões)
- `cargo test` → 42 testes verdes · Contagem: 353 → 377
