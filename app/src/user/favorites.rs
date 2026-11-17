//! Favoritos: verbetes e expressões salvos pelo usuário.
//!
//! O texto da palavra é guardado junto com o identificador para
//! exibição direta, sem consultar o acervo — a abertura completa
//! continua passando pelo banco do idioma.

use super::{now_iso, UserDb};
use rusqlite::{params, OptionalExtension};

/// Verbete ou expressão salvo pelo usuário.
#[derive(Debug, Clone, PartialEq)]
pub struct Favorite {
    pub entry_id: String,
    pub language: String,
    pub word: String,
    pub part_of_speech: Option<String>,
    pub created_at: String,
}

/// Salva (ou atualiza) um item nos favoritos.
pub fn add(
    db: &UserDb,
    entry_id: &str,
    language: &str,
    word: &str,
    part_of_speech: Option<&str>,
) -> rusqlite::Result<()> {
    db.conn().execute(
        "INSERT INTO favorites (entry_id, language, word, part_of_speech, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(entry_id, language) DO UPDATE SET
             word = excluded.word,
             part_of_speech = excluded.part_of_speech,
             created_at = excluded.created_at",
        params![entry_id, language, word, part_of_speech, now_iso()],
    )?;
    Ok(())
}

/// Remove um item dos favoritos (nada acontece se não estiver salvo).
pub fn remove(db: &UserDb, entry_id: &str, language: &str) -> rusqlite::Result<usize> {
    db.conn().execute(
        "DELETE FROM favorites WHERE entry_id = ?1 AND language = ?2",
        params![entry_id, language],
    )
}

/// O item está nos favoritos?
pub fn is_favorite(db: &UserDb, entry_id: &str, language: &str) -> rusqlite::Result<bool> {
    let found: Option<String> = db
        .conn()
        .query_row(
            "SELECT entry_id FROM favorites WHERE entry_id = ?1 AND language = ?2",
            params![entry_id, language],
            |row| row.get(0),
        )
        .optional()?;
    Ok(found.is_some())
}

/// Lista os favoritos, do mais recente para o mais antigo.
pub fn list(db: &UserDb, limit: usize) -> rusqlite::Result<Vec<Favorite>> {
    let mut stmt = db.conn().prepare(
        "SELECT entry_id, language, word, part_of_speech, created_at
         FROM favorites
         ORDER BY created_at DESC, rowid DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit as i64], |row| {
        Ok(Favorite {
            entry_id: row.get(0)?,
            language: row.get(1)?,
            word: row.get(2)?,
            part_of_speech: row.get(3)?,
            created_at: row.get(4)?,
        })
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorito_e_salvo_listado_e_removido() {
        let db = UserDb::open_in_memory().unwrap();

        add(&db, "pt-BR-bruma", "pt-BR", "bruma", Some("substantivo feminino")).unwrap();
        assert!(is_favorite(&db, "pt-BR-bruma", "pt-BR").unwrap());

        let saved = list(&db, 10).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].word, "bruma");
        assert_eq!(
            saved[0].part_of_speech.as_deref(),
            Some("substantivo feminino")
        );

        remove(&db, "pt-BR-bruma", "pt-BR").unwrap();
        assert!(!is_favorite(&db, "pt-BR-bruma", "pt-BR").unwrap());
        assert!(list(&db, 10).unwrap().is_empty());
    }

    #[test]
    fn favorito_repetido_e_atualizado_sem_duplicar() {
        let db = UserDb::open_in_memory().unwrap();

        add(&db, "pt-BR-bruma", "pt-BR", "bruma", None).unwrap();
        add(&db, "pt-BR-bruma", "pt-BR", "bruma", Some("substantivo feminino")).unwrap();

        let saved = list(&db, 10).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].part_of_speech.as_deref(), Some("substantivo feminino"));
    }

    #[test]
    fn listagem_e_ordenada_do_mais_recente() {
        let db = UserDb::open_in_memory().unwrap();

        add(&db, "pt-BR-a", "pt-BR", "primeira", None).unwrap();
        add(&db, "pt-BR-b", "pt-BR", "segunda", None).unwrap();

        let saved = list(&db, 10).unwrap();
        assert_eq!(saved[0].word, "segunda", "mais recente primeiro");
        assert_eq!(saved[1].word, "primeira");
    }
}
