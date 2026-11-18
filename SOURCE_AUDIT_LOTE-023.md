# Registro editorial — lote 023 (pt-BR)

## Lote 023 — Etimologias fundadas (nona leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 25 (276 → **301** verbetes com etimologia documentada)

## Critérios editoriais

- Apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `pandemônio` (cunhado por Milton em 1667: pan- + daímon), `palimpsesto` (pálin + psáein), `pária` (tâmil paraiyar, casta do sul da Índia), `pantomima` (pan- + mimós), `patente` (patere, "estar aberto"), `redimir` (re- + emere, "comprar de volta"), `reticente` (reticere, "calar-se").

## Verbetes com etimologia acrescida (25)

pacato, pacífico, pacifismo, pactuar, paliativo, palimpsesto, pandemônio, panóplia, pantomima, pária, paridade, parvo, patente, patético, patologia, quórum, querela, quiescente, quietação, quitação, redimir, relegar, reificar, resiliente, reticente

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes · Contagem: 276 → 301
