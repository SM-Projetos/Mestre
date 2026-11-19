# Registro editorial — lote 033 (pt-BR)

## Lote 033 — Etimologias fundadas (décima terceira leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 17 (377 → **394** verbetes com etimologia documentada)

## Critérios editoriais

- Apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `escrúpulo` (scrupulus, "pedrinha"), `hagiografia` (hágios + gráphein), `holofote` (holophot, hólos + phōs), `flor` → `florescer` (flos), `sarcofago`/`sarcófago` (sarkophágus, "que come a carne"), `elucubração` (elucubrare, "trabalhar à luz").

## Verbetes com etimologia acrescida (17)

eflúvio, elidir, elucubração, enaltecer, endossar, entreato, escrúpulo, explícito, fímbria, florescer, fissura, flagelo, hagiografia, holofote, laborioso, legítimo, sarcófago

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.
- Idempotência: verbete com etimologia já registrada não é alterado.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 58 expressões)
- `cargo test` → 42 testes verdes · Contagem: 377 → 394
