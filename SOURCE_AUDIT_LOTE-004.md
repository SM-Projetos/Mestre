# Registro editorial — lote 004 (pt-BR)

## Lote 004 — Divisão de acepções escondidas + acepções novas

- **Data do lote**: 2026-11-17
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: dois tipos de enriquecimento em um mesmo lote:
  1. **Divisão de acepções escondidas** — verbetes cuja acepção única já declarava dois sentidos numa só definição ("também pode significar…", "por extensão…", "em sentido figurado…"). A definição da acepção 1 foi restrita ao primeiro sentido; o segundo sentido virou acepção 2, com exemplos próprios.
  2. **Acepções novas** — segunda acepção distinta, atestada e redigida originalmente.
- **Verbetes enriquecidos**: 47
- **Acepções acrescentadas**: 49 (1.578 → **1.627** no acervo)
- **Arquivos alterados**: `A.jsonl`, `B.jsonl`, `C.jsonl`, `D.jsonl`, `E.jsonl`, `F.jsonl`, `G.jsonl`, `H.jsonl`, `I.jsonl`, `L.jsonl`, `M.jsonl`, `N.jsonl`, `O.jsonl`, `P.jsonl`, `T.jsonl` (apenas as linhas dos verbetes listados; demais linhas intocadas)

## Verbetes por tipo de edição

**Divisão de acepções escondidas (32 verbetes):**
abrigar, abstração, amálgama, apócrifo, benigno, bitola, brando, caduco, candente, cataclismo, catarse, crisol, depreciação, defesa, definição (2 novas acepções), desabrochar, dissipar, elidir, enigma, ermo, flagelo, florescer, fulgor, furor, glosa, hecatombe, holofote, manancial, naufrágio, patrimônio, tangível, trágico

**Acepções novas (15 verbetes):**
antítese, brio, candor (marcada literário), dedução (contabilidade/direito), democracia (organização coletiva), dependência (2 acepções novas: cômodo anexo; sujeição a substância), deslumbrar (ofuscar pela luz), estigma (botânica: parte do pistilo), imergir (envolver-se profundamente), litígio (contenda figurado), metamorfose (biologia), olfato (intuição/percepção), palato (paladar, literário), paradigma (gramática: conjugação/declinação), testamento (figurado: legado final)

**Correção de qualidade incluída no lote:**
- `litígio`: os exemplos da acepção 1 eram placeholders ("O uso de 'litígio' ficou claro no contexto apresentado.") e foram substituídos por exemplos que demonstram o uso judicial.

## Regras aplicadas

- Acepção 1 preservada: nenhum verbete foi apagado; IDs, sílabas, notas, etimologias, tags, discovery e `editorial_status` intocados (exceto os campos declaradamente revisados: definição, exemplos, sinônimos/antônimos das acepções listadas).
- Nenhuma acepção inventada: todas as divisões partiram de nuances já presentes na definição original; as acepções novas são usos atestados e de baixo risco.
- Acepções novas de registro restrito levam marcação entre parênteses no início da definição (ex.: "(Literário)", "(Botânica)").
- Sinônimos/antônimos por acepção; onde não há equivalente adequado, a lista fica vazia (nunca preenchida com palavras apenas temáticas).

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco `dictionaries/pt-BR/pt-BR.db` reconstruído (1.403 verbetes, 2 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
- Contagem de acepções diretamente nos JSONL: 1.578 → 1.627

## Limitações e observações

- O script `apply_lote_004.py` (idempotente) e os planos `lote004_divisoes_{A,B,C,D}.json` documentam exatamente o que foi alterado por verbete; podem ser estendidos nos próximos lotes.
- A divide-based approach alcança o maior ganho por esforço: vários dos verbetes restantes com 1 acepção ainda têm nuances amassadas na definição (ex.: `sanção`, `segregar`, `tempestade`, `limiar`, `paralelo`), candidatos naturais ao lote 005.
- Pronúncia e etimologia continuam intocadas (0 pronúncias; 72 etimologias preservadas; nenhuma acrescentada neste lote).
