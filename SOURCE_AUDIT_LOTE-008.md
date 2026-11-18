# Registro editorial — lote 008 (pt-BR)

## Lote 008 — Tags de descoberta (discovery)

- **Data do lote**: 2026-11-17
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `discovery` — nenhuma acepção, exemplo ou outro campo alterado.
- **Verbetes alterados**: 479 marcações em verbetes únicos (um verbete pode receber mais de uma tag)
- **Arquivos alterados**: todos os JSONL de A a Z (apenas o campo `discovery` das linhas listadas)

## Distribuição do plano

| Tag | Verbete marcados |
|---|---|
| `palavra_do_dia_elegivel` | 253 |
| `pouco_conhecida` | 124 |
| `vocabulário_especializado` | 71 |
| `regionalismo` | 17 |
| `arcaísmo` | 16 |
| `curiosa` | 13 |
| `etimologia_interessante` | 11 |

## Critérios editoriais aplicados

- **`palavra_do_dia_elegivel`**: critério estrutural — todos os verbetes com **duas ou mais acepções revisadas** (definições, exemplos e relações semânticas por acepção), independentemente da raridade da palavra. As seções "Palavra do dia" e "Explorar palavras" podem filtrar por gênero, frequência ou letras a partir deste conjunto.
- **`pouco_conhecida`**: palavras raras e eruditas de uso marginal na comunicação cotidiana (ex.: `abscôndito`, `batráquio`, `hebetude`, `nimiedade`, `quidam`, `sorumbático`). Seleção baseada em conhecimento editorial da raridade real de cada palavra — nenhuma marcação automática por tamanho ou aparência.
- **`vocabulário_especializado`**: termos de domínios técnicos com uso previsível em contexto especializado — medicina e saúde (`decúbito`, `neoplasia`, `sarcopenia`, `xerostomia`), física e astronomia (`entropia`, `lúmen`, `quasar`, `quântico`), linguística e lógica (`desinência`, `semiótica`, `silogismo`), botânica e zoologia (`xerófito`, `ungulado`, `quelônio`), mineralogia e geologia (`kimberlito`, `tectônico`), matemática (`tetraedro`, `paralelogramo`), música e artes (`xilofone`, `xilografia`).
- **`regionalismo`**: brasileirismos regionais e populares identificados como tais (`gambiarra`, `xodó`, `xaxado`, `zabumba`, `xilindró`, `cafua`, `janota`).
- **`arcaísmo`**: palavras antigas ou em desuso (`alvíssaras`, `debalde`, `ledo`, `guisa`, `jaez`, `jogral`, `malquerença`, `vetusto`).
- **`curiosa`**: palavras com particularidade estrutural ou história notória (`oxímoro`, `palíndromo`, `quiproquó`, `galimatias`, `kamikaze`, `zigue-zague`, `xifópago`, `quimera`).
- **`etimologia_interessante`**: restrito a verbetes que possuem etimologia documentada no campo `etymology` (ex.: `kaiser` < César; `kamikaze` = "vento divino"; `karaokê` = "orquestra vazia"; `balbuciar`, reduplicação infantil). Nenhuma tag de etimologia foi aplicada a verbete sem fonte registrada.
- Sobreposições são legítimas e intencionais (ex.: `kamikaze` recebe `curiosa` + `etimologia_interessante` + `palavra_do_dia_elegivel`; `jogral` recebe `arcaísmo` + `palavra_do_dia_elegivel`).

## Regras aplicadas

- Apenas o campo `discovery` foi preenchido (estava vazio em todos); IDs, acepções, sílabas, notas, etimologias e status preservados.
- Idempotência: verbete com discovery já preenchido não é alterado.
- Classificação manual e justificada, conforme o EDITORIAL_GUIDE.md (§10.1): nenhuma palavra foi rotulada apenas por tamanho, forma ou suposição.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 2 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)

## Cobertura e próximos passos

- Cobertura atual: 479 de 1.403 verbetes (34%) com ao menos uma tag de descoberta.
- O restante do acervo permanece sem tag de propósito: verbetes com uma única acepção revisada ou de raridade não confirmada aguardam os próximos lotes (acepções novas primeiro, tags na sequência).
- Próximas frentes: expressões populares (acervo atual: 2) e acepções novas em verbetes ainda com 1 acepção.
