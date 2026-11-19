# Registro editorial — lote 037 (pt-BR): Portões A e B do protocolo de revisão

## Escopo

- **Data do lote**: 2026-11-19
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Objetivo**: implementar o protocolo de revisão de 2 portões para promover o acervo de `draft` para `reviewed`.

## Protocolo de revisão (definido neste lote)

**Portão A — auditoria mecânica** (`_gate_a.py`, método inspirado no checklist do §6):
1. Campos obrigatórios presentes (id, idioma, palavra, classe, status);
2. Sílabas presentes e `concatenação(sílabas) == palavra` (ignora hífens);
3. Cada acepção com definição e **≥2 exemplos**;
4. Zero placeholders e marcadores proibidos;
5. Sinônimos/antônimos como listas válidas;
6. Etimologia nunca com marcador de ausência (ausência = omissão, §2.1);
7. IDs de acepções únicos; 8. Exemplos não duplicados por acepção.

**Portão B — revisão integrada verbete a verbete** (§6): leitura completa de cada verbete da letra (definição, exemplos, sílabas, etimologia, classes), com correção caso necessário; delimita a promoção por lote — apenas a letra lida integralmente é promovida.

## Portão A — resultado e correções

Auditoria inicial: **598 falhas**:

| Categoria | Qtde | Correção |
|---|---|---|
| Exemplos < 2 por acepção | 589 | Acrescentados 589 segundos exemplos originais |
| Sílabas divergentes da palavra | 6 | Corrigidas (`estigma`, `factual`, `generico`, `homizio`, `limitrofe`, `paralisante`) |
| Etimologia com marcador de ausência | 3 | Chave `etymology` removida (omissão legítima, §2.1) |

- Exemplos acrescentados por letra: A–M: 46 · N–S: 185 + 94 (R/S) · T–Z: 134 + 131 → total **589**.
- `aguilhão-1`: exemplo figurado indevidamente na acepção literal → substituído por exemplo literal.

**Portão A final: 1.403 verbetes auditados, 0 falhas.**

## Portão B — letra A (piloto)

- Leitura integral dos **55 verbetes** da letra A: definições, exemplos, sílabas, etimologia e classes conferidas.
- 1 problema encontrado e corrigido (`aguilhão-1`).
- **Letra A promovida para `reviewed`: 55 verbetes.** Demais letras permanecem `draft` até o Portão B respectivo.

## Verificações executadas

- `python3 _gate_a.py` → "Portão A: 1403 verbetes auditados, 0 falhas."
- `python3 -m tools.validate_entries pt-BR` → OK
- `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 60 expressões)
- `cargo test` → 42 testes verdes

## Próximos passos

- Portão B letra a letra (B→Z), promovendo somente o que foi lido; estimar ~25–30 verbetes por lote/iteração.
