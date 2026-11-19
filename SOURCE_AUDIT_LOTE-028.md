# Registro editorial — lote 028 (pt-BR)

## Lote 028 — Tag estrutural `palavra_do_dia_elegivel` para verbetes com 2+ acepções

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: marcação `discovery` estrutural — nenhum outro campo alterado, além de preservar tags existentes.
- **Verbetes marcados neste lote**: 103 (antes 270 → **agora 373 elegíveis**, todos os verbetes com ≥2 acepções)
- **Cobertura de `discovery`**: 646 → **718** verbetes com ≥1 tag

## Critério aplicado

O mesmo dos lotes 008 e 010: verbete com **duas ou mais acepções revisadas** está elegível à Palavra do Dia. Aplica-se a todas as divisões feitas desde então (lotes 011, 012, 013, 025 e 026): cada verbete que passou a ter ≥2 acepções recebe a tag, se ainda não a possuía.

## Distribuição final das tags

| Tag | Verbetes |
|---|---|
| `palavra_do_dia_elegivel` | 373 |
| `pouco_conhecida` | 250 |
| `vocabulário_especializado` | 92 |
| `arcaísmo` | 19 |
| `curiosa` | 17 |
| `regionalismo` | 17 |
| `etimologia_interessante` | 16 |

(Um verbete pode ter mais de uma tag; 718 verbetes possuem ≥1 tag.)

## Regras aplicadas

- Tags existentes preservadas; a marcação é apenas aditiva.
- Idempotência: verbetes já com a tag não são alterados.
- Nenhuma outra classificação foi aplicada neste lote.

## Verificações executadas

- `python3 apply_lote_028.py` → 103 verbetes marcados; segunda execução idempotente (0).
- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 58 expressões)
- `cargo test` → 42 testes verdes
