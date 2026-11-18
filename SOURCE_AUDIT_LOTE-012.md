# Registro editorial — lote 012 (pt-BR)

## Lote 012 — Segundas acepções em verbetes com uma só acepção (segunda leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: novas acepções atestadas em verbetes que tinham apenas uma acepção, além de divisão de acepções amassadas.
- **Verbetes enriquecidos**: 16
- **Acepções acrescentadas**: 16 (1.737 → **1.753** no acervo)
- **Arquivos alterados**: `B.jsonl`, `C.jsonl`, `D.jsonl`, `E.jsonl`, `L.jsonl`, `P.jsonl`, `Q.jsonl`, `R.jsonl`, `T.jsonl`, `U.jsonl`, `V.jsonl` (apenas as linhas dos verbetes listados)

## Verbetes enriquecidos (16)

beatitude, canônico (divisão), capitular, comensal (divisão), desígnio, endossar, lacre, lapso (divisão), pagão, paliativo (divisão), quartel, rasteiro, ungir, vacilar, valência, vertigem

## Divisões de acepções amassadas

- `canônico`: conforme o cânon eclesiástico × padrão/modelo reconhecido (matemática, informática, literatura).
- `comensal`: pessoa que come à mesma mesa × organismo em associação biológica comensal.
- `lapso`: intervalo de tempo × erro breve involuntário (lapsus).
- `paliativo`: adjetivo "que alivia sem curar" × substantivo "o que alivia temporariamente".

## Acepções novas atestadas (destaques)

- `endossar`: transmitir titularidade de título de crédito por endosso (além do sentido "apoiar", já na acepção 1).
- `beatitude`: cada uma das bem-aventuranças do Sermão da Montanha.
- `desígnio`: propósito atribuído à providência ou a vontade superior.
- `capitular`: redigir ou dividir em capítulos.
- `lacre`: cor vermelho-escura.
- `pagão`: inculto, rústico (figurado, com marcação).
- `quartel`: quarta parte (antigo, com marcação).
- `rasteiro`: vil, aviltado (figurado, com marcação).
- `ungir`: designar para cargo ou missão elevada.
- `vacilar`: errar, gafear (informal, com marcação).
- `valência`: conjunto de relações exigidas por um verbo (linguística).
- `vertigem`: atordoamento figurado diante de profusão ou intensidade.

## Regras aplicadas

- Marcações de registro entre parênteses onde pertinente: "(figurado)", "(antigo)", "(informal)".
- Acepção 1 preservada, exceto nos verbetes com divisão (definições separadas, exemplos redistribuídos).
- IDs estáveis; novas acepções com ID `<id>-2` e 2 exemplos próprios cada.
- Candidatos avaliados e descartados por duplicidade: `desfecho`, `tatear`, `honraria`, `vestígio`.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem de acepções diretamente nos JSONL: 1.737 → 1.753
