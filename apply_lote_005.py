#!/usr/bin/env python3
"""Lote 005 — divide acepções escondidas em acepções numeradas.

Entrada: planos JSON (lote005_divisoes_{A,B,C}.json). Chaves por verbete:
  sense1          -> campos a substituir na acepção existente (id -1)
  sense2/sense3   -> acepções novas (id -2/-3)
  part_of_speech  -> substituição opcional da lista de classes do verbete

Preserva IDs, sílabas, notas, etimologia, tags, discovery e status.
Idempotente: se o id da acepção nova já existir, pula.
"""
import json
import glob
import sys

DATA_FILES = [
    "lote005_divisoes_A.json",
    "lote005_divisoes_B.json",
    "lote005_divisoes_C.json",
]


def load_plan():
    plan = {}
    for f in DATA_FILES:
        with open(f, encoding="utf-8") as fh:
            plan.update(json.load(fh))
    return plan


def main() -> int:
    plan = load_plan()
    applied, errors = [], []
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
            if entry_id not in plan:
                out.append(raw)
                continue
            spec = plan[entry_id]
            senses = entry.get("senses", [])
            if not senses:
                errors.append(f"{entry_id}: sem acepções")
                out.append(raw)
                continue
            updates = spec.get("sense1", {})
            if updates:
                for key in ("definition", "examples", "synonyms", "antonyms"):
                    if key in updates:
                        senses[0][key] = updates[key]
            for suffix in ("2", "3"):
                new = spec.get(f"sense{suffix}")
                if not new:
                    continue
                new_id = f"{entry_id}-{suffix}"
                if any(s.get("id") == new_id for s in senses):
                    continue
                senses.append({
                    "id": new_id,
                    "definition": new["definition"],
                    "examples": new["examples"],
                    "synonyms": new.get("synonyms", []),
                    "antonyms": new.get("antonyms", []),
                })
            entry["senses"] = senses
            if "part_of_speech" in spec:
                entry["part_of_speech"] = spec["part_of_speech"]
            out.append(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
            applied.append(entry_id)
            changed = True
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print(f"Divisões aplicadas: {len(applied)}")
    for e in applied:
        print(" +", e)
    missing = [e for e in plan if e not in applied]
    if missing:
        print("Não encontrados:", file=sys.stderr)
        for e in missing:
            print(" -", e, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
