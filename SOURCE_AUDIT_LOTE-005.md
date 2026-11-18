# Registro editorial — lote 005 (pt-BR)

## Lote 005 — Divisão de acepções escondidas (frente de varredura)

- **Data do lote**: 2026-11-17
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: divisão de acepções escondidas — verbetes cuja acepção única declarava dois (ou três) sentidos numa só definição ("por extensão…", "em sentido figurado…", "também…"). A definição da acepção 1 foi restrita ao primeiro sentido; os demais sentidos viraram acepções 2 e 3, com exemplos, sinônimos e antônimos próprios.
- **Verbetes enriquecidos**: 45
- **Acepções acrescentadas**: 47 (1.627 → **1.674** no acervo); `limiar` e `paralelo` receberam 2 acepções novas cada
- **Arquivos alterados**: `A.jsonl`, `B.jsonl`, `C.jsonl` (apenas as linhas dos verbetes listados; demais linhas intocadas)

## Verbetes divididos (45)

abstrato, acendrado, acerbo, acicate, acídia, acólito, adusto, alento, anátema, báculo, baliza, beldade, beligerante, bravio, bruma, cabalístico, caligrafia, calvário, capilaridade, caudal, cizânia, contraforte, defenestração, defenestrar, delicadeza, deliquescente, diapasão, dissonância, eflúvio, elucubração, escandir, escrutínio, fatalidade, fátuo, feitio, fenecer, ferir, filigrana, flanco, fustigar, limiar (2), paralelo (2), sanção, segregar, tempestade

## Divisões notáveis

- `sanção`: punição por infração × aprovação formal de norma (o verbete amassava os dois polos opostos).
- `limiar`: soleira × começo de algo × limite/patamar (3 acepções).
- `paralelo`: adjetivo equidistante × paralelo geográfico × comparação entre elementos (3 acepções); `part_of_speech` atualizado para ["adjetivo", "substantivo masculino"].
- `caudal`: adjetivo (volumoso) × substantivo (fluxo/grande quantidade); `part_of_speech` atualizado.
- `segregar`: separar/isolar × (biologia) secretar substância.
- `tempestade`: fenômeno atmosférico × agitação/conflito figurado.
- Redistribuição de exemplos e sinônimos entre as acepções (ex.: `fustigar` — "açoitar" na acepção física, "criticar/hostilizar" na figurada; `ferir` — lesão × ofensa moral).

## Regras aplicadas

- Acepção 1 preservada: IDs, sílabas, notas, etimologias, tags, discovery e `editorial_status` intocados (exceto definição, exemplos e sinônimos/antônimos redistribuídos entre as acepções).
- Nenhuma acepção inventada: todas as divisões partiram de nuances já declaradas na definição original.
- Exemplos movidos para a acepção correspondente; novas acepções receberam 2 exemplos próprios cada.

## Varredura de base

Um script varreu os 1.403 verbetes em busca de marcadores de definição amassada ("também", "por extensão", "sentido figurado", "em certos contextos") e encontrou **104 candidatos**. Destes, 45 passaram no critério editorial de distinção clara entre sentidos; os demais foram descartados por duplicidade de sentido (ex.: `kaiser` — título × pessoa), proximidade excessiva (ex.: `cacofonia`, `cediço`) ou falso positivo (ex.: `xifópago`, `zircão`). O acervo ainda guarda dezenas de candidatos legítimos para o lote 006 (ex.: `histriônico`, `hermético`, `hagiografia`, `malabarismo`, `matiz`, `meandro`, `náusea`, `noviço`, `obtuso`, `ocaso`, `palatável`, `pleito`, `quadrilha`, `queixada`, `quimera`, `quilate`, `transparência`, `ultrassom`, `umbigo`, `unção` — este último com 3 sentidos amassados, `vendaval`, `vertiginoso`, `xucro`, `zarpar`, `zen`, `zoar`, `zoeira`, `zurzir`).

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco `dictionaries/pt-BR/pt-BR.db` reconstruído (1.403 verbetes, 2 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem de acepções diretamente nos JSONL: 1.627 → 1.674

## Limitações e observações

- `apply_lote_005.py` e os planos `lote005_divisoes_{A,B,C}.json` documentam exatamente o que foi alterado por verbete.
- Pronúncia e etimologia continuam intocadas.
- Próximos passos sugeridos: lote 006 (splits restantes da varredura) e, na sequência, frente de acepções novas em verbetes que não as têm amassadas.
