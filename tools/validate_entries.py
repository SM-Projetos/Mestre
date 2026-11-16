#!/usr/bin/env python3
"""Validação estrutural dos arquivos editoriais (JSON/JSONL).

Verifica, sem alterar os dados originais:
- Sintaxe JSON válida em cada linha dos arquivos JSONL.
- Campos obrigatórios e tipos esperados por verbete/expressão.
- Identificadores no padrão estável do projeto.
- Valores permitidos para editorial_status e tags de descoberta.

Uso: validate_entries.py <idioma>   ex.: validate_entries.py pt-BR
"""

import sys
from pathlib import Path

from tools.lib import (
    language_dir,
    read_entries,
    read_expressions,
    validate_entry,
    validate_expression,
)


def main() -> int:
    if len(sys.argv) != 2:
        print("Uso: validate_entries.py <idioma>   ex.: validate_entries.py pt-BR", file=sys.stderr)
        return 2

    language_id = sys.argv[1]
    lang_dir = language_dir(language_id)
    if not lang_dir.is_dir():
        print(f"Idioma não encontrado: {language_id} (esperado em {lang_dir})", file=sys.stderr)
        return 1

    entries, entry_errors = read_entries(language_id)
    expressions, expr_errors = read_expressions(language_id)

    problems: list[str] = []
    problems.extend(entry_errors)
    problems.extend(expr_errors)

    for entry in entries:
        problems.extend(validate_entry(entry, language_id))
    for expr in expressions:
        problems.extend(validate_expression(expr, language_id))

    print(f"Idioma: {language_id}")
    print(f"  Verbetes lidos:   {len(entries)}")
    print(f"  Expressões lidas: {len(expressions)}")

    if problems:
        print(f"\nValidação falhou com {len(problems)} problema(s):", file=sys.stderr)
        for p in problems:
            print(f"  - {p}", file=sys.stderr)
        return 1

    print("\nValidação concluída sem problemas.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
