-- Esquema do banco pessoal do usuário (user.db).
--
-- Separado dos bancos de idiomas distribuídos: atualizações do
-- acervo nunca afetam favoritos, histórico ou preferências.
-- A versão do esquema é controlada por PRAGMA user_version.

PRAGMA foreign_keys = ON;
PRAGMA user_version = 1;

-- ------------------------------------------------------------
-- Favoritos: verbetes e expressões salvos pelo usuário.
-- `word` é guardado para exibição direta, sem consultar o acervo.
-- ------------------------------------------------------------
-- As tabelas usam IF NOT EXISTS: reabrir um banco já criado não
-- reproduz o esquema nem apaga dados do usuário.
CREATE TABLE IF NOT EXISTS favorites (
    entry_id        TEXT NOT NULL,
    language        TEXT NOT NULL,
    word            TEXT NOT NULL,
    part_of_speech  TEXT,
    created_at      TEXT NOT NULL,          -- ISO 8601 UTC
    PRIMARY KEY (entry_id, language)
);

CREATE INDEX IF NOT EXISTS idx_favorites_created ON favorites(created_at DESC);

-- ------------------------------------------------------------
-- Histórico: pesquisas realizadas e verbetes abertos.
-- Consultas repetidas do mesmo termo no mesmo idioma atualizam
-- o registro existente (deduplicação), movendo-o para o topo.
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS history (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    word        TEXT NOT NULL,
    language    TEXT NOT NULL,
    entry_id    TEXT,                       -- verbete aberto, quando houver
    occurred_at TEXT NOT NULL               -- ISO 8601 UTC
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_history_word ON history(word, language);
CREATE INDEX IF NOT EXISTS idx_history_occurred ON history(occurred_at DESC);

-- ------------------------------------------------------------
-- Preferências: chave-valor simples (tema, idioma principal etc.).
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS preferences (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
