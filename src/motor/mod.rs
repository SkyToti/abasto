//! El motor de Abasto: reglas, cálculos y lectura/escritura de Excel. No sabe nada de pantallas
//! (sin Leptos) y se prueba con `cargo test`.

pub mod abasto;
pub mod catalogo;
pub mod datos;
pub mod ejemplo;
pub mod escribir;
pub mod fecha;
pub mod leer;
pub mod reglas;
pub mod texto;

#[cfg(test)]
mod pruebas;

use catalogo::Catalogo;
use datos::Libro;
use fecha::Fecha;
use reglas::Revision;

/// Revisa un libro: con el catálogo de ejemplo si son los datos de ejemplo, o con uno deducido del archivo.
pub fn revisar_libro(libro: &Libro, de_ejemplo: bool, hoy: Fecha) -> Revision {
    let base = Catalogo::ejemplo();
    if de_ejemplo {
        reglas::revisar(libro, &base, hoy)
    } else {
        let cat = reglas::deducir_catalogo(libro, &base);
        reglas::revisar(libro, &cat, hoy)
    }
}
