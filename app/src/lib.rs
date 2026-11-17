//! Mestre — biblioteca central do aplicativo.
//!
//! Organização:
//! - [`core`]: utilidades de base (normalização, caminhos do usuário).
//! - [`database`]: acesso aos bancos de idiomas (SQLite).
//! - [`discovery`]: seleções da tela inicial "Descobrir palavras".
//! - [`languages`]: registro central e pacotes de idiomas instalados.
//! - [`user`]: dados pessoais (favoritos, histórico, preferências).

pub mod core;
pub mod database;
pub mod discovery;
pub mod languages;
pub mod user;
