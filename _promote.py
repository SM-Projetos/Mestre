import json
import sys

total = 0
for letter in sys.argv[1:]:
    path = f"dictionaries/pt-BR/entries/{letter}.jsonl"
    with open(path, encoding="utf-8") as fh:
        lines = fh.readlines()
    out = []
    count = 0
    for raw in lines:
        s = raw.strip()
        if not s:
            out.append(raw)
            continue
        o = json.loads(s)
        if o.get("editorial_status") == "draft":
            o["editorial_status"] = "reviewed"
            count += 1
        out.append(json.dumps(o, ensure_ascii=False, separators=(",", ":")) + "\n")
    with open(path, "w", encoding="utf-8") as fh:
        fh.writelines(out)
    print(f"{letter}: {count} verbetes promovidos")
    total += count
print("total:", total)
