# Registro editorial — lote 018 (pt-BR)

## Lote 018 — Etimologias fundadas (quarta leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology` — nenhum outro campo alterado.
- **Verbetes alterados**: 25 (152 → **177** verbetes com etimologia documentada)

## Critérios editoriais

- Mesmos critérios das levas anteriores: apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência, redigidas em uma linha com a língua de origem e o sentido da raiz.
- Destaques: `fortuito` (fors, fortis, "sorte"), `frugalidade` (frux, frugis, "fruto"), `fúnebre` (funus, "funeral"), `mansidão` (mansuetus, "domado pela mão"), `negligente` (neglegere, nec + legere, "não recolher"), `veredicto` (vere dictum, "verdadeiramente dito").

## Verbetes com etimologia acrescida (25)

umbroso, vacuidade, vaguidão, veemência, venturoso, veredicto, vertigem, vetusto, fortuito, frugalidade, fúnebre, hesitação, hibridez, húmus, lauto, lúgubre, malícia, mansidão, negligente, negligenciar, nervosismo, nitidez, nobilitar, nobre, nocivo

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; IDs, acepções, sílabas, tags, discovery e status preservados.
- Idempotência: verbete com etimologia já registrada não é alterado.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem: 152 → 177 verbetes com etimologia
