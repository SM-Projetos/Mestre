#!/usr/bin/env python3
"""Lote 014 — etimologias fundadas (primeira leva).

Entrada: lote024_etimologias.json, formato {"id": "texto da etimologia"}.
Só preenche verbetes cujo campo etymology não possui texto. Idempotente.
IDs não localizados são reportados.
"""
import json
import glob
import sys

PLAN_FILE = "lote024_etimologias.json"


def main() -> int:
    with open(PLAN_FILE, encoding="utf-8") as fh:
        plan = json.load(fh)
    pending = dict(plan)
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
            entry_id = entry.get("id", "")
            if entry_id not in pending:
                out.append(raw)
                continue
            text = pending.pop(entry_id)
            etym = entry.get("etymology") or {}
            if etym.get("text"):
                out.append(raw)
                continue
            entry["etymology"] = dict(etym)
            entry["etymology"]["text"] = text
            out.append(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
            applied.append(entry_id)
            changed = True
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print(f"Etimologias preenchidas: {len(applied)}")
    if pending:
        print(f"IDs não localizados no acervo: {len(pending)}", file=sys.stderr)
        for e in sorted(pending):
            print(" -", e, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
