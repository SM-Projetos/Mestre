-- ============================================================
-- Mestre — esquema do banco de idiomas (SQLite)
-- ============================================================
-- Cada idioma é distribuído em um banco independente
-- (pt-BR.db, en.db, …). Este arquivo é a fonte única do
-- esquema: é aplicado pelo construtor de bancos (tools/) e
-- lido pelo aplicativo (app/src/database).
--
-- A versão do esquema é controlada por PRAGMA user_version;
-- migrações futuras devem ser adicionadas em database/migrations/.

PRAGMA foreign_keys = ON;
PRAGMA user_version = 2;

-- ------------------------------------------------------------
-- Metadados do pacote (espelha o manifesto do idioma)
-- ------------------------------------------------------------
CREATE TABLE meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- ------------------------------------------------------------
-- Verbetes
-- ------------------------------------------------------------
CREATE TABLE entries (
    id               TEXT PRIMARY KEY,
    word             TEXT NOT NULL,
    normalized       TEXT NOT NULL,               -- minúsculas, sem acentos (pesquisa)
    syllables        TEXT,                        -- JSON: ["co","nhe","ci","men","to"]
    pronunciation    TEXT,                        -- transcrição fonética, quando disponível
    parts_of_speech  TEXT,                        -- JSON: ["substantivo", ...]
    etymology        TEXT,
    notes            TEXT,                        -- observações de uso e gramaticais
    tags             TEXT,                        -- JSON: etiquetas gerais
    editorial_status TEXT NOT NULL DEFAULT 'draft', -- draft | review | reviewed
    updated_at       TEXT
);

CREATE INDEX idx_entries_normalized ON entries(normalized);
CREATE INDEX idx_entries_sort ON entries(normalized, word);

-- ------------------------------------------------------------
-- Acepções (definições numeradas)
-- ------------------------------------------------------------
CREATE TABLE senses (
    id         TEXT PRIMARY KEY,
    entry_id   TEXT NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
    position   INTEGER NOT NULL,
    definition TEXT NOT NULL,
    register   TEXT,                               -- registro de uso (coloquial, formal…)
    region     TEXT                                -- variante regional
);

CREATE INDEX idx_senses_entry ON senses(entry_id, position);

-- ------------------------------------------------------------
-- Exemplos por acepção
-- ------------------------------------------------------------
CREATE TABLE examples (
    id       INTEGER PRIMARY KEY AUTOINCREMENT,
    sense_id TEXT NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    position INTEGER NOT NULL DEFAULT 0,
    text     TEXT NOT NULL
);

CREATE INDEX idx_examples_sense ON examples(sense_id, position);

-- ------------------------------------------------------------
-- Relações semânticas (por acepção ou por verbete)
-- type: synonym | antonym | related | expression
-- ------------------------------------------------------------
CREATE TABLE relations (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    entry_id  TEXT REFERENCES entries(id) ON DELETE CASCADE,
    sense_id  TEXT REFERENCES senses(id) ON DELETE CASCADE,
    type      TEXT NOT NULL,
    word      TEXT NOT NULL,                       -- palavra relacionada, conforme o texto editorial
    target_id TEXT                                 -- id de verbete/acepção relacionado, quando resolvido
);

CREATE INDEX idx_relations_sense ON relations(sense_id, type);
CREATE INDEX idx_relations_entry ON relations(entry_id, type);

-- ------------------------------------------------------------
-- Classificações editoriais de descoberta
-- ------------------------------------------------------------
CREATE TABLE discovery_tags (
    entry_id TEXT NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
    tag      TEXT NOT NULL,
    PRIMARY KEY (entry_id, tag)
);

CREATE INDEX idx_discovery_tag ON discovery_tags(tag);

-- ------------------------------------------------------------
-- Expressões idiomáticas, populares e coloquiais
-- ------------------------------------------------------------
CREATE TABLE expressions (
    id         TEXT PRIMARY KEY,
    text       TEXT NOT NULL,
    normalized TEXT NOT NULL,
    meaning    TEXT NOT NULL,
    region     TEXT,
    context    TEXT,
    examples   TEXT,                               -- JSON: ["…", …]
    tags       TEXT,                               -- JSON
    updated_at TEXT,
    editorial_status TEXT DEFAULT 'draft'           -- draft | review | reviewed
);

CREATE INDEX idx_expressions_normalized ON expressions(normalized);

-- ------------------------------------------------------------
-- Fontes e referências
-- ------------------------------------------------------------
CREATE TABLE sources (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    entry_id      TEXT REFERENCES entries(id) ON DELETE CASCADE,
    expression_id TEXT REFERENCES expressions(id) ON DELETE CASCADE,
    name          TEXT NOT NULL,
    detail        TEXT
);

-- ------------------------------------------------------------
-- Relações semânticas entre acepções de idiomas diferentes
-- (Fase 6) — link_type: translation | partial | false_friend | …
-- ------------------------------------------------------------
CREATE TABLE sense_links (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    sense_id        TEXT NOT NULL REFERENCES senses(id) ON DELETE CASCADE,
    target_language TEXT NOT NULL,
    target_entry_id TEXT,
    target_sense_id TEXT,
    link_type       TEXT NOT NULL
);

CREATE INDEX idx_sense_links_sense ON sense_links(sense_id);
CREATE INDEX idx_sense_links_target ON sense_links(target_language, target_entry_id);
