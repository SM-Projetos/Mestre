# Pacote es — Espanhol

## Estado atual: semeadura

Este diretório contém o lote de **semeadura editorial** do idioma espanhol:
três verbetes com o único propósito de **validar o fluxo multilíngue**
(construção de banco, pesquisa, palavra do dia e relações entre acepções).

- Definições e exemplos redigidos de forma original, sem copiar verbetes
  de obras protegidas.
- Todos os registros estão com `editorial_status: "draft"` — nada aqui é
  conteúdo pronto para distribuição.

## Pendências editoriais

- Revisão individual de cada acepção, exemplo e relação semântica.
- Expansão do acervo com entradas suplementares, respeitando os
  critérios de qualidade e revisão do projeto.
- Pronúncias fonéticas (variam por região; exigem conferência
  individual).
- Expressões idiomáticas do espanhol (a serem semeadas em fase posterior).

## Estrutura

```
es/
  entries/*.jsonl   (por letra inicial)
  expressions.jsonl (se aplicável)
  manifest.json     (gerado por tools/build_database.py)
  es.db             (gerado; não versionado)
```
