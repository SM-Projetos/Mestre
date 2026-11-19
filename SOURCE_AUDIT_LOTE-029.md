# Registro editorial — lote 029 (pt-BR)

## Lote 029 — Terceira rodada de tags de descoberta (adição, não substituição)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: marcação `discovery` (adição, nunca substituição) — nenhum outro campo alterado.
- **Verbetes marcados**: 29 (7 palavras do plano já possuíam a tag; todas as 36 foram localizadas)

## Distribuição do plano

| Tag | Verbetes marcados no plano |
|---|---|
| `pouco_conhecida` | 17 (anátema, grácil, jactância, judicioso, lânguido, laudatório, luxuriante, neófito, nervura, nobilitar, ofuscamento, oligarca, paráfrase, pletora, sagaz, veemência, benemerência) |
| `vocabulário_especializado` | 15 (afecção, acólito, acuidade, beligerança, casuística, concupiscência, conspícuo, desídia, fidedignidade, hiato, holístico, idôneo, megalomania, olfativo, quórum) |
| `curiosa` | 4 (caricato, oxímoro, paradoxo, sortilégio) |

## Critérios editoriais

- **`vocabulário_especializado`**: termos jurídicos e de áreas (aclimatados a domínios) — `desídia` (jurídico), `casuística` (ética/direito), `idôneo` (jurídico), `concupiscência` (teológico), `acuidade` (oftalmologia), `holístico` (medicina), `megalomania` (psicologia), `olfativo` (neurologia), `afecção` (medicina), `hiato` (linguística), `quórum` (jurídico), `acólito` (eclesiástico).
- **`pouco_conhecida`**: palavras eruditas de uso marginal confirmado (`grácil`, `judicioso`, `lânguido`, `nobilitar`, `ofuscamento`, `paráfrase`, `pletora`, `sagaz`, `veemência`, entre outras da lista acima).
- **`curiosa`**: palavras com particularidade notável, incluindo as autológicas (`oxímoro`) e as de história incomum (`caricato`, `paradoxo`, `sortilégio`).
- Tags existentes preservadas; adição deduplicada.

## Regras aplicadas

- Marcação apenas aditiva; nada removido; tags existentes mantidas.
- Idempotência: segunda execução acrescenta 0.

## Verificações executadas

- `python3 apply_lote_029.py` → 29 verbetes marcados; todas as 36 palavras do plano localizadas.
- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 58 expressões)
- `cargo test` → 42 testes verdes
