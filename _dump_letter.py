import json
import sys

letter = sys.argv[1]
for line in open(f"dictionaries/pt-BR/entries/{letter}.jsonl", encoding="utf-8"):
    s = line.strip()
    if not s:
        continue
    o = json.loads(s)
    for sense in o["senses"]:
        print(f"== {o['id']} | {o['word']} | {o['part_of_speech']} | {o.get('editorial_status')}")
        print(f"   d{sense['id'].split('-')[-1]}: {sense['definition']}")
        print(f"   ex: {sense['examples']}")
