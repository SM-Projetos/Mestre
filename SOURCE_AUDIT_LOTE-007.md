# Registro editorial — lote 007 (pt-BR)

## Lote 007 — Preenchimento de divisões silábicas (letras K, L, W, X, Y, Z)

- **Data do lote**: 2026-11-17
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `syllables` (divisão silábica) — nenhum conteúdo semântico alterado.
- **Verbetes alterados**: 208 (todas as entradas do acervo sem sílabas preenchidas)
- **Arquivos alterados**: `K.jsonl`, `L.jsonl`, `W.jsonl`, `X.jsonl`, `Y.jsonl`, `Z.jsonl` (apenas o campo `syllables` das linhas listadas; demais campos intocados)

## Detalhamento

Um levantamento revelou **208 verbetes** sem divisão silábica — não apenas 51: as letras **K (23)**, **L (59)**, **W (34)**, **X (51)**, **Y (8)** e **Z (33)** estavam inteiramente sem o campo, e alguns verbetes W–Z tinham a chave presente, porém vazia. Todos foram preenchidos segundo as regras ortográficas de divisão silábica do português brasileiro, incluindo casos especiais:

- **Dígrafos e encontros consonantais**: `ketchup` (ket-chup), `xadrez` (xa-drez), `xisto` (xis-to), `xucro` (xu-cro), `zorra` (zor-ra), `zurrar` (zu-rrar), `labiríntico` (la-bi-rín-ti-co), `lúmpen` (lúm-pen), `widget` (wi-dget).
- **Ditongos e hiatos**: `loquaz` (lo-quaz), `zagueiro` (za-guei-ro), `larápio` (la-rá-pi-o), `lúteo` (lú-te-o), `zoologia` (zo-o-lo-gi-a), `zoológico` (zo-o-ló-gi-co), `xenofilia` (xe-no-fi-lia).
- **Estrangeirismos**: divisão mantida conforme a grafia adotada (`web-site`, `kick-box-ing`, `walk-man`, `work-shop`, `wind-sur-fe`).
- **Compostos com hífen**: sílabas divididas por componente (`watt-ho-ra`, `xe-que-ma-te`, `zi-gue-za-gue`, `yin-yang`).
- **Monossílabos estrangeiros**: `kart`, `kilt`, `kit`, `kitsch`, `web`, `wok`, `yang`, `yen`, `yin`, `zen`, `krill` — uma única sílaba.

## Regras aplicadas

- Apenas o campo `syllables` foi preenchido; IDs, acepções, etimologias, tags, discovery e status preservados.
- Critério de idempotência: verbete com lista já preenchida não é alterado.
- Divisões baseadas na escrita padrão do português brasileiro; nenhuma marcação fonética (IPA) foi acrescentada.

## Verificações executadas

- Contagem pós-aplicação: **0 verbetes sem sílabas** (antes: 208).
- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 2 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)

## Próximas frentes mapeadas

1. Tags de descoberta (`discovery`) — alimenta as seções "Palavras pouco conhecidas", "Palavras curiosas" e "Palavra do dia" da tela inicial (0/1.403 preenchidas).
2. Expressões populares (acervo atual: 2).
3. Acepções novas em verbetes ainda com 1 acepção; correção de exemplos fracos restantes.
