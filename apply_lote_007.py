#!/usr/bin/env python3
"""Lote 007 — completa as divisões silábicas faltantes (letras K, L, W, X, Y, Z).

Entrada: planos JSON com formato {"palavra": "sí-la-bas"}. Só atua quando o
verbete não possui lista de sílabas preenchida. Idempotente.
"""
import json
import glob
import sys

DATA_FILES = [
    "lote007_silabas_A.json",
    "lote007_silabas_B.json",
    "lote007_silabas_C.json",
]


def load_plan():
    plan = {}
    for f in DATA_FILES:
        with open(f, encoding="utf-8") as fh:
            plan.update(json.load(fh))
    return {w.casefold(): syl.split("-") for w, syl in plan.items()}


def main() -> int:
    plan = load_plan()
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
            if word not in plan:
                out.append(raw)
                continue
            if entry.get("syllables"):
                out.append(raw)
                continue
            entry["syllables"] = plan[word]
            out.append(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
            applied.append(entry["id"])
            changed = True
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print(f"Sílabas preenchidas: {len(applied)}")
    # verificação real: conta verbetes ainda sem sílabas no acervo
    restantes = 0
    for path in glob.glob("dictionaries/pt-BR/entries/*.jsonl"):
        for line in open(path, encoding="utf-8"):
            s = line.strip()
            if not s:
                continue
            o = json.loads(s)
            if not o.get("syllables"):
                restantes += 1
                print(" - sem sílabas:", o["word"], file=sys.stderr)
    return 0 if restantes == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
