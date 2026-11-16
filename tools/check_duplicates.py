#!/usr/bin/env python3
"""Detecção de duplicatas e registros problemáticos em um idioma.

Identifica, sem destruir dados:
- IDs de verbete duplicados.
- Mesma palavra normalizada repetida (possível duplicata editorial;
  homônimos legítimos com acepções distintas são esperados e válidos).
- Acepções com ID fora do padrão.

Uso: check_duplicates.py <idioma>   ex.: check_duplicates.py pt-BR
"""

import sys
from collections import Counter
from pathlib import Path

from tools.lib import language_dir, normalize, read_entries


def main() -> int:
    if len(sys.argv) != 2:
        print("Uso: check_duplicates.py <idioma>   ex.: check_duplicates.py pt-BR", file=sys.stderr)
        return 2

    language_id = sys.argv[1]
    lang_dir = language_dir(language_id)
    if not lang_dir.is_dir():
        print(f"Idioma não encontrado: {language_id} (esperado em {lang_dir})", file=sys.stderr)
        return 1

    entries, errors = read_entries(language_id)
    if errors:
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    problems = 0

    # 1. IDs duplicados
    id_counts = Counter(e["id"] for e in entries if "id" in e)
    dup_ids = {eid: count for eid, count in id_counts.items() if count > 1}
    if dup_ids:
        problems += len(dup_ids)
        print("IDs de verbete duplicados:")
        for eid, count in sorted(dup_ids.items()):
            print(f"  - {eid} ({count}x)")
    else:
        print("IDs de verbete: todos únicos.")

    # 2. Palavras normalizadas repetidas
    word_counts = Counter(
        normalize(e["word"]) for e in entries if "word" in e
    )
    dup_words = {word: count for word, count in word_counts.items() if count > 1}
    if dup_words:
        print("\nPalavras normalizadas repetidas (revisar — podem ser homônimos válidos):")
        for word, count in sorted(dup_words.items()):
            print(f"  - {word} ({count}x)")
            for e in entries:
                if (e.get("normalized") or e["word"].lower()) == word:
                    print(f"      · {e['id']} — status: {e.get('editorial_status', '?')}")
    else:
        print("Palavras normalizadas: sem repetições.")

    # 3. IDs de acepção fora do padrão
    for e in entries:
        entry_id = e.get("id", "?")
        for position, sense in enumerate(e.get("senses", []), start=1):
            expected = f"{entry_id}-{position}"
            if sense.get("id") != expected:
                problems += 1
                print(f"  - Acepção fora do padrão: {sense.get('id')} (esperado: {expected})")

    print(f"\nProblemas estruturais encontrados: {problems}")
    return 0 if problems == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
