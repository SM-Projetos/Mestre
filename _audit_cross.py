import json
import glob

# Auditoria: exemplos repetidos entre acepções diferentes do mesmo verbete
total = 0
for path in sorted(glob.glob("dictionaries/pt-BR/entries/*.jsonl")):
    for line in open(path, encoding="utf-8"):
        s = line.strip()
        if not s:
            continue
        o = json.loads(s)
        seen = {}
        for sense in o["senses"]:
            for ex in sense["examples"]:
                key = ex.strip().lower()
                if key in seen and seen[key] != sense["id"]:
                    print(f"{o['id']}: '{ex[:60]}' em {seen[key]} e {sense['id']}")
                    total += 1
                seen[key] = sense["id"]
print("repetições entre acepções:", total)
