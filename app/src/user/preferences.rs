//! Preferências do usuário: armazenamento chave-valor simples.
//!
//! Exemplos de chaves:
//! `theme` ("light" | "dark") — legado: espelha a família de cores
//!   (famílias escuras gravam "dark", as claras gravam "light");
//! `familia` ("clara" | "escura" | "vinho" | "verde-escura" | "rosa-clara");
//! `glass` ("true" | "false") — efeito de vidro (transparência + blur do
//!   compositor; padrão "false");
//! `font_size` ("pequeno" | "medio" | "grande" | "muito-grande");
//! `main_language` — idioma principal selecionado.

use super::{now_iso, UserDb};
use rusqlite::{params, OptionalExtension};

/// Lê o valor de uma preferência.
pub fn get(db: &UserDb, key: &str) -> rusqlite::Result<Option<String>> {
    db.conn()
        .query_row(
            "SELECT value FROM preferences WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
}

/// Grava (ou atualiza) uma preferência.
pub fn set(db: &UserDb, key: &str, value: &str) -> rusqlite::Result<()> {
    db.conn().execute(
        "INSERT INTO preferences (key, value, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET
             value = excluded.value,
             updated_at = excluded.updated_at",
        params![key, value, now_iso()],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferencia_e_lida_e_atualizada() {
        let db = UserDb::open_in_memory().unwrap();

        assert!(get(&db, "theme").unwrap().is_none());

        set(&db, "theme", "dark").unwrap();
        assert_eq!(get(&db, "theme").unwrap().as_deref(), Some("dark"));

        set(&db, "theme", "light").unwrap();
        assert_eq!(get(&db, "theme").unwrap().as_deref(), Some("light"));
    }
}
