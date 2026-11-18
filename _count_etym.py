import json
import glob

n = 0
for f in glob.glob("dictionaries/pt-BR/entries/*.jsonl"):
    for line in open(f, encoding="utf-8"):
        s = line.strip()
        if not s:
            continue
        o = json.loads(s)
        if o.get("etymology", {}).get("text"):
            n += 1
print("verbetes com etimologia:", n)
