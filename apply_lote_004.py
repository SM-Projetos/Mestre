#!/usr/bin/env python3
"""Lote 004 — metade 1: divide acepções escondidas em acepções numeradas.

Entrada: dois arquivos JSON com o plano por verbete:
  sense1  -> campos a substituir na acepção existente (id -1; campos ausentes preservados)
  sense2  -> acepção nova (id -2), criada se ainda não existir
  sense3  -> acepção nova (id -3), criada se ainda não existir

Preserva IDs, sílabas, notas, etimologia, tags, discovery e status.
Idempotente: se o id da acepção nova já existir, pula.
"""
import json
import glob
import sys

DATA_FILES = [
    "lote004_divisoes_A.json",
    "lote004_divisoes_B.json",
    "lote004_divisoes_C.json",
    "lote004_divisoes_D.json",
]


def load_plan():
    plan = {}
    for f in DATA_FILES:
        with open(f, encoding="utf-8") as fh:
            plan.update(json.load(fh))
    return plan


def main() -> int:
    plan = load_plan()
    applied, skipped, errors = [], [], []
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
            # 1) atualizações na acepção existente (id -1)
            updates = spec.get("sense1", {})
            if updates:
                for key in ("definition", "examples", "synonyms", "antonyms"):
                    if key in updates:
                        senses[0][key] = updates[key]
            # 2) acepções novas (-2, -3)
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