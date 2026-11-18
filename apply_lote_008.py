#!/usr/bin/env python3
"""Lote 008 — preenche as tags de descoberta (discovery).

Entrada: lote008_discovery.json, formato {"tag": ["palavra", ...]}.
Só atua em verbetes cujo campo discovery está vazio. Idempotente.
Palavras não localizadas no acervo são reportadas (chave: palavra, não id).
"""
import json
import glob
import sys

PLAN_FILE = "lote008_discovery.json"

ORDER = [
    "pouco_conhecida",
    "curiosa",
    "etimologia_interessante",
    "regionalismo",
    "arcaísmo",
    "vocabulário_especializado",
    "palavra_do_dia_elegivel",
]


def main() -> int:
    with open(PLAN_FILE, encoding="utf-8") as fh:
        plan = json.load(fh)
    word_to_tags = {}
    for tag in ORDER:
        for word in plan.get(tag, []):
            word_to_tags.setdefault(word.casefold(), []).append(tag)
    applied, not_found = [], []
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
            if entry.get("discovery"):
                out.append(raw)
                continue
            entry["discovery"] = word_to_tags[word]
            out.append(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
            applied.append(entry["id"])
            word_to_tags.pop(word)
            changed = True
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print(f"Verbetes com tags de descoberta: {len(applied)}")
    counts = {t: len(plan[t]) for t in ORDER}
    print("Plano por categoria:", counts)
    if word_to_tags:
        not_found = list(word_to_tags)
        print(f"Palavras do plano não encontradas no acervo: {len(not_found)}", file=sys.stderr)
        for w in sorted(not_found):
            print(" -", w, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
