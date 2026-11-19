#!/usr/bin/env python3
"""Lote 028 — tag estrutural palavra_do_dia_elegivel em todos os verbetes com 2+ acepções.

Critério (o mesmo dos lotes 008/010): verbete com duas ou mais acepções revisadas
está elegível à Palavra do Dia. Preserva tags existentes e adiciona a
classificação se ausente. Idempotente.
"""
import json
import glob


def main() -> int:
    applied, already, no_change = [], [], 0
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
            senses = entry.get("senses", [])
            disco = entry.get("discovery", [])
            if len(senses) < 2:
                out.append(raw)
                continue
            if "palavra_do_dia_elegivel" in disco:
                already.append(entry["id"])
                out.append(raw)
                continue
            disco = disco + ["palavra_do_dia_elegivel"]
            entry["discovery"] = disco
            out.append(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
            applied.append(entry["id"])
            changed = True
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print(f"Verbetes marcados com palavra_do_dia_elegivel: {len(applied)}")
    print(f"Já possuíam a tag: {len(already)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
