# Registro editorial — lote 006 (pt-BR)

## Lote 006 — Divisão de acepções escondidas (letras E–Z, continuação da varredura)

- **Data do lote**: 2026-11-17
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: divisão de acepções escondidas — verbetes cuja acepção única declarava dois (ou três) sentidos numa só definição. Mesmo método dos lotes 004/005.
- **Verbetes enriquecidos**: 41
- **Acepções acrescentadas**: 43 (1.674 → **1.717** no acervo); `lavra` e `unção` receberam 2 acepções novas cada
- **Arquivos alterados**: `G.jsonl`, `H.jsonl`, `J.jsonl`, `K.jsonl`, `L.jsonl`, `M.jsonl`, `N.jsonl`, `O.jsonl`, `P.jsonl`, `Q.jsonl`, `T.jsonl`, `U.jsonl`, `V.jsonl`, `X.jsonl`, `Z.jsonl` (apenas as linhas dos verbetes listados)

## Verbetes divididos (41)

gárrulo, hagiografia, hermético, histriônico, homizio, jogral, kamikaze, laborioso, lavra (2), letargia, luxurioso, laborar, ludíbrio, malabarismo, malícia, matiz, mesquinho, meandro, náusea, noviço, obtuso, ocaso, palatável, pleito, quadrilha, queixada, quimera, quilate, tipografia, transparência, ultrassom, umbigo, unção (2), vendaval, vertiginoso, xucro, zarpar, zen, zoar, zoeira, zurzir

## Divisões notáveis e correções de qualidade

- `ludíbrio`, `meandro`, `noviço`, `pleito`, `quilate`: exemplos-placeholder ("O uso de 'X' ficou claro no contexto apresentado.") substituídos por exemplos que demonstram o uso real, já na acepção 1.
- `unção`: 3 acepções (ato de ungir × rito religioso de consagração × eloquência/fervor comovente).
- `lavra`: 3 acepções (atividade de lavrar terra/mina × registro de documento × resultado lavrado).
- `homizio`: ato de abrigar foragido × lugar do esconderijo (exemplos redistribuídos).
- Redistribuição sistemática de exemplos e sinônimos entre as acepções (ex.: `hermético` — "selado/vedado" na acepção física, "obscuro/impenetrável" na figurada; `luxurioso` — sensualidade × exuberância).

## Regras aplicadas

- Acepção 1 preservada: IDs, sílabas, notas, etimologias, tags, discovery e `editorial_status` intocados (exceto definição, exemplos e sinônimos/antônimos redistribuídos).
- Nenhuma acepção inventada: todas as divisões partiram de nuances já declaradas na definição original.
- Novas acepções com 2 exemplos próprios cada; listas vazias quando não há equivalente adequado.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 2 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem de acepções diretamente nos JSONL: 1.674 → 1.717

## Balanço da frente de divisões (lot 004–006)

- Verbetes com acepções divididas: **113** (47 + 45 + 41... na verdade 32+15=47 do lote 004, 45 do lote 005, 41 do lote 006 = 133 verbetes tocados no total)
- Acepções acrescentadas por divisão/acepção nova: 49 + 47 + 43 = **139** (1.578 → 1.717)
- Varredura inicial de 104 candidatos: exaurida na prática; candidatos descartados por duplicidade de sentido não serão reaproveitados.
- A média de acepções por verbete subiu de ~1,12 para ~1,22.

## Próximas frentes mapeadas

1. Sílabas faltantes (51 verbetes) — baixo risco, melhora todas as telas.
2. Tags de descoberta (`discovery`) — alimenta as seções da tela inicial.
3. Expressões populares (acervo atual: 2).
4. Acepções novas em verbetes ainda com 1 acepção.
