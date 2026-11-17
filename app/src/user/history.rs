//! Histórico: pesquisas realizadas e verbetes abertos.
//!
//! Cada registro guarda a palavra consultada, o idioma, data e horário
//! e, quando houver, o verbete correspondente — permitindo reabri-lo
//! com um clique. Consultas repetidas do mesmo termo no mesmo idioma
//! atualizam o registro existente em vez de duplicá-lo.

use super::{now_iso, UserDb};
use rusqlite::{params, OptionalExtension};

/// Registro do histórico de consultas.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryRecord {
    pub id: i64,
    pub word: String,
    pub language: String,
    pub entry_id: Option<String>,
    pub occurred_at: String,
}

/// Registra uma consulta; se a mesma palavra já foi consultada no
/// mesmo idioma, o registro existente é atualizado (novo horário e,
/// quando aplicável, verbete associado).
pub fn record(
    db: &UserDb,
    word: &str,
    language: &str,
    entry_id: Option<&str>,
) -> rusqlite::Result<()> {
    db.conn().execute(
        "INSERT INTO history (word, language, entry_id, occurred_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(word, language) DO UPDATE SET
             entry_id = excluded.entry_id,
             occurred_at = excluded.occurred_at",
        params![word, language, entry_id, now_iso()],
    )?;
    Ok(())
}

/// Lista os registros mais recentes.
pub fn list(db: &UserDb, limit: usize) -> rusqlite::Result<Vec<HistoryRecord>> {
    let mut stmt = db.conn().prepare(
        "SELECT id, word, language, entry_id, occurred_at
         FROM history
         ORDER BY occurred_at DESC, id DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit as i64], |row| {
        Ok(HistoryRecord {
            id: row.get(0)?,
            word: row.get(1)?,
            language: row.get(2)?,
            entry_id: row.get(3)?,
            occurred_at: row.get(4)?,
        })
    })?;
    rows.collect()
}

/// Encontra um registro pelo termo e idioma (busca do último acesso).
pub fn find(
    db: &UserDb,
    word: &str,
    language: &str,
) -> rusqlite::Result<Option<HistoryRecord>> {
    db.conn()
        .query_row(
            "SELECT id, word, language, entry_id, occurred_at
             FROM history
             WHERE word = ?1 AND language = ?2",
            params![word, language],
            |row| {
                Ok(HistoryRecord {
                    id: row.get(0)?,
                    word: row.get(1)?,
                    language: row.get(2)?,
                    entry_id: row.get(3)?,
                    occurred_at: row.get(4)?,
                })
            },
        )
        .optional()
}

/// Limpa todo o histórico.
pub fn clear(db: &UserDb) -> rusqlite::Result<usize> {
    db.conn().execute("DELETE FROM history", [])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consulta_e_registrada_com_dados_completos() {
        let db = UserDb::open_in_memory().unwrap();

        record(&db, "bruma", "pt-BR", Some("pt-BR-bruma")).unwrap();

        let saved = list(&db, 10).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].word, "bruma");
        assert_eq!(saved[0].language, "pt-BR");
        assert_eq!(saved[0].entry_id.as_deref(), Some("pt-BR-bruma"));
        assert!(!saved[0].occurred_at.is_empty(), "data e horário presentes");
    }

    #[test]
    fn consulta_repetida_e_atualizada_sem_duplicar() {
        let db = UserDb::open_in_memory().unwrap();

        record(&db, "bruma", "pt-BR", None).unwrap();
        record(&db, "bruma", "pt-BR", Some("pt-BR-bruma")).unwrap();

        let saved = list(&db, 10).unwrap();
        assert_eq!(saved.len(), 1, "deduplicação por (palavra, idioma)");
        assert_eq!(saved[0].entry_id.as_deref(), Some("pt-BR-bruma"));

        // Mesma palavra em idioma distinto é um registro próprio.
        record(&db, "bruma", "en", None).unwrap();
        assert_eq!(list(&db, 10).unwrap().len(), 2);
    }

    #[test]
    fn listagem_e_ordenada_do_mais_recente() {
        let db = UserDb::open_in_memory().unwrap();

        record(&db, "primeira", "pt-BR", None).unwrap();
        record(&db, "segunda", "pt-BR", None).unwrap();

        let saved = list(&db, 10).unwrap();
        assert_eq!(saved[0].word, "segunda", "mais recente primeiro");
    }

    #[test]
    fn find_localiza_o_registro_salvo() {
        let db = UserDb::open_in_memory().unwrap();
        record(&db, "bruma", "pt-BR", Some("pt-BR-bruma")).unwrap();

        let found = find(&db, "bruma", "pt-BR").unwrap().unwrap();
        assert_eq!(found.entry_id.as_deref(), Some("pt-BR-bruma"));

        assert!(find(&db, "inexistente", "pt-BR").unwrap().is_none());
    }

    #[test]
    fn limpar_historico_remove_todos_os_registros() {
        let db = UserDb::open_in_memory().unwrap();
        record(&db, "bruma", "pt-BR", None).unwrap();
        record(&db, "esmero", "pt-BR", None).unwrap();

        clear(&db).unwrap();
        assert!(list(&db, 10).unwrap().is_empty());
    }
}
