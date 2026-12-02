//! Pantalla 1 · Revisar captura: qué está mal capturado, renglón por renglón, con cómo corregirlo.

use super::{navegador, Analisis, Ctx, Estado, Origen};
use crate::motor::datos::Hoja;
use crate::motor::escribir;
use crate::motor::reglas::Regla;
use crate::motor::texto::{miles, plural};
use leptos::prelude::*;
use std::sync::Arc;

/// Cuántos renglones se muestran de cada tipo antes de «Ver más».
const DE_A_POCO: usize = 20;

pub fn ms_texto(ms: f64) -> String {
    if ms < 1.0 {
        "menos de 1 ms".into()
    } else {
        format!("{}\u{a0}ms", miles(ms.round() as i64))
    }
}

#[component]
fn Encabezado() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        if let Estado::Cargando(msg) = ctx.estado.get() {
            return view! {
                <div class="encabezado" role="status" aria-live="polite">
                    <h1 class="titular">{msg}</h1>
                    <p class="bajada">"Todo se revisa aquí mismo, en tu aparato."</p>
                    <div class="barra-espera"><span></span></div>
                </div>
            }
            .into_any();
        }
        let a = ctx.analisis.get();
        let malos = a.rev.renglones_con_error;
        let titular = if malos == 0 {
            view! { <h1 class="titular"><em class="v">"Nada por corregir:"</em>" la captura está lista para remisionar."</h1> }.into_any()
        } else {
            view! {
                <h1 class="titular">
                    <em class="r">{plural(malos, "renglón", "renglones")}</em>
                    {if malos == 1 { " por corregir antes de que salga en una remisión." } else { " por corregir antes de que salgan en una remisión." }}
                </h1>
            }
            .into_any()
        };
        let pct = if a.rev.renglones == 0 { 0.0 } else { malos as f64 * 100.0 / a.rev.renglones as f64 };
        view! {
            <div class="encabezado" role="status" aria-live="polite">
                {titular}
                <p class="bajada">{format!(
                    "Revisé {} de Pedidos, Inventario y Recetas contra siete reglas, aquí en tu aparato.",
                    plural(a.rev.renglones, "renglón", "renglones")
                )}</p>
            </div>
            <section class="kpis kpis-3">
                <div class="kpi">
                    <small>"Renglones revisados"</small>
                    <strong>{miles(a.rev.renglones as i64)}</strong>
                    <p class="d">{format!("Pedidos {} · Lotes {} · Recetas {}", miles(a.pedidos as i64), miles(a.lotes as i64), miles(a.recetas as i64))}</p>
                </div>
                <div class="kpi">
                    <small>"Por corregir"</small>
                    <strong class:r={malos > 0} class:v={malos == 0}>{miles(malos as i64)}</strong>
                    <p class="d">{format!("{:.1} % de los renglones · {}", pct, plural(a.rev.hallazgos.len(), "detalle", "detalles"))}</p>
                </div>
                <div class="kpi">
                    <small>"Tiempo de revisión"</small>
                    <strong class="tiempo">{ms_texto(a.ms)}</strong>
                    <p class="d">"En este aparato, sin internet"</p>
                </div>
            </section>
        }
        .into_any()
    }
}

fn descargar_plantilla() {
    if let Ok(b) = escribir::plantilla(navegador::hoy()) {
        let _ = navegador::descargar("plantilla-abasto.xlsx", navegador::MIME_XLSX, &b);
    }
}

#[component]
fn Datos() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let al_elegir = move |ev: leptos::ev::Event| {
        let input: web_sys::HtmlInputElement = event_target(&ev);
        let mut archivos = Vec::new();
        if let Some(lista) = input.files() {
            for i in 0..lista.length() {
                if let Some(f) = lista.get(i) {
                    archivos.push(f);
                }
            }
        }
        // Permite volver a elegir el mismo archivo después de corregirlo.
        input.set_value("");
        ctx.cargar_archivos(archivos);
    };
    let ocupado = move || matches!(ctx.estado.get(), Estado::Cargando(_));

    view! {
        <section class="panel">
            <header><h2>"Archivo"</h2><span>".xlsx o .csv"</span></header>
            <div class="panel-cuerpo">
                {move || match ctx.estado.get() {
                    Estado::Error(que, como) => view! {
                        <div class="aviso-error" role="alert">
                            <p class="que">{que}</p>
                            <p class="como">{como}</p>
                            <p class="sub">"Sigues viendo los datos que ya tenías cargados."</p>
                        </div>
                    }.into_any(),
                    _ => ().into_any(),
                }}
                {move || {
                    let a = ctx.analisis.get();
                    fuente(&a)
                }}
                <div class="acciones">
                    <label class="boton primario" class:apagado=ocupado>
                        <input
                            type="file"
                            class="oculto"
                            multiple
                            accept=".xlsx,.csv,text/csv,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                            on:change=al_elegir
                            prop:disabled=ocupado
                        />
                        "Revisar mi Excel o CSV"
                    </label>
                    <button class="boton" on:click=move |_| descargar_plantilla()>"Descargar plantilla"</button>
                    {move || {
                        let o = ctx.analisis.get().origen.clone();
                        let grande = (o != Origen::Grande).then(|| view! {
                            <button class="enlace" on:click=move |_| ctx.usar_ejemplo(true) disabled=ocupado>
                                "Probar con 10,000 renglones"
                            </button>
                        });
                        let volver = (o != Origen::Ejemplo).then(|| view! {
                            <button class="enlace" on:click=move |_| ctx.usar_ejemplo(false) disabled=ocupado>
                                "Volver a los datos de ejemplo"
                            </button>
                        });
                        view! { {grande} {volver} }
                    }}
                </div>
            </div>
        </section>
    }
}

fn fuente(a: &Arc<Analisis>) -> impl IntoView {
    let faltan: Vec<_> = [
        (Hoja::Pedidos, "sin ella no hay pedido contra existencia"),
        (Hoja::Inventario, "sin ella no hay existencias ni caducidades"),
        (Hoja::Recetas, "sin ella no hay indicador de recetas surtidas"),
    ]
    .into_iter()
    .filter(|(h, _)| !a.hojas.contains(h))
    .map(|(h, por)| view! { <li>"No trae la hoja " <b>{h.nombre()}</b> ": " {por} "."</li> })
    .collect();
    let propio = a.origen.propio();
    let nombre = match &a.origen {
        Origen::Archivo(n) => n.clone(),
        Origen::Ejemplo => "Datos de ejemplo".into(),
        Origen::Grande => "Datos de ejemplo · 10,000 renglones".into(),
    };
    view! {
        <div class="fuente">
            <p class="fuente-nombre">{nombre}</p>
            {(!faltan.is_empty()).then(|| view! { <ul class="faltan">{faltan}</ul> })}
            <p class="sub">{if propio {
                "Tu archivo no trae catálogo: tomo como dadas de alta las unidades que aparecen 3 veces o más y, como claves del catálogo, las de tu inventario."
            } else {
                "Unidades médicas inventadas; claves con el formato del Compendio Nacional (catálogo de ejemplo)."
            }}</p>
        </div>
    }
}

#[component]
fn Tipo(analisis: Arc<Analisis>, regla: Regla) -> impl IntoView {
    let total = analisis.rev.de(regla).count();
    let limite = RwSignal::new(DE_A_POCO);
    let a = analisis.clone();
    let filas = move || {
        a.rev
            .de(regla)
            .take(limite.get())
            .map(|h| {
                view! {
                    <tr>
                        <td class="donde">
                            <span class="mono">{format!("{}\u{a0}·\u{a0}{}", h.hoja.nombre(), h.renglon)}</span>
                            <span class="ref">{h.referencia.replacen(' ', "\u{a0}", 1)}</span>
                        </td>
                        <td class="campo">{h.campo}</td>
                        <td class="que">{h.que.clone()}</td>
                        <td class="como">{h.como.clone()}</td>
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <details class="tipo">
            <summary>
                <span class="tipo-nombre">
                    <b>{regla.titulo()}</b>
                    <span class="sub">{regla.por_que()}</span>
                </span>
                <span class="chip r">{miles(total as i64)}</span>
                <svg class="flecha" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
            </summary>
            <table class="tabla-errores">
                <thead><tr><th>"Hoja · renglón"</th><th>"Campo"</th><th>"Qué pasó"</th><th>"Cómo corregirlo"</th></tr></thead>
                <tbody>{filas}</tbody>
            </table>
            {move || (limite.get() < total).then(|| {
                let faltan = total - limite.get();
                view! {
                    <button class="boton ver-mas" on:click=move |_| limite.update(|l| *l += 50)>
                        {format!("Ver {} más", miles(faltan.min(50) as i64))}
                        {(faltan > 50).then(|| format!(" (quedan {})", miles(faltan as i64)))}
                    </button>
                }
            })}
        </details>
    }
}

#[component]
pub fn Revisar() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let errores = move || {
        let a = ctx.analisis.get();
        let reglas: Vec<Regla> = Regla::TODAS.into_iter().filter(|r| a.rev.de(*r).next().is_some()).collect();
        if reglas.is_empty() {
            return view! {
                <section class="panel">
                    <header><h2>"Errores de captura"</h2><span>"0"</span></header>
                    <p class="vacio">"Todo en orden: no hay claves mal escritas, unidades sin alta, duplicados, cantidades raras, fechas imposibles ni lotes caducados contados como existencia."</p>
                </section>
            }
            .into_any();
        }
        let n = reglas.len();
        view! {
            <section class="panel">
                <header>
                    <h2>"Errores de captura"</h2>
                    <span>{format!("{} · {}", plural(a.rev.hallazgos.len(), "detalle", "detalles"), plural(n, "tipo", "tipos"))}</span>
                </header>
                <div class="tipos-enc" aria-hidden="true"><span>"Tipo de error"</span><span>"Renglones"</span></div>
                {reglas.into_iter().map(|r| view! { <Tipo analisis=a.clone() regla=r /> }).collect_view()}
            </section>
        }
        .into_any()
    };
    view! {
        <section class="pantalla" aria-label="Revisar captura">
            <Encabezado />
            <div class="grid-revisar">
                <Datos />
                {errores}
            </div>
        </section>
    }
}
