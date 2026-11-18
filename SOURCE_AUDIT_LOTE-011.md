# Registro editorial — lote 011 (pt-BR)

## Lote 011 — Segundas e terceiras acepções em verbetes com uma só acepção

- **Data do lote**: 2026-11-17
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: novas acepções atestadas em verbetes que tinham apenas uma acepção, além de divisão de acepções amassadas encontradas nesse grupo.
- **Verbetes enriquecidos**: 18
- **Acepções acrescentadas**: 20 (1.717 → **1.737** no acervo)
- **Arquivos alterados**: `C.jsonl`, `E.jsonl`, `I.jsonl`, `J.jsonl`, `L.jsonl`, `M.jsonl`, `P.jsonl`, `R.jsonl`, `S.jsonl`, `T.jsonl`, `U.jsonl`, `X.jsonl` (apenas as linhas dos verbetes listados)

## Verbetes enriquecidos (18)

calafrio (divisão), carência, ensejo, escrúpulo, exílio, iconoclasta, jurisdição, lisonja, malicioso, metrópole, patente (divisão, 2 acepções novas), refratário, sancionar (divisão), terminal (divisão, 2 acepções novas), transação, uniforme (divisão), xeque, xícara

## Divisões de acepções amassadas

- `patente`: adjetivo "evidente" × documento de invenção × posto militar (3 acepções; `part_of_speech` corrigido para adjetivo + substantivo feminino).
- `sancionar`: aprovar formalmente uma lei × aplicar sanção/punição.
- `terminal`: adjetivo "final" × estação de transporte × equipamento de acesso a sistema (3 acepções; `part_of_speech` corrigido).
- `uniforme`: adjetivo "homogêneo" × vestimenta padronizada (`part_of_speech` corrigido).
- `calafrio`: sensação física de frio com tremor × arrepiamento por medo/emoção/repulsa.

## Correção de qualidade

- `refratário`: exemplos-placeholder da acepção 1 ("O uso de 'refratário' ficou claro no contexto apresentado.") substituídos por exemplos reais.

## Acepções novas atestadas (destaques)

- `carência`: prazo inicial sem direito a benefício/cobertura (planos, seguros, previdência).
- `ensejo`: porção de mar abrigada para embarcações.
- `escrúpulo`: antiga unidade de massa farmacêutica (~1,296 g).
- `iconoclasta`: partidário da destruição de imagens religiosas (movimento iconoclasta bizantino).
- `xeque`: título de dignidade árabe/muçulmana (distinto do sentido de xadrez, já na acepção 1).
- `xícara`: medida caseira de quantidade.
- `metrópole`: na relação colonial, potência dominante.
- `transação`: acordo com concessões mútuas para encerrar disputa.

## Regras aplicadas

- Acepção 1 preservada (exceto nos verbetes com divisão, onde a definição foi separada com os exemplos redistribuídos).
- IDs estáveis; novas acepções com IDs `<id>-2`/`<id>-3` e 2 exemplos próprios cada.
- Nenhuma acepção inventada: todas partem de usos atestados e correntes ou documentados em dicionários de referência.
- Candidatos avaliados e descartados por já terem o sentido coberto na acepção 1: `colóquio`, `joguete`.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem de acepções diretamente nos JSONL: 1.717 → 1.737
