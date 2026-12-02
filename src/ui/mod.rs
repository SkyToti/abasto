//! La cara de Abasto: tres pestañas (Revisar captura, Abasto, Reporte), abajo en el celular y arriba en PC.

mod abasto;
pub mod navegador;
mod reporte;
mod revisar;

use crate::motor::abasto::{calcular, Tablero};
use crate::motor::datos::{Hoja, Libro};
use crate::motor::ejemplo::{generar, Tamano};
use crate::motor::fecha::Fecha;
use crate::motor::leer;
use crate::motor::reglas::Revision;
use crate::motor::revisar_libro;
use leptos::prelude::*;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum Origen {
    Ejemplo,
    Grande,
    Archivo(String),
}

impl Origen {
    pub fn propio(&self) -> bool {
        matches!(self, Origen::Archivo(_))
    }
}

pub struct Analisis {
    pub rev: Revision,
    pub tablero: Tablero,
    pub ms: f64,
    pub origen: Origen,
    pub hojas: Vec<Hoja>,
    pub pedidos: usize,
    pub lotes: usize,
    pub recetas: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Estado {
    Listo,
    Cargando(String),
    /// (qué pasó, qué hacer)
    Error(String, String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pestana {
    Revisar,
    Abasto,
    Reporte,
}

#[derive(Clone, Copy)]
pub struct Ctx {
    pub analisis: RwSignal<Arc<Analisis>>,
    pub estado: RwSignal<Estado>,
    pub pestana: RwSignal<Pestana>,
}

/// Revisa y calcula, midiendo el tiempo (lo que se muestra como «revisados en X ms»).
pub fn analizar(libro: Libro, origen: Origen, hoy: Fecha) -> Analisis {
    let t0 = navegador::ahora_ms();
    let rev = revisar_libro(&libro, !origen.propio(), hoy);
    let tablero = calcular(&rev, None);
    let ms = navegador::ahora_ms() - t0;
    Analisis { tablero, ms, hojas: libro.hojas.clone(), pedidos: libro.pedidos.len(), lotes: libro.inventario.len(), recetas: libro.recetas.len(), rev, origen }
}

impl Ctx {
    pub fn usar_ejemplo(self, grande: bool) {
        let estado = self.estado;
        let analisis = self.analisis;
        estado.set(Estado::Cargando(if grande { "Armando un archivo de 10,000 renglones…".into() } else { "Cargando los datos de ejemplo…".into() }));
        leptos::task::spawn_local(async move {
            navegador::dejar_pintar().await;
            let hoy = navegador::hoy();
            let (t, o) = if grande { (Tamano::GRANDE, Origen::Grande) } else { (Tamano::NORMAL, Origen::Ejemplo) };
            analisis.set(Arc::new(analizar(generar(hoy, t), o, hoy)));
            estado.set(Estado::Listo);
        });
    }

    pub fn cargar_archivos(self, archivos: Vec<web_sys::File>) {
        if archivos.is_empty() {
            return;
        }
        let nombres: Vec<String> = archivos.iter().map(|a| a.name()).collect();
        let (estado, analisis, pestana) = (self.estado, self.analisis, self.pestana);
        estado.set(Estado::Cargando(format!("Leyendo {}…", nombres.join(", "))));
        pestana.set(Pestana::Revisar);
        navegador::al_inicio();
        leptos::task::spawn_local(async move {
            navegador::dejar_pintar().await;
            let mut libro = Libro::default();
            for a in &archivos {
                let bytes = match navegador::bytes_de(a).await {
                    Ok(b) => b,
                    Err(e) => {
                        estado.set(Estado::Error(format!("No pude abrir «{}».", a.name()), e));
                        return;
                    }
                };
                match leer::leer_archivo(&a.name(), &bytes) {
                    Ok(l) => leer::juntar(&mut libro, l),
                    Err(e) => {
                        let (que, como) = e.mensaje();
                        estado.set(Estado::Error(format!("«{}»: {que}", a.name()), como));
                        return;
                    }
                }
            }
            libro.hojas.sort();
            if libro.renglones() == 0 {
                estado.set(Estado::Error(
                    format!("«{}» trae los encabezados pero ningún renglón.", nombres.join(", ")),
                    "Pega tus datos debajo de los encabezados y vuelve a cargarlo.".into(),
                ));
                return;
            }
            let hoy = navegador::hoy();
            analisis.set(Arc::new(analizar(libro, Origen::Archivo(nombres.join(" + ")), hoy)));
            estado.set(Estado::Listo);
        });
    }
}

#[component]
fn Pestanas() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let boton = move |p: Pestana, texto: &'static str| {
        view! {
            <button
                class="pestana"
                role="tab"
                aria-selected=move || (ctx.pestana.get() == p).to_string()
                on:click=move |_| {
                    if ctx.pestana.get_untracked() != p {
                        ctx.pestana.set(p);
                        navegador::al_inicio();
                    }
                }
            >
                {texto}
            </button>
        }
    };
    view! {
        <nav class="pestanas" role="tablist" aria-label="Pantallas">
            {boton(Pestana::Revisar, "Revisar captura")}
            {boton(Pestana::Abasto, "Abasto")}
            {boton(Pestana::Reporte, "Reporte")}
        </nav>
    }
}

/// Qué se está viendo, en la barra: datos de ejemplo o el nombre del archivo de la persona.
fn etiqueta_origen(o: &Origen) -> String {
    match o {
        Origen::Ejemplo => "Demostración · datos de ejemplo".into(),
        Origen::Grande => "Demostración · 10,000 renglones de ejemplo".into(),
        Origen::Archivo(n) => format!("Tu archivo: {n}"),
    }
}

#[component]
pub fn App() -> impl IntoView {
    let hoy = navegador::hoy();
    let inicial = analizar(generar(hoy, Tamano::NORMAL), Origen::Ejemplo, hoy);
    let ctx = Ctx { analisis: RwSignal::new(Arc::new(inicial)), estado: RwSignal::new(Estado::Listo), pestana: RwSignal::new(Pestana::Revisar) };
    provide_context(ctx);
    navegador::quitar_arranque();

    view! {
        <header class="barra">
            <div class="marca"><i aria-hidden="true"></i>"Abasto"</div>
            <Pestanas />
            <span class="origen" class:propio=move || ctx.analisis.get().origen.propio()>
                {move || etiqueta_origen(&ctx.analisis.get().origen)}
            </span>
        </header>
        <main id="contenido">
            {move || match ctx.pestana.get() {
                Pestana::Revisar => view! { <revisar::Revisar /> }.into_any(),
                Pestana::Abasto => view! { <abasto::Abasto /> }.into_any(),
                Pestana::Reporte => view! { <reporte::Reporte /> }.into_any(),
            }}
            <footer class="pie">
                <span>"Tus archivos no salen de este aparato."</span>
                <span>"Hecho por Diego Benítez · " <a href="https://skytoti.github.io" target="_blank" rel="noopener">"skytoti.github.io"</a></span>
            </footer>
        </main>
    }
}
