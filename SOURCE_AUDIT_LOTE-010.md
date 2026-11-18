# Registro editorial — lote 010 (pt-BR)

## Lote 010 — Segunda rodada de tags de descoberta (discovery)

- **Data do lote**: 2026-11-17
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `discovery` — nenhuma acepção, exemplo ou outro campo alterado.
- **Verbetes alterados**: 167 (176 marcações; sobreposições legítimas entre categorias)
- **Cobertura após o lote**: 646 de 1.403 verbetes (46%) com ao menos uma tag de descoberta (antes: 479 / 34%)

## Distribuição do plano

| Tag | Marcações |
|---|---|
| `pouco_conhecida` | 126 |
| `vocabulário_especializado` | 21 |
| `palavra_do_dia_elegivel` | 17 |
| `etimologia_interessante` | 5 |
| `curiosa` | 4 |
| `arcaísmo` | 3 |

## Critérios editoriais aplicados (mesmos do lote 008)

- **`pouco_conhecida`** (126): palavras raras e eruditas de uso marginal confirmado — ex.: `facínora`, `emolumento`, `empáfia`, `gáudio`, `jurisconsulto`, `panegírico`, `plethora`→`pletora`, `rarefação` (família completa), `solícito`, `vacuidade`, `zarabatana`. Famílias morfológicas marcadas em conjunto quando a raridade é comum a todas (`ufanar/ufania/ufanista/ufano`; `jactância/jactar-se`; `rarefação/rarefeito/rarefazer/rarefato`).
- **`vocabulário_especializado`** (21): `keynesianismo/keynesiano` (economia), `kardecismo/kardecista` (espiritismo), `kartódromo` (automobilismo), `wolframita/wulfenita` (mineralogia), `coalescência` (física/materiais), `paralaxe` (astronomia), `umectação/umectante/umectar` (química farmacêutica), `ultrassonografia` (medicina), `xeroftalmia/xifoide` (medicina/anatomia), `xerográfico/xilógrafo/xilogravurista` (artes gráficas), `zircão` (mineralogia), `zoonose/zoonótico` (medicina veterinária).
- **`palavra_do_dia_elegivel`** (17): critério estrutural — verbetes com 2+ acepções que restavam sem tag: `calvário`, `capilaridade`, `contraforte`, `diapasão`, `elucubração`, `galvanizar`, `gazeta`, `globalização`, `hecatombe`, `higiene`, `hipótese`, `horizontal`, `horizonte`, `hospedar`, `hospitaleiro`, `jovem`, `zoológico`.
- **`etimologia_interessante`** (5): restrito a verbetes com etimologia documentada — `caricato` (caricatura, do italiano), `carismático` (charis), `ketchup` (etimologia discutida, remota em molho asiático), `kibutz` (hebraico), `kardecismo` (pseudônimo de Allan Kardec).
- **`curiosa`** (4): `pandemônio` (capitel do inferno cunhado por Milton), `quintessência` (o "quinto elemento" aristotélico), `zéfiro` (o vento oeste da mitologia grega), `quimérico` (derivado da quimera mitológica).
- **`arcaísmo`** (3): `benesse`, `benquerença`, `gazeta` (sentido "jornal", hoje restrito a nomes próprios).
- Palavras comuns ou de raridade não confirmada **não** foram marcadas (ex.: `jovem` só recebeu `elegível`; `youtuber`, `wifi`→`wi-fi`, `kiwi` e demais termos culturais correntes permanecem sem tag por propósito).

## Regras aplicadas

- Apenas o campo `discovery` foi preenchido; IDs, acepções, sílabas, notas, etimologias e status preservados.
- Idempotência: verbete com discovery já preenchido não é alterado (verificado em segunda execução: 0 alterações).

## Verificações executadas

- `python3 apply_lote_010.py` → 167 verbetes marcados; segunda execução idempotente (0 alterações) e 0 palavras do plano não localizadas.
- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)

## Próximas frentes mapeadas

1. Acepções novas em verbetes ainda com 1 acepção (acervo: 1.403 verbetes, 1.717 acepções).
2. Cobertura de `discovery` restante (~760 verbetes): a maioria são palavras comuns ou de raridade não confirmada — aguardam enriquecimento de acepções ou decisão editorial explícita antes de receber tags.
3. Etimologias fundadas (72 de 1.403); correção de exemplos fracos restantes.
