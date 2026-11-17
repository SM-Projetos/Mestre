//! Acesso aos bancos de idiomas (SQLite, via rusqlite).
//!
//! Cada idioma é distribuído em um banco independente, construído
//! a partir dos dados editoriais (JSONL) pelas ferramentas em
//! `tools/`. Este módulo é somente leitura: abertura, verificação
//! de versão de esquema e consultas básicas.

use crate::core::normalize;
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;

/// Esquema SQL compartilhado com as ferramentas de construção.
pub const SCHEMA_SQL: &str = include_str!("../../../database/schema.sql");

/// Versão do esquema suportada por este código.
pub const SCHEMA_VERSION: i64 = 2;

/// Banco de dados de um idioma.
pub struct LanguageDb {
    conn: Connection,
}

/// Relação semântica entre uma acepção do idioma do banco e uma acepção
/// de outro idioma (ex.: português → inglês).
#[derive(Debug, Clone, PartialEq)]
pub struct SenseLink {
    pub sense_id: String,
    pub target_language: String,
    pub target_entry_id: Option<String>,
    pub target_sense_id: Option<String>,
    pub link_type: String,
}

/// Verbete completo, com acepções e relações semânticas.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub id: String,
    pub word: String,
    pub syllables: Vec<String>,
    pub pronunciation: Option<String>,
    pub parts_of_speech: Vec<String>,
    pub etymology: Option<String>,
    pub notes: Option<String>,
    pub tags: Vec<String>,
    pub editorial_status: String,
    pub senses: Vec<Sense>,
}

/// Acepção (definição numerada) de um verbete.
#[derive(Debug, Clone, PartialEq)]
pub struct Sense {
    pub id: String,
    pub position: i64,
    pub definition: String,
    pub register: Option<String>,
    pub region: Option<String>,
    pub examples: Vec<String>,
    pub synonyms: Vec<String>,
    pub antonyms: Vec<String>,
}

/// Metadados do pacote de idioma (tabela `meta`).
#[derive(Debug, Clone, PartialEq)]
pub struct PackageMeta {
    pub language_id: String,
    pub name: String,
    pub variant: String,
    pub version: String,
    pub entry_count: i64,
    pub updated_at: String,
}

/// Expressão idiomática, popular ou coloquial (tabela `expressions`).
#[derive(Debug, Clone, PartialEq)]
pub struct Expression {
    pub id: String,
    pub expression: String,
    pub meaning: String,
    pub region: Option<String>,
    pub context: Option<String>,
    pub examples: Vec<String>,
    pub editorial_status: String,
}

impl LanguageDb {
    /// Abre um banco de idioma em arquivo.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Self::configure(Connection::open(path)?)
    }

    /// Abre um banco em memória (usado em testes).
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        Self::configure(Connection::open_in_memory()?)
    }

    fn configure(conn: Connection) -> rusqlite::Result<Self> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(Self { conn })
    }

    /// Acesso direto à conexão (consultas personalizadas e testes).
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// Aplica o esquema SQL compartilhado (construção e testes).
    pub fn apply_schema(&self) -> rusqlite::Result<()> {
        self.conn.execute_batch(SCHEMA_SQL)
    }

    /// Versão do esquema gravada no banco (PRAGMA user_version).
    pub fn schema_version(&self) -> rusqlite::Result<i64> {
        self.conn.query_row("PRAGMA user_version", [], |row| row.get(0))
    }

    /// Verifica que o esquema do banco é suportado.
    pub fn check_schema(&self) -> Result<(), DatabaseError> {
        let version = self.schema_version()?;
        if version != SCHEMA_VERSION {
            return Err(DatabaseError::IncompatibleSchema {
                found: version,
                expected: SCHEMA_VERSION,
            });
        }
        Ok(())
    }

    /// Lê um valor da tabela `meta`.
    pub fn meta_value(&self, key: &str) -> rusqlite::Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT value FROM meta WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
    }

    /// Metadados do pacote de idioma.
    pub fn package_meta(&self) -> rusqlite::Result<PackageMeta> {
        let language_id = self.meta_value("language_id")?.unwrap_or_default();
        let name = self.meta_value("name")?.unwrap_or_default();
        let variant = self.meta_value("variant")?.unwrap_or_default();
        let version = self.meta_value("version")?.unwrap_or_default();
        let updated_at = self.meta_value("updated_at")?.unwrap_or_default();
        let entry_count = self.meta_value("entry_count")?
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        Ok(PackageMeta {
            language_id,
            name,
            variant,
            version,
            entry_count,
            updated_at,
        })
    }

    /// Quantidade de verbetes no banco.
    pub fn count_entries(&self) -> rusqlite::Result<i64> {
        self.conn.query_row("SELECT COUNT(*) FROM entries", [], |row| row.get(0))
    }

    /// Quantidade de expressões no banco.
    pub fn count_expressions(&self) -> rusqlite::Result<i64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM expressions", [], |row| row.get(0))
    }

    /// Relações semânticas entre acepções de idiomas diferentes,
    /// para um verbo do idioma do banco: devolve os links com o
    /// verbo-alvo correspondente (quando registrado).
    pub fn sense_links_for_entry(&self, entry_id: &str) -> rusqlite::Result<Vec<SenseLink>> {
        let mut stmt = self.conn.prepare(
            "SELECT l.sense_id, l.target_language, l.target_entry_id, l.target_sense_id, l.link_type
             FROM sense_links l
             JOIN senses s ON s.id = l.sense_id
             WHERE s.entry_id = ?1
             ORDER BY l.target_language, l.target_entry_id",
        )?;
        let rows = stmt.query_map(
            params![entry_id],
            |row| {
                Ok(SenseLink {
                    sense_id: row.get(0)?,
                    target_language: row.get(1)?,
                    target_entry_id: row.get(2)?,
                    target_sense_id: row.get(3)?,
                    link_type: row.get(4)?,
                })
            },
        )?;
        rows.collect()
    }

    /// Verbetes cuja forma normalizada é exatamente a da consulta
    /// (sem acentos e sem distinção entre maiúsculas e minúsculas).
    /// Homônimos podem gerar mais de um verbete.
    pub fn entries_by_word(&self, word: &str) -> rusqlite::Result<Vec<Entry>> {
        let norm = normalize(word);
        let mut stmt = self.conn.prepare(
            "SELECT id, word, syllables, pronunciation, parts_of_speech,
                    etymology, notes, tags, editorial_status
             FROM entries
             WHERE normalized = ?1
             ORDER BY word",
        )?;
        let rows = stmt.query_map(params![norm], |row| self.row_to_entry(row))?;
        let mut result = Vec::new();
        for entry in rows {
            let mut entry = entry?;
            self.load_senses(&mut entry)?;
            result.push(entry);
        }
        Ok(result)
    }

    /// Primeiro verbete exato para a palavra consultada.
    pub fn first_by_word(&self, word: &str) -> rusqlite::Result<Option<Entry>> {
        Ok(self.entries_by_word(word)?.into_iter().next())
    }

    /// Verbete pelo identificador estável, com acepções carregadas.
    pub fn entry_by_id(&self, id: &str) -> rusqlite::Result<Option<Entry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, word, syllables, pronunciation, parts_of_speech,
                    etymology, notes, tags, editorial_status
             FROM entries
             WHERE id = ?1",
        )?;
        let mut rows = stmt.query_map(params![id], |row| self.row_to_entry(row))?;
        match rows.next() {
            Some(row) => {
                let mut entry = row?;
                self.load_senses(&mut entry)?;
                Ok(Some(entry))
            }
            None => Ok(None),
        }
    }

    /// Primeira definição de um verbete (prévia para resultados de pesquisa).
    pub fn first_definition(&self, entry_id: &str) -> rusqlite::Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT definition FROM senses
                 WHERE entry_id = ?1
                 ORDER BY position
                 LIMIT 1",
                params![entry_id],
                |row| row.get(0),
            )
            .optional()
    }

    /// Verbetes marcados com uma tag de descoberta (tabela `discovery_tags`).
    ///
    /// As acepções não são carregadas — a consulta é leve, para listagens;
    /// use [`entry_by_id`] quando o verbete for exibido por completo.
    pub fn entries_by_tag(&self, tag: &str, limit: usize) -> rusqlite::Result<Vec<Entry>> {
        let mut stmt = self.conn.prepare(
            "SELECT e.id, e.word, e.syllables, e.pronunciation, e.parts_of_speech,
                    e.etymology, e.notes, e.tags, e.editorial_status
             FROM entries e
             JOIN discovery_tags d ON d.entry_id = e.id
             WHERE d.tag = ?1
             ORDER BY e.word
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![tag, limit as i64], |row| {
            self.row_to_entry(row)
        })?;
        rows.collect()
    }

    /// Todas as expressões do banco, em ordem alfabética.
    pub fn expressions(&self) -> rusqlite::Result<Vec<Expression>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, text, meaning, region, context, examples, editorial_status
             FROM expressions
             ORDER BY text",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Expression {
                id: row.get(0)?,
                expression: row.get(1)?,
                meaning: row.get(2)?,
                region: row.get(3)?,
                context: row.get(4)?,
                examples: row
                    .get::<_, Option<String>>(5)?
                    .and_then(|json| serde_json::from_str(&json).ok())
                    .unwrap_or_default(),
                editorial_status: row.get(6)?,
            })
        })?;
        rows.collect()
    }

    /// Todos os verbetes do banco (fallback da palavra do dia quando
    /// nenhum verbete está marcado com `palavra_do_dia_elegivel`).
    pub fn all_entry_ids(&self, limit: usize) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM entries ORDER BY word LIMIT ?1")?;
        let rows = stmt.query_map(params![limit as i64], |row| row.get(0))?;
        rows.collect()
    }

    /// Pesquisa por prefixo e por substring na forma normalizada.
    /// Verbetes que começam com a consulta vêm primeiro.
    pub fn search(&self, query: &str, limit: usize) -> rusqlite::Result<Vec<Entry>> {
        let norm = normalize(query.trim());
        if norm.is_empty() {
            return Ok(Vec::new());
        }
        let prefix = format!("{}%", escape_like(&norm));
        let contains = format!("%{}%", escape_like(&norm));
        let mut stmt = self.conn.prepare(
            "SELECT id, word, syllables, pronunciation, parts_of_speech,
                    etymology, notes, tags, editorial_status
             FROM entries
             WHERE normalized LIKE ?1 ESCAPE '\\'
                OR normalized LIKE ?2 ESCAPE '\\'
             ORDER BY CASE WHEN normalized LIKE ?1 ESCAPE '\\' THEN 0 ELSE 1 END,
                      normalized
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![prefix, contains, limit as i64], |row| {
            self.row_to_entry(row)
        })?;
        let mut result = Vec::new();
        for entry in rows {
            result.push(entry?);
        }
        Ok(result)
    }

    /// Lista de verbetes por letra inicial (navegação alfabética).
    /// Retorna verbetes sem acepções carregadas.
    pub fn words_by_letter(&self, letter: char, limit: usize) -> rusqlite::Result<Vec<Entry>> {
        let pattern = format!("{}%", escape_like(&normalize(&letter.to_string())));
        let mut stmt = self.conn.prepare(
            "SELECT id, word, syllables, pronunciation, parts_of_speech,
                    etymology, notes, tags, editorial_status
             FROM entries
             WHERE normalized LIKE ?1 ESCAPE '\\'
             ORDER BY normalized, word
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![pattern, limit as i64], |row| {
            self.row_to_entry(row)
        })?;
        let mut result = Vec::new();
        for entry in rows {
            result.push(entry?);
        }
        Ok(result)
    }

    // ------------------------------------------------------------------
    // Internos
    // ------------------------------------------------------------------

    fn row_to_entry(&self, row: &rusqlite::Row<'_>) -> rusqlite::Result<Entry> {
        Ok(Entry {
            id: row.get(0)?,
            word: row.get(1)?,
            syllables: json_list(row.get(2)?),
            pronunciation: row.get(3)?,
            parts_of_speech: json_list(row.get(4)?),
            etymology: row.get(5)?,
            notes: row.get(6)?,
            tags: json_list(row.get(7)?),
            editorial_status: row.get(8)?,
            senses: Vec::new(),
        })
    }

    fn load_senses(&self, entry: &mut Entry) -> rusqlite::Result<()> {
        let mut stmt = self.conn.prepare(
            "SELECT id, position, definition, register, region
             FROM senses
             WHERE entry_id = ?1
             ORDER BY position",
        )?;
        let rows = stmt.query_map(params![entry.id.as_str()], |row| {
            Ok(Sense {
                id: row.get(0)?,
                position: row.get(1)?,
                definition: row.get(2)?,
                register: row.get(3)?,
                region: row.get(4)?,
                examples: Vec::new(),
                synonyms: Vec::new(),
                antonyms: Vec::new(),
            })
        })?;
        for sense in rows {
            let mut sense = sense?;
            sense.examples = self.sense_examples(&sense.id)?;
            sense.synonyms = self.sense_relations(&sense.id, "synonym")?;
            sense.antonyms = self.sense_relations(&sense.id, "antonym")?;
            entry.senses.push(sense);
        }
        Ok(())
    }

    fn sense_examples(&self, sense_id: &str) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT text FROM examples
             WHERE sense_id = ?1
             ORDER BY position, id",
        )?;
        let rows = stmt.query_map(params![sense_id], |row| row.get(0))?;
        rows.collect()
    }

    fn sense_relations(&self, sense_id: &str, relation_type: &str) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT word FROM relations
             WHERE sense_id = ?1 AND type = ?2
             ORDER BY id",
        )?;
        let rows = stmt.query_map(params![sense_id, relation_type], |row| row.get(0))?;
        rows.collect()
    }
}

/// Erros de banco de dados do aplicativo.
#[derive(Debug)]
pub enum DatabaseError {
    IncompatibleSchema { found: i64, expected: i64 },
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for DatabaseError {
    fn from(err: rusqlite::Error) -> Self {
        DatabaseError::Sql(err)
    }
}

impl std::fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DatabaseError::IncompatibleSchema { found, expected } => write!(
                f,
                "Versão de esquema incompatível: banco tem {found}, o aplicativo espera {expected}"
            ),
            DatabaseError::Sql(err) => write!(f, "Erro de SQLite: {err}"),
        }
    }
}

impl std::error::Error for DatabaseError {}

/// Escapa caracteres especiais de padrões LIKE (% _ \).
fn escape_like(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch == '%' || ch == '_' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// Desserializa uma coluna JSON de lista de strings.
fn json_list(value: Option<String>) -> Vec<String> {
    value
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_db() -> LanguageDb {
        let db = LanguageDb::open_in_memory().unwrap();
        db.apply_schema().unwrap();
        db.conn()
            .execute_batch(
                r#"
                INSERT INTO meta (key, value) VALUES
                    ('language_id', 'pt-BR'),
                    ('name', 'Português'),
                    ('variant', 'Português brasileiro'),
                    ('version', '0.1.0'),
                    ('entry_count', '1'),
                    ('updated_at', '2026-11-16T00:00:00Z');

                INSERT INTO entries (id, word, normalized, syllables, pronunciation,
                                     parts_of_speech, etymology, notes, tags, editorial_status)
                VALUES ('pt-BR-conhecimento', 'conhecimento', 'conhecimento',
                        '["co","nhe","ci","men","to"]', '/koɲesiˈmẽtu/',
                        '["substantivo"]', 'Do latim cognoscere.', NULL,
                        '["amostra"]', 'draft');

                INSERT INTO senses (id, entry_id, position, definition)
                VALUES ('pt-BR-conhecimento-1', 'pt-BR-conhecimento', 1,
                        'Ato ou efeito de conhecer.');

                INSERT INTO examples (sense_id, position, text)
                VALUES ('pt-BR-conhecimento-1', 0,
                        'O conhecimento é importante para a sociedade.');

                INSERT INTO relations (sense_id, type, word)
                VALUES ('pt-BR-conhecimento-1', 'synonym', 'saber');
                "#,
            )
            .unwrap();
        db
    }

    #[test]
    fn relacoes_entre_acepcoes_de_idiomas_sao_listadas() {
        let db = sample_db();
        db.conn()
            .execute(
                "INSERT INTO sense_links (sense_id, target_language, target_entry_id, target_sense_id, link_type)
                 VALUES ('pt-BR-conhecimento-1', 'en', 'en-knowledge', 'en-knowledge-1', 'related')",
                [],
            )
            .unwrap();

        let links = db.sense_links_for_entry("pt-BR-conhecimento").unwrap();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].target_language, "en");
        assert_eq!(links[0].target_entry_id.as_deref(), Some("en-knowledge"));
        assert_eq!(links[0].target_sense_id.as_deref(), Some("en-knowledge-1"));
        assert_eq!(links[0].link_type, "related");
    }

    #[test]
    fn versao_de_esquema_e_valida() {
        let db = sample_db();
        assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
        db.check_schema().unwrap();
    }

    #[test]
    fn consulta_por_palavra_ignora_acentos() {
        let db = sample_db();
        for query in ["conhecimento", "Conhecimento", "CONHECIMENTO"] {
            let entries = db.entries_by_word(query).unwrap();
            assert_eq!(entries.len(), 1, "consulta: {query}");
            assert_eq!(entries[0].word, "conhecimento");
        }
    }

    #[test]
    fn verbete_traz_acepoes_exemplos_e_sinitimos() {
        let db = sample_db();
        let entry = db.first_by_word("conhecimento").unwrap().unwrap();
        assert_eq!(entry.senses.len(), 1);
        let sense = &entry.senses[0];
        assert_eq!(sense.definition, "Ato ou efeito de conhecer.");
        assert_eq!(
            sense.examples,
            vec!["O conhecimento é importante para a sociedade."]
        );
        assert_eq!(sense.synonyms, vec!["saber"]);
        assert!(sense.antonyms.is_empty());
        assert_eq!(entry.syllables, vec!["co", "nhe", "ci", "men", "to"]);
        assert_eq!(entry.parts_of_speech, vec!["substantivo"]);
    }

    #[test]
    fn pesquisa_por_prefixo_e_substring() {
        let db = sample_db();
        let prefix = db.search("conhe", 10).unwrap();
        assert_eq!(prefix.len(), 1);
        assert_eq!(prefix[0].word, "conhecimento");

        let contains = db.search("hecim", 10).unwrap();
        assert_eq!(contains.len(), 1);

        assert!(db.search("zzzz", 10).unwrap().is_empty());
        assert!(db.search("", 10).unwrap().is_empty());
    }

    #[test]
    fn pesquisa_faz_escape_de_curingas() {
        let db = sample_db();
        // "%" e "_" são curingas de LIKE; não devem trazer resultados indevidos.
        assert!(db.search("%", 10).unwrap().is_empty());
        assert!(db.search("_", 10).unwrap().is_empty());
    }

    #[test]
    fn lista_por_letra() {
        let db = sample_db();
        let words = db.words_by_letter('c', 10).unwrap();
        assert_eq!(words.len(), 1);
        assert_eq!(words[0].word, "conhecimento");
        assert!(db.words_by_letter('z', 10).unwrap().is_empty());
    }

    #[test]
    fn metadados_do_pacote_sao_lidos() {
        let db = sample_db();
        let meta = db.package_meta().unwrap();
        assert_eq!(meta.language_id, "pt-BR");
        assert_eq!(meta.name, "Português");
        assert_eq!(meta.entry_count, 1);
        assert_eq!(db.count_entries().unwrap(), 1);
        assert_eq!(db.count_expressions().unwrap(), 0);
    }

    #[test]
    fn verbete_por_identificador_e_encontrado() {
        let db = sample_db();
        let entry = db.entry_by_id("pt-BR-conhecimento").unwrap().unwrap();
        assert_eq!(entry.word, "conhecimento");
        assert_eq!(entry.senses.len(), 1);
        assert_eq!(entry.senses[0].synonyms, vec!["saber"]);

        assert!(db.entry_by_id("pt-BR-inexistente").unwrap().is_none());
    }

    #[test]
    fn verbetes_por_tag_de_descoberta_sao_listados() {
        let db = sample_db();
        db.conn()
            .execute_batch(
                r#"
                INSERT INTO entries (id, word, normalized, syllables, parts_of_speech,
                                     editorial_status)
                VALUES ('pt-BR-beneplacito', 'beneplácito', 'beneplacito', '[]',
                        '["substantivo masculino"]', 'draft'),
                       ('pt-BR-nescio', 'néscio', 'nescio', '[]', '["adjetivo"]', 'draft'),
                       ('pt-BR-apogeu', 'apogeu', 'apogeu', '[]',
                        '["substantivo masculino"]', 'draft');

                INSERT INTO discovery_tags (entry_id, tag) VALUES
                    ('pt-BR-beneplacito', 'pouco_conhecida'),
                    ('pt-BR-nescio', 'pouco_conhecida'),
                    ('pt-BR-apogeu', 'palavra_do_dia_elegivel');
                "#,
            )
            .unwrap();

        let little_known = db.entries_by_tag("pouco_conhecida", 10).unwrap();
        assert_eq!(little_known.len(), 2, "só os verbetes marcados");
        assert_eq!(little_known[0].word, "beneplácito", "ordem alfabética");

        let limited = db.entries_by_tag("pouco_conhecida", 1).unwrap();
        assert_eq!(limited.len(), 1);

        let eligible = db.entries_by_tag("palavra_do_dia_elegivel", 10).unwrap();
        assert_eq!(eligible.len(), 1);
        assert_eq!(eligible[0].word, "apogeu");

        assert!(db.entries_by_tag("tag_inexistente", 10).unwrap().is_empty());

        // Fallback da palavra do dia: todos os verbetes do banco.
        let all = db.all_entry_ids(10).unwrap();
        assert_eq!(all.len(), 4, "conhecimento + 3 verbetes do teste");
    }

    #[test]
    fn expressoes_sao_lidas_com_status_editorial() {
        let db = sample_db();
        db.conn()
            .execute_batch(
                r#"
                INSERT INTO expressions (id, text, normalized, meaning, region, context,
                                         examples, editorial_status)
                VALUES ('pt-BR-pe-de-meia', 'pé de meia', 'pe de meia',
                        'Reserva de dinheiro poupada.', 'Brasil', 'coloquial',
                        '["Ele guardou um pé de meia."]', 'draft');
                "#,
            )
            .unwrap();

        let expressions = db.expressions().unwrap();
        assert_eq!(expressions.len(), 1);
        let expr = &expressions[0];
        assert_eq!(expr.expression, "pé de meia");
        assert_eq!(expr.editorial_status, "draft");
        assert_eq!(expr.examples, vec!["Ele guardou um pé de meia."]);
    }

    #[test]
    fn primeira_definicao_e_retornada_como_previa() {
        let db = sample_db();
        let preview = db
            .first_definition("pt-BR-conhecimento")
            .unwrap()
            .unwrap();
        assert_eq!(preview, "Ato ou efeito de conhecer.");

        assert!(db.first_definition("pt-BR-inexistente").unwrap().is_none());
    }

    #[test]
    fn esquema_incompativel_e_detectado() {
        let db = LanguageDb::open_in_memory().unwrap();
        db.conn()
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        let err = db.check_schema().unwrap_err();
        assert!(matches!(err, DatabaseError::IncompatibleSchema { .. }));
    }
}
