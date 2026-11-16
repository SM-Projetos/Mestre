//! Geração do código da interface Slint durante a compilação.

fn main() {
    slint_build::compile("ui/app-window.slint")
        .expect("Falha ao compilar a interface Slint");
}
