# Registro editorial — lote 009 (pt-BR)

## Lote 009 — Expressões populares

- **Data do lote**: 2026-11-17
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: acervo de expressões idiomáticas (`dictionaries/pt-BR/expressions.jsonl`) — nenhuma alteração em verbetes.
- **Expressões**: 2 (dados de semeadura com `$comment`) → **33** (conteúdo editorial real, sem `$comment`)

## Critérios editoriais

- Todas as expressões são idiomáticas brasileiras **bem atestadas** e de uso corrente e conhecido (gírias e provérbios não foram incluídos neste lote).
- Cada registro contém: `id`, `language`, `expression`, `meaning` (significado objetivo), **2 exemplos** próprios e naturais, `region` ("Brasil"), `context` ("coloquial") e `tags` (vazia por ora).
- IDs derivados da normalização literal da expressão (sem acento, apóstrofo preservado), conforme exigência do validador — ex.: `pt-BR-dar-com-os-burros-n'agua`, `pt-BR-tempestade-em-copo-d'agua`, `pt-BR-botar-a-boca-no-trombone`.
- Os dois registros de semeadura (`pt-BR-quebrar-um-galho`, `pt-BR-pe-de-meia`) foram substituídos pelo acervo real; `quebrar um galho` e `pé de meia` poderão reingressar em lote futuro com edição completa (2 exemplos, contexto, tags).

## Expressões incluídas (33)

pagar o patinho; dar com os burros n'água; mandar as favas; pôr a mão na massa; tomar chá de cadeira; tempestade em copo d'água; engolir sapo; balde de água fria; meter o bedelho; dar o gelo; segurar a barra; deixar na faca; dar bolo; botar a boca no trombone; cair a ficha; ficar de molho; virar a chave; por amor à arte; à queima-roupa; cavalo de batalha; dar canja; arrastar asas; vestir a camisa; tombar do cavalo; encher o saco; santo do pau oco; chorar as pitangas; meter os pés pelas mãos; apertar o cinto; mão na roda; jogar a toalha; por água abaixo; pisar em ovos

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas." (1.403 verbetes, 33 expressões)
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, **33 expressões**)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração); confirmado que nenhum teste dependia das expressões de semeadura removidas

## Próximas frentes mapeadas

1. Acepções novas em verbetes ainda com 1 acepção (acervo: 1.403 verbetes, 1.717 acepções).
2. Ampliação da cobertura de `discovery` (restam ~900 verbetes sem tag).
3. Etimologias fundadas (72 de 1.403 verbetes); correção de exemplos fracos restantes.
4. Reingresso de `quebrar um galho` e `pé de meia` com edição completa.
