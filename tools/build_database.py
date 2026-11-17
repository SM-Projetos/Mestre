#!/usr/bin/env python3
"""Construção do banco SQLite de um idioma a partir dos dados editoriais.

Fluxo: JSONL (dictionaries/<id>/) → validação → SQLite (dictionaries/<id>/<id>.db)

Uso: build_database.py <idioma>   ex.: build_database.py pt-BR
"""

import json
import sqlite3
import sys
from pathlib import Path

from tools.lib import (
    ALLOWED_RELATION_TYPES,
    ALLOWED_STATUS,
    execute_schema,
    language_dir,
    normalize,
    read_entries,
    read_expressions,
    read_relations,
    utc_now_iso,
    validate_entry,
    validate_expression,
)


def json_dumps(value) -> str:
    return json.dumps(value, ensure_ascii=False)


def insert_entry(conn: sqlite3.Connection, entry: dict) -> None:
    syllables = entry.get("syllables") or []
    parts_of_speech = entry.get("part_of_speech") or []
    etymology = (entry.get("etymology") or {}).get("text")
    notes = entry.get("notes")
    tags = entry.get("tags") or []
    status = entry.get("editorial_status", "draft")

    conn.execute(
        """
        INSERT INTO entries (id, word, normalized, syllables, pronunciation,
                             parts_of_speech, etymology, notes, tags,
                             editorial_status, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        """,
        (
            entry["id"],
            entry["word"],
            normalize(entry["word"]),
            json_dumps(syllables),
            entry.get("pronunciation"),
            json_dumps(parts_of_speech),
            etymology,
            notes,
            json_dumps(tags),
            status,
            entry.get("updated_at") or utc_now_iso(),
        ),
    )

    for position, sense in enumerate(entry.get("senses", []), start=1):
        declared = sense.get("position")
        if declared is not None and declared != position:
            raise ValueError(
                f"posição inconsistente na acepção {sense['id']}: "
                f"declarada {declared}, esperada {position} (ordem no JSONL)"
            )
        conn.execute(
            """
            INSERT INTO senses (id, entry_id, position, definition, register, region)
            VALUES (?, ?, ?, ?, ?, ?)
            """,
            (
                sense["id"],
                entry["id"],
                position,
                sense["definition"],
                sense.get("register"),
                sense.get("region"),
            ),
        )

        for position, example in enumerate(sense.get("examples", [])):
            conn.execute(
                """
                INSERT INTO examples (sense_id, position, text)
                VALUES (?, ?, ?)
                """,
                (sense["id"], position, example),
            )

        for relation_type in ("synonym", "antonym", "related"):
            for word in sense.get(relation_type + "s", []):
                conn.execute(
                    """
                    INSERT INTO relations (entry_id, sense_id, type, word, target_id)
                    VALUES (?, ?, ?, ?, ?)
                    """,
                    (entry["id"], sense["id"], relation_type, word, None),
                )

    for tag in entry.get("discovery", []):
        conn.execute(
            "INSERT INTO discovery_tags (entry_id, tag) VALUES (?, ?)",
            (entry["id"], tag),
        )

    for source in entry.get("sources", []):
        conn.execute(
            """
            INSERT INTO sources (entry_id, expression_id, name, detail)
            VALUES (?, NULL, ?, ?)
            """,
            (entry["id"], source.get("name", ""), source.get("detail")),
        )


def insert_expression(conn: sqlite3.Connection, expr: dict) -> None:
    examples = expr.get("examples", [])
    tags = expr.get("tags", [])
    conn.execute(
        """
        INSERT INTO expressions (id, text, normalized, meaning, region, context,
                                 examples, tags, updated_at, editorial_status)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        """,
        (
            expr["id"],
            expr["expression"],
            normalize(expr["expression"]),
            expr["meaning"],
            expr.get("region"),
            expr.get("context"),
            json_dumps(examples),
            json_dumps(tags),
            utc_now_iso(),
            expr.get("editorial_status", "draft"),
        ),
    )


def insert_sense_links(
    conn: sqlite3.Connection,
    language_id: str,
    entries: list[dict],
    relations: list[dict],
) -> None:
    """Insere relações editoriais cruzadas de/para outros idiomas.

    Somente as relações que **partem** do idioma em construção são
    gravadas no seu banco. Cada relação é verificada contra o verbete
    de origem: se a acepção declarada existir, o link é registrado;
    caso contrário, é reportado como aviso e a relação é ignorada.
    """
    known_senses = {
        sense["id"]
        for entry in entries
        for sense in entry.get("senses", [])
        if isinstance(sense, dict)
    }
    for rel in relations:
        if rel.get("source_language") != language_id:
            continue
        source_sense = rel.get("source_sense_id")
        if not source_sense or source_sense not in known_senses:
            print(
                f"  aviso: relação ignorada — acepção de origem não "
                f"encontrada no acervo: {source_sense!r}",
                file=sys.stderr,
            )
            continue
        target_entry = rel.get("target_entry_id")
        target_sense = rel.get("target_sense_id")
        link_type = rel.get("link_type", "translation")
        if link_type not in ALLOWED_RELATION_TYPES:
            print(
                f"  aviso: relação ignorada — tipo desconhecido: {link_type!r}",
                file=sys.stderr,
            )
            continue
        conn.execute(
            """
            INSERT INTO sense_links (sense_id, target_language, target_entry_id,
                                     target_sense_id, link_type)
            VALUES (?, ?, ?, ?, ?)
            """,
            (
                source_sense,
                rel.get("target_language", ""),
                target_entry,
                target_sense,
                link_type,
            ),
        )


def build(language_id: str) -> int:
    lang_dir = language_dir(language_id)
    if not lang_dir.is_dir():
        print(f"Idioma não encontrado: {language_id} (esperado em {lang_dir})", file=sys.stderr)
        return 1

    entries, entry_errors = read_entries(language_id)
    expressions, expr_errors = read_expressions(language_id)

    # Validação — aborta se houver erros
    all_problems: list[str] = []
    for entry in entries:
        all_problems.extend(validate_entry(entry, language_id))
    for expr in expressions:
        all_problems.extend(validate_expression(expr, language_id))

    if entry_errors or expr_errors:
        print("Erros de leitura de JSONL:", file=sys.stderr)
        for err in entry_errors + expr_errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    if all_problems:
        print(f"Validação falhou com {len(all_problems)} problema(s):", file=sys.stderr)
        for p in all_problems:
            print(f"  - {p}", file=sys.stderr)
        return 1

    db_path = lang_dir / f"{language_id}.db"
    if db_path.exists():
        db_path.unlink()

    conn = sqlite3.connect(str(db_path))
    try:
        conn.execute("PRAGMA foreign_keys = ON")
        execute_schema(conn)

        for entry in entries:
            insert_entry(conn, entry)
        for expr in expressions:
            insert_expression(conn, expr)

        # Relações editoriais cruzadas (metadata/relations.json) — somente
        # as que partem deste idioma são gravadas no seu banco.
        relations, rel_errors = read_relations()
        if rel_errors:
            print("Problemas no arquivo de relações:", file=sys.stderr)
            for err in rel_errors:
                print(f"  - {err}", file=sys.stderr)
            return 1
        insert_sense_links(conn, language_id, entries, relations)

        conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)",
            ("language_id", language_id),
        )
        conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)",
            ("name", _meta_value(language_id, "name")),
        )
        conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)",
            ("variant", _meta_value(language_id, "variant")),
        )
        conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)",
            ("version", _meta_value(language_id, "package_version")),
        )
        conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)",
            ("entry_count", str(len(entries))),
        )
        conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)",
            ("expression_count", str(len(expressions))),
        )
        conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?, ?)",
            ("updated_at", utc_now_iso()),
        )

        conn.commit()

        # Verificação de integridade
        integrity = conn.execute("PRAGMA integrity_check").fetchone()[0]
        if integrity != "ok":
            print(f"Falha de integridade: {integrity}", file=sys.stderr)
            return 1

    finally:
        conn.close()

    print(f"Banco construído: {db_path}")
    print(f"  Verbetes:    {len(entries)}")
    print(f"  Expressões:  {len(expressions)}")
    write_manifest(db_path=db_path, language_id=language_id,
                   entry_count=len(entries), expression_count=len(expressions))
    return 0


def write_manifest(db_path, language_id: str,
                   entry_count: int, expression_count: int) -> None:
    """Gera o manifesto do pacote (AGENTS.md, seção 9)."""
    import hashlib

    schema_version = None
    conn = sqlite3.connect(str(db_path))
    try:
        schema_version = conn.execute("PRAGMA user_version").fetchone()[0]
    finally:
        conn.close()

    digest = hashlib.sha256(db_path.read_bytes()).hexdigest()
    manifest = {
        "language_id": language_id,
        "name": _meta_value(language_id, "name"),
        "variant": _meta_value(language_id, "variant"),
        "package_version": _meta_value(language_id, "package_version"),
        "entry_count": entry_count,
        "expression_count": expression_count,
        "schema_version": schema_version,
        "updated_at": utc_now_iso(),
        "integrity": {"algorithm": "sha256", "database": digest},
    }
    manifest_path = db_path.parent / "manifest.json"
    manifest_path.write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    print(f"  Manifesto:   {manifest_path}")


def _meta_value(language_id: str, key: str) -> str:
    """Lê metadata/languages.json para obter um valor do idioma."""
    metadata_path = Path(__file__).resolve().parent.parent / "metadata" / "languages.json"
    if not metadata_path.exists():
        return ""
    data = json.loads(metadata_path.read_text(encoding="utf-8"))
    for lang in data.get("languages", []):
        if lang.get("id") == language_id:
            return lang.get(key, "")
    return ""


def main() -> None:
    if len(sys.argv) != 2:
        print("Uso: build_database.py <idioma>   ex.: build_database.py pt-BR", file=sys.stderr)
        sys.exit(1)

    language_id = sys.argv[1]
    sys.exit(build(language_id))


if __name__ == "__main__":
    main()