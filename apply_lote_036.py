#!/usr/bin/env python3
"""Lote 029 — terceira rodada de tags de descoberta (adição, não substituição).

Entrada: lote036_discovery.json, formato {"tag": ["palavra", ...]}.
Adiciona as tags listadas a cada verbete que já possui ou não discovery;
nunca remove tags existentes. Idempotente.
Palavras do plano não localizadas no acervo são reportadas.
"""
import json
import glob
import sys

PLAN_FILE = "lote036_discovery.json"


def main() -> int:
    with open(PLAN_FILE, encoding="utf-8") as fh:
        plan = json.load(fh)
    word_to_tags = {}
    for tag, words in plan.items():
        for word in words:
            word_to_tags.setdefault(word.casefold(), []).append(tag)
    applied = []
    for path in sorted(glob.glob("dictionaries/pt-BR/entries/*.jsonl")):
        with open(path, encoding="utf-8") as fh:
            raw_lines = fh.readlines()
        changed = False
        out = []
        for raw in raw_lines:
            line = raw.strip()
            if not line:
                out.append(raw)
                continue
            try:
                entry = json.loads(line)
            except json.JSONDecodeError:
                out.append(raw)
                continue
            word = entry.get("word", "").casefold()
            if word not in word_to_tags:
                out.append(raw)
                continue
            tags = word_to_tags.pop(word)
            disco = list(entry.get("discovery", []))
            changed_this = False
            for t in tags:
                if t not in disco:
                    disco.append(t)
                    changed_this = True
            if not changed_this:
                out.append(raw)
                continue
            entry["discovery"] = disco
            out.append(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
            applied.append(entry["id"])
            changed = True
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print(f"Verbetes com tags acrescentadas: {len(applied)}")
    print("Plano por categoria:", {t: len(w) for t, w in plan.items()})
    if word_to_tags:
        print(f"Palavras do plano não encontradas: {len(word_to_tags)}", file=sys.stderr)
        for w in sorted(word_to_tags):
            print(" -", w, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
