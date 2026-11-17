//! Mestre — biblioteca central do aplicativo.
//!
//! Organização:
//! - [`core`]: utilidades de base (normalização, caminhos do usuário).
//! - [`database`]: acesso aos bancos de idiomas (SQLite).
//! - [`discovery`]: seleções da tela inicial "Descobrir palavras".
//! - [`user`]: dados pessoais (favoritos, histórico, preferências).

pub mod core;
pub mod database;
pub mod discovery;
pub mod user;
