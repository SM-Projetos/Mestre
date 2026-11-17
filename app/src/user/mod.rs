//! Banco de dados pessoal do usuário (SQLite).
//!
//! Um único arquivo no diretório de dados do usuário, separado dos
//! bancos de idiomas distribuídos: atualizações do acervo nunca
//! afetam favoritos, histórico ou preferências.
//!
//! Submódulos:
//! - [`favorites`]: verbetes e expressões salvos.
//! - [`history`]: pesquisas realizadas e verbetes abertos.
//! - [`preferences`]: preferências chave-valor (tema etc.).

pub mod favorites;
pub mod history;
pub mod preferences;

use chrono::Utc;
use rusqlite::Connection;
use std::path::Path;

/// Esquema SQL compartilhado do banco pessoal.
pub const SCHEMA_SQL: &str = include_str!("../../../database/user_schema.sql");

/// Versão do esquema pessoal suportada por este código.
pub const SCHEMA_VERSION: i64 = 1;

/// Banco de dados pessoal do usuário.
pub struct UserDb {
    conn: Connection,
}

impl UserDb {
    /// Abre (criando, se necessário) o banco pessoal no caminho indicado.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let db = Self { conn };
        db.apply_schema()?;
        db.check_schema()?;
        Ok(db)
    }

    /// Banco pessoal em memória (testes).
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.apply_schema()?;
        Ok(db)
    }

    /// Aplica o esquema SQL compartilhado (construção e testes).
    pub fn apply_schema(&self) -> rusqlite::Result<()> {
        self.conn.execute_batch(SCHEMA_SQL)
    }

    /// Versão do esquema gravada no banco (PRAGMA user_version).
    pub fn schema_version(&self) -> rusqlite::Result<i64> {
        self.conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
    }

    /// Verifica que o esquema do banco é suportado.
    pub fn check_schema(&self) -> rusqlite::Result<()> {
        let version = self.schema_version()?;
        if version != SCHEMA_VERSION {
            return Err(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT),
                Some(format!(
                    "esquema do banco pessoal incompatível: versão {version}, esperada {SCHEMA_VERSION}"
                )),
            ));
        }
        Ok(())
    }

    /// Acesso direto à conexão (consultas dos submódulos).
    pub fn conn(&self) -> &Connection {
        &self.conn
    }
}

/// Instante atual em ISO 8601 UTC (padrão dos campos de data/hora).
/// Precisão de milissegundos para ordenar registros do mesmo segundo.
pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versao_de_esquema_e_valida() {
        let db = UserDb::open_in_memory().unwrap();
        assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
    }
}
