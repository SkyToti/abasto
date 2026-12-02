//! Puente mínimo con el navegador: reloj, fecha de hoy, leer archivos elegidos y descargar el Excel.
//! Nada de red: los archivos se leen y se generan en memoria.

use crate::motor::fecha::Fecha;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

pub const MIME_XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// Milisegundos de alta precisión (para decir en pantalla cuánto tardó).
pub fn ahora_ms() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map(|p| p.now()).unwrap_or(0.0)
}

/// La fecha de hoy en el reloj del aparato.
pub fn hoy() -> Fecha {
    let d = js_sys::Date::new_0();
    Fecha::desde_ymd(d.get_full_year() as i32, d.get_month() + 1, d.get_date()).unwrap_or(Fecha(20_424))
}

/// Deja que el navegador pinte (dos cuadros) antes de un trabajo pesado: así «Leyendo…» se ve.
pub async fn dejar_pintar() {
    for _ in 0..2 {
        let p = js_sys::Promise::new(&mut |res, _| {
            if let Some(w) = web_sys::window() {
                let _ = w.request_animation_frame(&res);
            }
        });
        let _ = JsFuture::from(p).await;
    }
    let p = js_sys::Promise::new(&mut |res, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&res, 0);
        }
    });
    let _ = JsFuture::from(p).await;
}

/// Bytes de un archivo elegido por la persona.
pub async fn bytes_de(archivo: &web_sys::File) -> Result<Vec<u8>, String> {
    let buf = JsFuture::from(archivo.array_buffer()).await.map_err(|_| "No se pudo abrir el archivo.".to_string())?;
    Ok(js_sys::Uint8Array::new(&buf).to_vec())
}

/// Descarga unos bytes como archivo (en el celular abre «Guardar» o la vista previa).
pub fn descargar(nombre: &str, mime: &str, bytes: &[u8]) -> Result<(), JsValue> {
    let arreglo = js_sys::Uint8Array::from(bytes);
    let partes = js_sys::Array::of1(&arreglo);
    let op = web_sys::BlobPropertyBag::new();
    op.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&partes, &op)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let doc = web_sys::window().and_then(|w| w.document()).ok_or(JsValue::NULL)?;
    let a: web_sys::HtmlAnchorElement = doc.create_element("a")?.unchecked_into();
    a.set_href(&url);
    a.set_download(nombre);
    if let Some(b) = doc.body() {
        b.append_child(&a)?;
        a.click();
        a.remove();
    }
    let u = url.clone();
    leptos::prelude::set_timeout(
        move || {
            let _ = web_sys::Url::revoke_object_url(&u);
        },
        std::time::Duration::from_secs(60),
    );
    Ok(())
}

/// Sube al inicio de la página (al cambiar de pestaña o cargar un archivo).
pub fn al_inicio() {
    if let Some(w) = web_sys::window() {
        w.scroll_to_with_x_and_y(0.0, 0.0);
    }
}

/// Quita el aviso de «cargando» que trae el HTML (se pinta antes de que llegue el WebAssembly).
pub fn quitar_arranque() {
    if let Some(e) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("arranque")) {
        e.remove();
    }
}
