//! Abasto: revisar captura, abasto y recetas surtidas, y reporte en Excel. Todo corre en el aparato.

mod motor;
mod ui;

fn main() {
    leptos::mount::mount_to_body(ui::App);
}
