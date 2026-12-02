//! Pantalla 3 · Reporte: elegir día, semana o mes y descargar el Excel formateado, hecho en el aparato.

use super::revisar::ms_texto;
use super::{navegador, Ctx, Origen};
use crate::motor::abasto::{calcular, rango_texto, ultima_fecha, Alerta, Periodo, Semaforo};
use crate::motor::escribir;
use crate::motor::texto::{miles, plural, porcentaje};
use leptos::prelude::*;

#[derive(Clone, PartialEq)]
enum Hecho {
    Nada,
    Listo(String, f64, usize),
    Fallo(String),
}

#[component]
pub fn Reporte() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let periodo = RwSignal::new(Periodo::Semana);
    let hecho = RwSignal::new(Hecho::Nada);
    // El tablero del periodo elegido (se recalcula al cambiar de periodo o de datos).
    let tablero = Memo::new(move |_| {
        let a = ctx.analisis.get();
        let rango = periodo.get().rango(ultima_fecha(&a.rev));
        calcular(&a.rev, Some(rango))
    });

    let generar = move |_| {
        let a = ctx.analisis.get_untracked();
        let p = periodo.get_untracked();
        let t0 = navegador::ahora_ms();
        let t = tablero.get_untracked();
        let origen = match &a.origen {
            Origen::Archivo(n) => format!("Archivo: {n}"),
            _ => "Demostración con datos de ejemplo (ficticios)".into(),
        };
        let nombre = format!("reporte-abasto-{}-{}.xlsx", p.archivo(), a.rev.hoy.iso());
        match escribir::reporte(&a.rev, &t, p, &origen) {
            Ok(b) => {
                let ms = navegador::ahora_ms() - t0;
                let peso = b.len();
                match navegador::descargar(&nombre, navegador::MIME_XLSX, &b) {
                    Ok(()) => hecho.set(Hecho::Listo(nombre, ms, peso)),
                    Err(_) => hecho.set(Hecho::Fallo("El navegador no dejó descargar el archivo. Ábrelo en Chrome o Safari e inténtalo de nuevo.".into())),
                }
            }
            Err(_) => hecho.set(Hecho::Fallo("No se pudo armar el Excel. Vuelve a intentarlo; si sigue, recarga la página.".into())),
        }
    };

    let opcion = move |p: Periodo| {
        view! {
            <button
                class="segmento"
                role="radio"
                aria-checked=move || (periodo.get() == p).to_string()
                on:click=move |_| {
                    periodo.set(p);
                    hecho.set(Hecho::Nada);
                }
            >
                {p.nombre()}
            </button>
        }
    };

    let contenido = move || {
        let t = tablero.get();
        let a = ctx.analisis.get();
        let rango = t.rango.map(rango_texto).unwrap_or_default();
        let en_periodo = |f: Option<crate::motor::fecha::Fecha>| match (f, t.rango) {
            (Some(f), Some((x, y))) => f >= x && f <= y,
            _ => true,
        };
        let errores = a.rev.hallazgos.iter().filter(|h| en_periodo(h.fecha)).count();
        let lotes_cerca = t.alertas(Alerta::Dias30).count() + t.alertas(Alerta::Dias90).count();
        let receta = if t.total.total() == 0 {
            "Sin recetas en este periodo".to_string()
        } else {
            format!("{} de recetas surtidas completas ({})", porcentaje(t.total.pct()), plural(t.total.total(), "receta", "recetas"))
        };
        view! {
            <p class="rango">{rango}</p>
            <ul class="contenido-reporte">
                <li><b>"Resumen"</b><span>{receta}</span></li>
                <li><b>"Faltantes"</b><span>{format!("{} en rojo y {} en ámbar, de {}", t.cuenta(Semaforo::Rojo), t.cuenta(Semaforo::Ambar), plural(t.claves.len(), "clave", "claves"))}</span></li>
                <li><b>"Caducidades"</b><span>{format!("{} a 90 días o menos · {} en total con alerta", plural(lotes_cerca, "lote", "lotes"), miles(t.lotes.len() as i64))}</span></li>
                <li><b>"Recetas por unidad"</b><span>{plural(t.por_unidad.len(), "unidad médica", "unidades médicas")}</span></li>
                <li><b>"Errores de captura"</b><span>{plural(errores, "renglón por corregir", "renglones por corregir")}</span></li>
            </ul>
        }
    };

    view! {
        <section class="pantalla pantalla-reporte" aria-labelledby="t-reporte">
            <div class="tarjeta">
                <h1 id="t-reporte" class="titulo-tarjeta">"Reporte en Excel"</h1>
                <p class="chica">"Elige el periodo. El reporte se arma aquí mismo y se descarga a tu aparato."</p>
                <div class="segmentos" role="radiogroup" aria-label="Periodo">
                    {opcion(Periodo::Dia)}
                    {opcion(Periodo::Semana)}
                    {opcion(Periodo::Mes)}
                </div>
                {contenido}
                <button class="boton primario grande" on:click=generar>"Descargar reporte (.xlsx)"</button>
                <div role="status" aria-live="polite">
                    {move || match hecho.get() {
                        Hecho::Nada => ().into_any(),
                        Hecho::Listo(n, ms, peso) => view! {
                            <p class="listo">
                                <b>"Listo: "</b>{n}<br />
                                <span class="chica">{format!("Hecho en {} en este aparato · {} KB", ms_texto(ms), miles((peso as i64 + 512) / 1024))}</span>
                            </p>
                        }.into_any(),
                        Hecho::Fallo(m) => view! { <p class="aviso-error">{m}</p> }.into_any(),
                    }}
                </div>
            </div>
            <p class="chica nota-final">"El periodo termina en el último día con movimientos del archivo. Las existencias y caducidades son las de hoy."</p>
        </section>
    }
}
