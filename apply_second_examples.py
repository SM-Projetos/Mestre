#!/usr/bin/env python3
"""Lote 037 — acrescenta um segundo exemplo às acepções com 1 exemplo.

Entrada: arquivo JSON {"sense_id": ["exemplo"]}. Acrescenta no final da lista
de exemplos da acepção. Não altera outros campos. Idempotente.
Uso: apply_second_examples.py <plano.json>
"""
import json
import glob
import sys

PLAN_FILE = sys.argv[1]


def main() -> int:
    with open(PLAN_FILE, encoding="utf-8") as fh:
        plan = json.load(fh)
    applied, seen = [], set()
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
            touched = False
            for sense in entry.get("senses", []):
                sid = sense.get("id")
                if sid in plan and sid not in seen:
                    if sense.get("examples") is None:
                        sense["examples"] = []
                    sense["examples"] = sense["examples"] + plan[sid]
                    touched = True
                    applied.append(sid)
                    seen.add(sid)
            if touched:
                out.append(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
                changed = True
            else:
                out.append(raw)
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print(f"Exemplos acrescentados: {len(applied)} acepções")
    missing = set(plan) - seen
    if missing:
        print("IDs não localizados:", file=sys.stderr)
        for sid in sorted(missing):
            print(" -", sid, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
