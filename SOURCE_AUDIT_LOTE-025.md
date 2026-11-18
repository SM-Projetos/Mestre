# Registro editorial — lote 025 (pt-BR)

## Lote 025 — Segundas acepções em verbetes com uma só acepção (quarta leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: novas acepções atestadas em verbetes que tinham apenas uma acepção, além de divisão de acepções amassadas.
- **Verbetes enriquecidos**: 7
- **Acepções acrescentadas**: 7 (1.760 → **1.767** no acervo)

## Verbetes enriquecidos (7)

pagode, quarteto (divisão), retificar (divisão), sanitário (divisão), secular (divisão), vagar, zunir

## Divisões de acepções amassadas

- `quarteto`: grupo de quatro músicos × composição escrita para quatro vozes ou instrumentos.
- `retificar`: corrigir/emendar × tornar reto, alinhar (traçado de rio).
- `sanitário`: adjetivo "relativo à saúde pública/higiene" × substantivo "instalação higiênica; banheiro".
- `secular`: que atravessa séculos × que não pertence a instituição religiosa (leigo).

## Acepções novas atestadas (destaques)

- `pagode`: festa, farra ou folia (informal, marcado com "(informal)").
- `vagar`: ócio, tempo livre (uso literário ou culto, marcado com "(culto/literário)").
- `zunir`: persistir, martelar na mente ou nos ouvidos (figurado).

## Candidatos avaliados e descartados

- `sanção`: já possuía 2 acepções (medidas punitivas × aprovação formal), confirmado na leitura.
- `vedete`: o sentido técnico ("pequena embarcação de guerra") pertence canonicamente à forma homógrafa `vedeta`; não aplicado a `vedete` para não confundir entradas distintas.

## Regras aplicadas

- Acepção 1 preservada, exceto nos verbetes com divisão (definições separadas, exemplos redistribuídos).
- IDs estáveis; novas acepções com ID `<id>-2` e 2 exemplos próprios cada.
- Marcações de registro entre parênteses onde pertinente: "(informal)", "(culto/literário)", "(figurado)".
- Nenhuma acepção inventada; todas partem de usos atestados.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes · Contagem: 1.760 → 1.767
