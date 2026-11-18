# Registro editorial — lote 017 (pt-BR)

## Lote 017 — Correção de exemplos-placeholder e conformidade com as novas regras

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: correção de exemplos e auditoria do acervo contra o EDITORIAL_GUIDE.md atualizado (§2.1/§2.3/§2.4).
- **Verbetes alterados**: 90 (apenas o campo `examples` da acepção 1)
- **Exemplos substituídos**: 180 frases reais (2 por verbete)

## Auditoria inicial (conformidade com as novas regras)

- **Marcadores como valores no JSONL** (`“Não se aplica.”`, `“Não disponível.”`, etc.): **0 ocorrências** — o acervo já representa ausência por omissão/listas vazias, conforme §2.1.
- **Etimologia**: 1251 verbetes sem a chave `etymology` (omissão correta); 152 com texto documentado (lotes 014–016); nenhuma etimologia com marcador.
- **Exemplos-placeholder** ("O uso de 'X' ficou claro no contexto apresentado."): **90 acepções afetadas** — corrigidas neste lote.
- **Exemplo-placeholder restante no acervo**: **0** após a aplicação.
- **Listas vazias legítimas**: 423 acepções sem sinônimos e 883 sem antônimos — mantidas vazias, conforme a regra de não inventar equivalentes.

## Correções executadas

Os 90 verbetes afetados (ex.: `idôneo`, `imbróglio`, `impetuoso`, `inócuo`, `matreiro`, `nódoa`, `quitação`, `sisudo`) tinham a acepção 1 com o placeholder padrão de exemplos. Substituídos por 2 frases originais e naturais por verbete, demonstrando o uso efetivo. Nenhum exemplo foi copiado de fonte externa; todos redigidos para este projeto.

## Regras aplicadas

- Apenas o campo `examples` foi alterado (acepção 1); nenhuma definição, id, sílaba, tag ou discovery tocado.
- Proibidos placeholders e conteúdo simulado — exemplos devem demonstrar o uso real (§2.3).
- Sinônimos/antônimos ausentes permaneceram listas vazias; nada foi inventado para preencher campos (§2.1/§2.3).

## Verificações executadas

- `python3 apply_lote_017.py` → 90 acepções substituídas; segunda execução idempotente.
- `python3 -m tools.validate_entries pt-BR` → "Validação concluída sem problemas."
- `python3 -m tools.check_duplicates pt-BR` → "Problemas estruturais encontrados: 0"
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes (37 unitários + 5 de integração)
