# Registro editorial — lote 016 (pt-BR)

## Lote 016 — Etimologias fundadas (terceira leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology` — nenhum outro campo alterado.
- **Verbetes alterados**: 25 (127 → **152** verbetes com etimologia documentada)
- **Arquivos alterados**: `L.jsonl`, `M.jsonl`, `N.jsonl`, `O.jsonl`, `P.jsonl`, `R.jsonl`, `S.jsonl`, `T.jsonl` (apenas o campo `etymology` das linhas listadas)

## Critérios editoriais

- Mesmos critérios dos lotes 014/015: apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência, redigidas em uma linha com a língua de origem e o sentido da raiz.
- Destaques: `maleável` (de malleus, "martelo"), `nefasto` (ne + fas, "o que é lícito"), `póstumo` (superlativo de posterus), `sucinto` (succingere, "cingir por baixo"), `tenacidade` (tenax, "que segura firme").

## Verbetes com etimologia acrescida (25)

licencioso, maleável, magnânimo, moribundo, nefasto, neófito, néscio, oblíquo, obsoleto, opulência, orbe, paradoxo, paráfrase, perene, perscrutar, plácido, póstumo, recôndito, rubicundo, simulacro, subterfúgio, sucinto, supérfluo, tenacidade, translúcido

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; IDs, acepções, sílabas, tags, discovery e status preservados.
- Idempotência: verbete com etimologia já registrada não é alterado.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem: 127 → 152 verbetes com etimologia

## Próximas frentes mapeadas

1. Quarta leva de etimologias (candidatos: `umbroso`, `vacuidade`, `vaguidão`, `veemência`, `venturoso`, `veredicto`, `vertigem`, `vetusto`, `faina`, `fortuito`, `frugalidade`, `fúnebre`, `gáudio` já feito, `garrido` incerto, `hesitação`, `hibridez`, `húmus`, entre outros a verificar).
2. Acepções novas em verbetes ainda com 1 acepção.
3. Correção de exemplos fracos restantes.
