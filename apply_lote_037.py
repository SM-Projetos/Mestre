#!/usr/bin/env python3
"""Lote 037 — correções mecânicas do Portão A.

1. Remove a chave etymology de verbetes cujo texto era marcador de ausência
   (regra §2.1: omissão, nunca marcador como valor).
2. Corrige divisões silábicas incorretas.
"""
import json
import glob
import sys

REMOVE_ETYM = {"pt-BR-acicate", "pt-BR-bitola", "pt-BR-cabal"}
FIX_SYLLABLES = {
    "pt-BR-estigma": ["es", "tig", "ma"],
    "pt-BR-factual": ["fac", "tu", "al"],
    "pt-BR-generico": ["ge", "né", "ri", "co"],
    "pt-BR-homizio": ["ho", "mi", "zio"],
    "pt-BR-limitrofe": ["li", "mí", "tro", "fe"],
    "pt-BR-paralisante": ["pa", "ra", "li", "san", "te"],
}


def main():
    applied = []
    for path in sorted(glob.glob("dictionaries/pt-BR/entries/*.jsonl")):
        with open(path, encoding="utf-8") as fh:
            lines = fh.readlines()
        changed = False
        out = []
        for raw in lines:
            s = raw.strip()
            if not s:
                out.append(raw)
                continue
            o = json.loads(s)
            eid = o.get("id", "")
            if eid in REMOVE_ETYM and o.get("etymology") is not None:
                o.pop("etymology", None)
                out.append(json.dumps(o, ensure_ascii=False, separators=(",", ":")) + "\n")
                applied.append(eid + ": etymology removida")
                changed = True
                continue
            if eid in FIX_SYLLABLES:
                o["syllables"] = FIX_SYLLABLES[eid]
                out.append(json.dumps(o, ensure_ascii=False, separators=(",", ":")) + "\n")
                applied.append(eid + ": sílabas corrigidas")
                changed = True
                continue
            out.append(raw)
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print("\n".join(" + " + a for a in applied))
    print(f"correções aplicadas: {len(applied)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
