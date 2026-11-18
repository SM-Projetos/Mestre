# Registro editorial — lote 026 (pt-BR)

## Lote 026 — Divisão de acepções amassadas detectadas por varredura sistemática

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: divisão de acepções amassadas em verbetes com uma única acepção cujo texto declarava 2 (ou mais) sentidos.
- **Verbetes enriquecidos**: 53
- **Acepções acrescentadas**: 54 (1.767 → **1.821** no acervo); `deiscência` recebeu 2 acepções novas
- **Método**: varredura automática de todos os verbetes com 1 acepção buscando (a) `part_of_speech` mescladas ("adjetivo e substantivo", "feminino e adjetivo"…) ou (b) marcadores textuais na definição ("por extensão", "em botânica", "em biologia", "figuradamente", "por extensão", "no plural", "em uso raro").

## Verbetes divididos (53)

basbaque, batráquio, beócio, bissexto, boçal, burlesco, cacofonia, carisma, concupiscência, coruscante, deiscência (2), desopilar, emolumento, flamejante, hialino, hircino, ígneo, jubilação, kaiser, linhagem, lúteo, luxúria, labilidade, magnitude, marginal, narcótico, nascente, natalício, nativo, nervura, nimbo, nobre, nódoa, notável, objetivo, odisseia, onipresente, patético, quadrúpede, qualificativo, quebranto, querência, radical, sobranceiro, tático, tecido, ultramar, umbral, umectante, ungulado, uníssono, vegetal, vegetativo

## Padrões de divisão aplicados

- **POS mesclada (adjetivo × substantivo)**: mesma ideia, classes distintas separadas em acepções próprias — ex.: `narcótico` (entorpecente × substância), `objetivo` (que se baseia em fatos × finalidade), `quadro`/`notável` (pessoa de prestígio).
- **Sentido técnico de área**: mantido como acepção própria com o domínio explícito na definição — ex.: `ígneo` (geologia: rocha do magma), `lúteo` (biologia: corpo lúteo), `linhagem` (biologia: ancestral comum), `deiscência` (botânica × medicina), `radical` (gramática), `vegetativo` (biologia).
- **Marcadores de registro preservados na divisão**: "por extensão", "figuradamente", "em uso raro", "no plural", "em contextos religiosos", "em crenças populares", "em uso corrente", "em contexto acadêmico" — o verbete ganha acepção, não muda de significado.
- **Estruturas plurais**: `emolumento` (remuneração × taxas cartoriais), `kaiser` (título × o imperador), `bissexto` (ano de 366 dias × o ano em si).

## Regras aplicadas

- Acepção 1 preservada como sentido principal; novas acepções com IDs `<id>-2`/`<id>-3` e 2 exemplos próprios cada.
- Nenhuma acepção inventada: todo material de divisão já estava declarado na definição única original.
- Candidatos avaliados e descartados por duplicidade de sentido: `cediço`, `hirsuto`, `lácio`, `terso`, `vacilar`, `manchado`.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes · Contagem: 1.767 → 1.821
