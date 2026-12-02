//! Pantalla 1 · Revisar captura: qué está mal capturado, renglón por renglón, con cómo corregirlo.

use super::{navegador, Analisis, Ctx, Estado, Origen};
use crate::motor::datos::Hoja;
use crate::motor::escribir;
use crate::motor::reglas::Regla;
use crate::motor::texto::{miles, plural};
use leptos::prelude::*;
use std::sync::Arc;

/// Cuántos renglones se muestran de cada grupo antes de «Ver más».
const DE_A_POCO: usize = 20;

pub fn ms_texto(ms: f64) -> String {
    if ms < 1.0 {
        "menos de 1 ms".into()
    } else {
        format!("{} ms", miles(ms.round() as i64))
    }
}

#[component]
fn Heroe() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        if let Estado::Cargando(msg) = ctx.estado.get() {
            return view! {
                <div class="heroe cargando" role="status" aria-live="polite">
                    <p class="heroe-linea">{msg}</p>
                    <div class="barra-espera"><span></span></div>
                    <p class="heroe-sub">"Todo se revisa aquí mismo, en tu aparato."</p>
                </div>
            }
            .into_any();
        }
        let a = ctx.analisis.get();
        let malos = a.rev.renglones_con_error;
        view! {
            <div class="heroe" role="status" aria-live="polite">
                <p class="heroe-linea">
                    <b class="cifra">{miles(a.rev.renglones as i64)}</b>
                    " renglones revisados "
                    <span class="junto">"en "<b class="cifra">{ms_texto(a.ms)}</b></span>
                </p>
                <p class="heroe-sub">
                    {if malos == 0 {
                        view! { <span class="ok">"Nada por corregir"</span> }.into_any()
                    } else {
                        view! { <span class="por-corregir"><b>{miles(malos as i64)}</b>" por corregir"</span> }.into_any()
                    }}
                    " · antes de que salgan en una remisión"
                </p>
            </div>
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
        <div class="tarjeta datos">
            {move || match ctx.estado.get() {
                Estado::Error(que, como) => view! {
                    <div class="aviso-error" role="alert">
                        <p class="que">{que}</p>
                        <p class="como">{como}</p>
                        <p class="chica">"Sigues viendo los datos que ya tenías cargados."</p>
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
            </div>
            <div class="acciones-texto">
                {move || {
                    let o = ctx.analisis.get().origen.clone();
                    let grande = (o != Origen::Grande).then(|| view! {
                        <button class="enlace" on:click=move |_| ctx.usar_ejemplo(true) disabled=ocupado>
                            "Probar con un archivo grande (10,000 renglones)"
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
    }
}

fn fuente(a: &Arc<Analisis>) -> impl IntoView {
    let mut partes = Vec::new();
    if a.hojas.contains(&Hoja::Pedidos) {
        partes.push(plural(a.pedidos, "renglón de pedidos", "renglones de pedidos"));
    }
    if a.hojas.contains(&Hoja::Inventario) {
        partes.push(plural(a.lotes, "lote", "lotes"));
    }
    if a.hojas.contains(&Hoja::Recetas) {
        partes.push(plural(a.recetas, "renglón de recetas", "renglones de recetas"));
    }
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
    view! {
        <div class="fuente">
            <p class="etiqueta">{if propio { "Revisando tu archivo" } else { "Revisando" }}</p>
            <p class="fuente-nombre">{a.origen.texto()}</p>
            <p class="chica">{partes.join(" · ")}</p>
            {(!faltan.is_empty()).then(|| view! { <ul class="faltan">{faltan}</ul> })}
            {propio.then(|| view! {
                <p class="chica nota">
                    "Como tu archivo no trae catálogo, tomo como dadas de alta las unidades que aparecen 3 veces o más y, como claves del catálogo, las de tu inventario."
                </p>
            })}
            {(!propio).then(|| view! {
                <p class="chica nota">"Unidades médicas inventadas; claves con el formato del Compendio Nacional (catálogo de ejemplo)."</p>
            })}
        </div>
    }
}

#[component]
fn Grupo(analisis: Arc<Analisis>, regla: Regla) -> impl IntoView {
    let total = analisis.rev.de(regla).count();
    let limite = RwSignal::new(DE_A_POCO);
    let a = analisis.clone();
    let lista = move || {
        a.rev
            .de(regla)
            .take(limite.get())
            .map(|h| {
                view! {
                    <li class="hallazgo">
                        <p class="donde">{format!("{} · renglón {} · {}", h.hoja.nombre(), h.renglon, h.referencia)}</p>
                        <p class="que">{h.que.clone()}</p>
                        <p class="como">{h.como.clone()}</p>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <details class="tarjeta grupo">
            <summary>
                <span class="grupo-titulo">{regla.titulo()}</span>
                <span class="cuenta">{miles(total as i64)}</span>
                <svg class="flecha" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
            </summary>
            <p class="por-que">{regla.por_que()}</p>
            <ul class="hallazgos">{lista}</ul>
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
    let grupos = move || {
        let a = ctx.analisis.get();
        let reglas: Vec<Regla> = Regla::TODAS.into_iter().filter(|r| a.rev.de(*r).next().is_some()).collect();
        if reglas.is_empty() {
            return view! {
                <div class="tarjeta vacio">
                    <p class="vacio-titulo">"Todo en orden"</p>
                    <p>"No encontré claves mal escritas, unidades sin alta, duplicados, cantidades raras, fechas imposibles ni lotes caducados contados como existencia."</p>
                </div>
            }
            .into_any();
        }
        let cuantos = a.rev.hallazgos.len();
        view! {
            <h2 class="seccion">{format!("Qué corregir · {}", plural(cuantos, "detalle", "detalles"))}</h2>
            <p class="chica seccion-nota">"Toca un grupo para ver cada renglón, qué pasó y cómo dejarlo bien."</p>
            {reglas.into_iter().map(|r| view! { <Grupo analisis=a.clone() regla=r /> }).collect_view()}
        }
        .into_any()
    };
    view! {
        <section class="pantalla" aria-labelledby="t-revisar">
            <h1 id="t-revisar" class="oculto-visual">"Revisar captura"</h1>
            <Heroe />
            <Datos />
            {grupos}
        </section>
    }
}
