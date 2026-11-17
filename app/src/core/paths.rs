//! Caminhos de dados do usuário.
//!
//! Dados pessoais (favoritos, histórico, preferências e seleções de
//! descoberta) ficam no diretório de dados do usuário, separados dos
//! bancos de idiomas distribuídos com o aplicativo.

use std::path::PathBuf;

/// Diretório de dados do usuário (XDG_DATA_HOME ou ~/.local/share).
pub fn user_data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            home.join(".local").join("share")
        })
        .join("mestre")
}

/// Caminho do banco pessoal do usuário (`user.db`).
pub fn user_db_path() -> PathBuf {
    user_data_dir().join("user.db")
}
