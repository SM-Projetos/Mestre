#!/usr/bin/env python3
"""Lote 017 — corrige exemplos-placeholder em verbetes existentes.

Entrada: lote017_examples.json, formato {"sense_id": ["exemplo 1", "exemplo 2"]}.
Substitui a lista de exemplos da acepção informada. Não altera outros campos.
Idempotente: o processo pode ser repetido sem efeitos colaterais.
"""
import json
import glob
import sys

PLAN_FILE = "lote017_examples.json"


def main() -> int:
    with open(PLAN_FILE, encoding="utf-8") as fh:
        plan = json.load(fh)
    pending = dict(plan)
    applied = []
    placeholder_left = 0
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
                if sid in pending:
                    sense["examples"] = pending.pop(sid)
                    applied.append(sid)
                    touched = True
                else:
                    for ex in sense.get("examples", []):
                        if "no contexto apresentado" in ex:
                            placeholder_left += 1
            if touched:
                out.append(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
                changed = True
            else:
                out.append(raw)
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print(f"Exemplos substituídos: {len(applied)} acepções; restantes com placeholder: {placeholder_left}")
    if pending:
        print("IDs não localizados:", file=sys.stderr)
        for sid in sorted(pending):
            print(" -", sid, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
