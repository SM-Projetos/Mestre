# Registro editorial — lote 027 (pt-BR)

## Lote 027 — Expressões populares (segunda leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: adição de expressões idiomáticas ao `expressions.jsonl`.
- **Expressões antes**: 33 (lote 009) → **agora: 58**

## Critérios editoriais

- Expressões idiomáticas brasileiras bem atestadas, de uso corrente e conhecido.
- Cada registro: `id` (slug normalizado, conforme validador), `expression`, `meaning` objetivo, **2 exemplos** próprios e naturais, `region` ("Brasil"), `context` ("coloquial"), `tags` (vazia).
- Nenhuma expressão inventada; todas partem de uso corrente atestado.
- Verificada a ausência de duplicatas com as 33 expressões do lote 009 e com os verbetes.

## Expressões incluídas (25)

colocar a mão no fogo; dar o ar da graça; chutar o balde; deixar na mão; forçar a barra; fazer cera; bater as botas; cuca fresca; dor de cotovelo; bater perna; quebrar a cabeça; quebrar a cara; colocar os pingos nos ii; cair no conto do vigário; virar o jogo; encher a bola; segurar a onda; sair pela tangente; fazer ouvidos de mercador; tomar vergonha na cara; dar a mão à palmatória; fazer figa; deitar e rolar; bater na madeira; não dar ponto sem nó

## Regras aplicadas

- Apenas `expressions.jsonl` foi alterado; verbetes intocados.
- Arquivo gravado com mesmo formato compacto (UTF-8, sem comentários ou marcadores).

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK (1.403 verbetes, **58 expressões**)
- `python3 -m tools.check_duplicates pt-BR` → OK
- `python3 -m tools.build_database pt-BR` → banco reconstruído
- `cargo test` → 42 testes verdes
