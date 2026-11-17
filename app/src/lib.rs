//! Mestre — biblioteca central do aplicativo.
//!
//! Organização:
//! - [`core`]: utilidades de base (normalização de texto).
//! - [`database`]: acesso aos bancos de idiomas (SQLite).
//! - [`discovery`]: seleções da tela inicial "Descobrir palavras".

pub mod core;
pub mod database;
pub mod discovery;
