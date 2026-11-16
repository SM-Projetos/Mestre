//! Mestre — Dicionário multilíngue offline.
//!
//! Fase 1 — Fundação: janela principal, tema, sidebar e navegação.

slint::include_modules!();

fn main() {
    let app = AppWindow::new().expect("Falha ao criar a janela principal");
    app.run().expect("Falha ao executar o loop de eventos do Slint");
}
