# Pacote pt-BR / en — Inglês

## Estado atual: semeadura

Este diretório contém o lote de **semeadura editorial** do idioma inglês:
sete verbetes e duas expressões com o único propósito de **validar o fluxo
de dados multilíngue** (construção de banco, pesquisa, palavra do dia e
expressão popular por idioma).

- Definições e exemplos redigidos de forma original, sem copiar verbetes
  de obras protegidas.
- Etimologias restritas a informações amplamente documentadas e correntes.
- Todos os registros estão com `editorial_status: "draft"` — nada aqui é
  conteúdo pronto para distribuição.
- Pronúncias fonéticas não foram preenchidas (inglês tem variâncias
  regionais relevantes; exigem conferência individual).

## Pendências editoriais

- Conferência lexicográfica individual de cada acepção, exemplo e
  relação semântica.
- Definição da variante do inglês a ser adotada pelo pacote
  (internacional, britânica, americana) antes da ampliação do acervo.
- Decisão editorial sobre as seções de descoberta: as palavras de
  semeadura são comuns e não receberam tags de descoberta.

## Estrutura

```
en/
  entries/*.jsonl   (por letra inicial)
  expressions.jsonl
  manifest.json     (gerado por tools/build_database.py)
  en.db             (gerado; não versionado)
```
