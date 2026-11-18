# Registro editorial — lote 014 (pt-BR)

## Lote 014 — Etimologias fundadas (primeira leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology` — nenhum outro campo alterado.
- **Verbetes alterados**: 30 (72 → **102** verbetes com etimologia documentada)
- **Arquivos alterados**: `A.jsonl`, `B.jsonl`, `C.jsonl`, `D.jsonl`, `E.jsonl`, `F.jsonl`, `G.jsonl`, `H.jsonl`, `I.jsonl` (apenas o campo `etymology` das linhas listadas)

## Critérios editoriais

- Apenas derivações gregas e latinas de **alta confiança**, atestadas nos dicionários etimológicos de referência (Corominas, Cunha, Houaiss etimológico), redigidas em uma linha com a língua de origem e o sentido da raiz.
- Nenhuma etimologia especulativa: verbetes com origem incerta ou discutida (`ojeriza`, `balbúrdia`, `garrido`, `fanfarrão`, `sôfrego`) permanecem sem etimologia de propósito.
- Grafia das formas gregas em transcrição corrente (ex.: `aphorismós`, `aboulía`, `ephēmeros`).

## Verbetes com etimologia acrescida (30)

afável, aforismo, anátema, abúlico, astenia, aporia, batráquio, bucólico, burlesco, cacofonia, capcioso, celeridade, clemência, colóquio, conluio, demagogia, diletante, efêmero, eloquência, empírico, enigma, estólido, eufemismo, euforia, fascínio, fútil, gáudio, gregário, hegemonia, idiossincrasia

## Exemplos de registro

- `afável`: "Do latim affabilis, 'com que se pode falar', derivado de affari, 'falar com'."
- `idiossincrasia`: "Do grego idiosyncrasía, 'mistura peculiar', de idios ('próprio') + synkrasis ('mistura')."
- `fútil`: "Do latim futilis, 'que se desfaz, frágil'."

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; IDs, acepções, sílabas, tags, discovery e status preservados.
- Idempotência: verbete com etimologia já registrada não é alterado.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem: 72 → 102 verbetes com etimologia

## Próximas frentes mapeadas

1. Segunda leva de etimologias (candidatos: `júbilo`, `jovial`, `lacônico`, `melancolia`, `miríade`, `misantropia`, `nimbo`, `oligarquia`, `panegírico`, `parcimônia`, `perspicaz`, `pletora`, `profícuo`, `quintessência`, `sinuoso`, `sortilégio`, `tênue`, `torpor`, `exíguo`, `exegese`, entre outros).
2. Acepções novas em verbetes ainda com 1 acepção.
3. Correção de exemplos fracos restantes.
