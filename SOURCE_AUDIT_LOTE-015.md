# Registro editorial — lote 015 (pt-BR)

## Lote 015 — Etimologias fundadas (segunda leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology` — nenhum outro campo alterado.
- **Verbetes alterados**: 25 (102 → **127** verbetes com etimologia documentada)
- **Arquivos alterados**: `E.jsonl`, `I.jsonl`, `J.jsonl`, `L.jsonl`, `M.jsonl`, `N.jsonl`, `O.jsonl`, `P.jsonl`, `Q.jsonl`, `S.jsonl`, `T.jsonl` (apenas o campo `etymology` das linhas listadas)

## Critérios editoriais

- Mesmos critérios do lote 014: apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência, redigidas em uma linha com a língua de origem e o sentido da raiz.
- Exceção de interesse editorial: `jovial` (de Jove/Júpiter, pela astrologia medieval) e `lacônico` (relativo à Lacônia/espartanos, célebres pela fala breve) — derivações notórias e seguras.

## Verbetes com etimologia acrescida (25)

júbilo, jovial, lacônico, melancolia, miríade, misantropia, nimbo, oligarquia, panegírico, parcimônia, perspicaz, pletora, profícuo, quintessência, sinuoso, sortilégio, tênue, torpor, exíguo, exegese, impávido, impetuoso, inócuo, insólito, inexorável

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; IDs, acepções, sílabas, tags, discovery e status preservados.
- Idempotência: verbete com etimologia já registrada não é alterado.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem: 102 → 127 verbetes com etimologia

## Próximas frentes mapeadas

1. Terceira leva de etimologias (candidatos em J–V: `licencioso`, `maleável`, `magnânimo`, `moribundo`, `nefasto`, `neófito`, `néscio`, `oblíquo`, `obsoleto`, `opulência`, `orbe`, `paradoxo`, `paráfrase`, `perene`, `perscrutar`, `plácido`, `póstumo`, `recôndito`, `rubicundo`, `simulacro`, `subterfúgio`, `sucinto`, `supérfluo`, `tenacidade`, `translúcido`, `venturoso`, `veredicto`, `vertigem`, `vetusto`, entre outros).
2. Acepções novas em verbetes ainda com 1 acepção.
3. Correção de exemplos fracos restantes.
