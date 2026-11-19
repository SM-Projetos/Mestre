# Registro editorial — lote 034 (pt-BR)

## Lote 034 — Etimologias fundadas (décima quarta leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 18 (394 → **412** verbetes com etimologia documentada)

## Critérios editoriais

- Apenas derivações gregas, latinas e germânicas de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `filigrana` (filum + granum, "fio e grão"), `manifesto` (manus + festus), `quimera/quimérico` (Chímaira, "cabra"), `harmonia` (harmonía), `lapso` (labi), `fátuo` (lat. fatuus), `ficção` (fingere).

## Verbetes com etimologia acrescida (18)

exaltar, efervescência, exaurir, exílio, ficção, filigrana, fátuo, fervor, lapso, latente, manifesto, palato, lacuna, ludíbrio, quimérico, quimera, xote, harmonia, imaginar

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.
- Idempotência verificada com segunda execução (0 alterações).

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 58 expressões)
- `cargo test` → 42 testes verdes · Contagem: 394 → 412
