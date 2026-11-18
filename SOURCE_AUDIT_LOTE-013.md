# Registro editorial — lote 013 (pt-BR)

## Lote 013 — Segundas acepções em verbetes com uma só acepção (terceira leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: novas acepções atestadas em verbetes que tinham apenas uma acepção, além de divisão de acepções amassadas.
- **Verbetes enriquecidos**: 7 (mais 1 correção de exemplos)
- **Acepções acrescentadas**: 7 (1.753 → **1.760** no acervo)
- **Arquivos alterados**: `A.jsonl`, `I.jsonl`, `L.jsonl`, `M.jsonl`, `N.jsonl`, `O.jsonl` (apenas as linhas dos verbetes listados)

## Verbetes enriquecidos (7)

abóbada, imaterial, lastro (divisão), libelo (divisão), maciço (com `part_of_speech` corrigido), nicho (divisão), ofício (divisão)

## Divisões de acepções amassadas

- `lastro`: peso de estabilidade (embarcação/estrutura) × base que sustenta ou dá credibilidade.
- `libelo`: escrito de acusação ou crítica veemente × peça formal de acusação judicial.
- `nicho`: reentrância em parede/mobiliário × segmento de mercado.
- `ofício`: profissão/habilidade × comunicação formal entre instituições.

## Acepções novas atestadas

- `abóbada`: céu visto como cúpula (abóbada celeste).
- `imaterial`: sem relevância para o caso; irrelevante.
- `maciço`: massa compacta de rocha ou montanha (substantivo; `part_of_speech` corrigido para adjetivo + substantivo masculino).

## Correção de qualidade

- `ortodoxia`: exemplos-placeholder ("O uso de 'ortodoxia' ficou claro no contexto apresentado.") substituídos por exemplos reais.

## Regras aplicadas

- Acepção 1 preservada, exceto nos verbetes com divisão (definições separadas, exemplos redistribuídos).
- IDs estáveis; novas acepções com ID `<id>-2` e 2 exemplos próprios cada.
- Nenhuma acepção inventada; todas partem de usos atestados.
- Candidatos avaliados e descartados por duplicidade: `acervo` (acervo hereditário já coberto), `decomposição`, `escopo`, `evadir`, `jurisprudência`, `ilustre`, `obséquio`.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem de acepções diretamente nos JSONL: 1.753 → 1.760
