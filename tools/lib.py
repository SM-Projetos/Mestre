#!/usr/bin/env python3
"""Utilidades compartilhadas das ferramentas de manutenção dos dicionários.

As funções de normalização devem permanecer compatíveis com
``app/src/core/mod.rs::normalize`` (Rust), usada nas consultas do aplicativo.
"""

from __future__ import annotations

import json
import sqlite3
import unicodedata
from datetime import datetime, timezone
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
SCHEMA_PATH = REPO_ROOT / "database" / "schema.sql"

# Classificações editoriais de descoberta (AGENTS.md, seção 10.1)
ALLOWED_DISCOVERY_TAGS = {
    "pouco_conhecida",
    "curiosa",
    "etimologia_interessante",
    "regionalismo",
    "arcaísmo",
    "vocabulário_especializado",
    "palavra_do_dia_elegivel",
}

# Estados editoriais aceitos
ALLOWED_STATUS = {"draft", "review", "reviewed"}

# Tipos de relação semântica aceitos
ALLOWED_RELATION_TYPES = {"synonym", "antonym", "related", "expression", "translation"}


def normalize(text: str) -> str:
    """Minúsculas sem acentos (compatível com o normalizador em Rust)."""
    text = text.replace("ß", "ss")
    decomposed = unicodedata.normalize("NFKD", text.casefold())
    return "".join(ch for ch in decomposed if not unicodedata.combining(ch))


def entry_id(language: str, word: str) -> str:
    """Identificador estável de verbete: <idioma>-<palavra normalizada>.

    Espaços de locuções são convertidos em hífens, no mesmo padrão
    usado pelas expressões, para manter os identificadores compactos
    e consistentes.
    """
    return f"{language}-{normalize(word).replace(' ', '-')}"


def sense_id(entry_identifier: str, position: int) -> str:
    """Identificador de acepção: <id do verbete>-<posição>."""
    return f"{entry_identifier}-{position}"


def read_jsonl(path: Path) -> tuple[list[dict], list[str]]:
    """Lê um arquivo JSONL retornando (objetos, erros com referência de linha)."""
    objects: list[dict] = []
    errors: list[str] = []
    with path.open(encoding="utf-8") as file:
        for line_number, line in enumerate(file, start=1):
            stripped = line.strip()
            if not stripped:
                continue
            try:
                obj = json.loads(stripped)
            except json.JSONDecodeError as exc:
                errors.append(f"{path.name}:{line_number}: JSON inválido — {exc}")
                continue
            if not isinstance(obj, dict):
                errors.append(f"{path.name}:{line_number}: registro não é um objeto")
                continue
            obj["_file"] = path.name
            obj["_line"] = line_number
            objects.append(obj)
    return objects, errors


def language_dir(language_id: str) -> Path:
    return REPO_ROOT / "dictionaries" / language_id


def read_entries(language_id: str) -> tuple[list[dict], list[str]]:
    """Lê todos os arquivos entries/*.jsonl do idioma."""
    entries_dir = language_dir(language_id) / "entries"
    if not entries_dir.is_dir():
        return [], [f"Diretório não encontrado: {entries_dir}"]
    entries: list[dict] = []
    errors: list[str] = []
    for path in sorted(entries_dir.glob("*.jsonl")):
        objects, file_errors = read_jsonl(path)
        entries.extend(objects)
        errors.extend(file_errors)
    return entries, errors


def read_relations() -> tuple[list[dict], list[str]]:
    """Lê as relações semânticas editoriais de `metadata/relations.json`."""
    path = REPO_ROOT / "metadata" / "relations.json"
    if not path.exists():
        return [], [f"Arquivo de relações não encontrado: {path}"]
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return [], [f"JSON inválido em relations.json: {exc}"]
    if not isinstance(data, list):
        return [], ["relations.json deveria conter uma lista de relações"]
    errors: list[str] = []
    for idx, item in enumerate(data, start=1):
        for field in ["source_language", "source_entry_id", "source_sense_id",
                      "target_language", "target_entry_id", "link_type"]:
            if field not in item:
                errors.append(f"relação {idx}: campo '{field}' ausente")
    return list(data), errors


def read_expressions(language_id: str) -> tuple[list[dict], list[str]]:
    """Lê expressions.jsonl do idioma, se existir."""
    path = language_dir(language_id) / "expressions.jsonl"
    if not path.exists():
        return [], []
    return read_jsonl(path)


def validate_entry(entry: dict, language_id: str) -> list[str]:
    """Valida um verbete; retorna uma lista de problemas (vazia se válido)."""
    problems: list[str] = []
    where = f"{entry.get('_file', '?')}:{entry.get('_line', '?')}"

    word = entry.get("word")
    if not isinstance(word, str) or not word.strip():
        problems.append(f"{where}: campo 'word' ausente ou vazio")
    if entry.get("language") != language_id:
        problems.append(
            f"{where}: campo 'language' deveria ser '{language_id}' "
            f"(encontrado: {entry.get('language')!r})"
        )
    if "id" not in entry:
        problems.append(f"{where}: campo 'id' ausente")
    elif word and entry["id"] != entry_id(language_id, word):
        problems.append(
            f"{where}: id '{entry['id']}' não segue o padrão "
            f"'{entry_id(language_id, word)}'"
        )

    status = entry.get("editorial_status")
    if status not in ALLOWED_STATUS:
        problems.append(
            f"{where}: editorial_status '{status}' fora dos valores aceitos "
            f"{sorted(ALLOWED_STATUS)}"
        )

    senses = entry.get("senses")
    if not isinstance(senses, list) or not senses:
        problems.append(f"{where}: campo 'senses' ausente ou vazio")
        senses = []

    for position, sense in enumerate(senses, start=1):
        if not isinstance(sense, dict):
            problems.append(f"{where}: acepção {position} não é um objeto")
            continue
        expected_sid = sense_id(entry["id"] if "id" in entry else "?", position)
        if sense.get("id") != expected_sid:
            problems.append(
                f"{where}: id de acepção '{sense.get('id')}' deveria ser '{expected_sid}'"
            )
        if not isinstance(sense.get("definition"), str) or not sense["definition"].strip():
            problems.append(f"{where}: acepção {position} sem 'definition'")
        for field in ("examples", "synonyms", "antonyms"):
            value = sense.get(field, [])
            if not isinstance(value, list) or not all(isinstance(x, str) for x in value):
                problems.append(f"{where}: acepção {position} — '{field}' deve ser lista de strings")

    etymology = entry.get("etymology")
    if etymology is not None:
        if not isinstance(etymology, dict) or not isinstance(etymology.get("text"), str):
            problems.append(f"{where}: 'etymology' deve ser objeto com campo 'text'")

    for field in ("syllables", "part_of_speech", "tags"):
        value = entry.get(field)
        if value is not None and (
            not isinstance(value, list) or not all(isinstance(x, str) for x in value)
        ):
            problems.append(f"{where}: campo '{field}' deve ser lista de strings")

    pronunciation = entry.get("pronunciation")
    if pronunciation is not None and not (
        isinstance(pronunciation, str)
        and pronunciation.startswith("/")
        and pronunciation.endswith("/")
    ):
        problems.append(f"{where}: 'pronunciation' deve estar entre barras (/…/), se presente")

    for tag in entry.get("discovery", []):
        if tag not in ALLOWED_DISCOVERY_TAGS:
            problems.append(f"{where}: tag de descoberta '{tag}' não reconhecida")

    return problems


def validate_expression(expression: dict, language_id: str) -> list[str]:
    """Valida uma expressão; retorna uma lista de problemas (vazia se válida)."""
    problems: list[str] = []
    where = f"{expression.get('_file', '?')}:{expression.get('_line', '?')}"

    if expression.get("language") != language_id:
        problems.append(
            f"{where}: campo 'language' deveria ser '{language_id}' "
            f"(encontrado: {expression.get('language')!r})"
        )
    text = expression.get("expression")
    if not isinstance(text, str) or not text.strip():
        problems.append(f"{where}: campo 'expression' ausente ou vazio")
    expected_id = f"{language_id}-{normalize(text).replace(' ', '-')}" if text else "?"
    if expression.get("id") != expected_id:
        problems.append(
            f"{where}: id '{expression.get('id')}' não segue o padrão '{expected_id}'"
        )
    if not isinstance(expression.get("meaning"), str) or not expression["meaning"].strip():
        problems.append(f"{where}: campo 'meaning' ausente ou vazio")
    examples = expression.get("examples", [])
    if not isinstance(examples, list) or not all(isinstance(x, str) for x in examples):
        problems.append(f"{where}: campo 'examples' deve ser lista de strings")
    if examples and not all(x.strip() for x in examples):
        problems.append(f"{where}: 'examples' contém string vazia")
    return problems


def utc_now_iso() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def execute_schema(conn: sqlite3.Connection) -> None:
    """Aplica o esquema SQL compartilhado (database/schema.sql)."""
    conn.executescript(SCHEMA_PATH.read_text(encoding="utf-8"))
