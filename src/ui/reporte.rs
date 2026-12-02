//! Pantalla 3 · Reporte: elegir día, semana o mes y descargar el Excel formateado, hecho en el aparato.

use super::revisar::ms_texto;
use super::{navegador, Ctx, Origen};
use crate::motor::abasto::{calcular, rango_texto, ultima_fecha, Alerta, Periodo, Semaforo};
use crate::motor::escribir;
use crate::motor::fecha::Fecha;
use crate::motor::texto::{miles, plural};
use leptos::prelude::*;

#[derive(Clone, PartialEq)]
enum Hecho {
    Nada,
    Listo(String, f64, usize),
    Fallo(String),
}

fn titular(p: Periodo, rango: Option<(Fecha, Fecha)>) -> String {
    let r = rango.map(rango_texto).unwrap_or_default();
    let r = match r.strip_prefix("Del ") {
        Some(resto) => format!("del {resto}"),
        None => r,
    };
    // Cada fecha en un solo renglón: solo se puede partir alrededor de «al».
    let r = r.replace(' ', "\u{a0}").replace("\u{a0}al\u{a0}", " al ").replacen("del\u{a0}", "del ", 1);
    match p {
        Periodo::Dia => format!("Reporte del día: {r}."),
        Periodo::Semana => format!("Reporte de la semana: {r}."),
        Periodo::Mes => format!("Reporte del mes: {r}."),
    }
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

    let tabla = move || {
        let t = tablero.get();
        let a = ctx.analisis.get();
        let en_periodo = |f: Option<Fecha>| match (f, t.rango) {
            (Some(f), Some((x, y))) => f >= x && f <= y,
            _ => true,
        };
        let errores = a.rev.hallazgos.iter().filter(|h| en_periodo(h.fecha)).count();
        let cerca = t.alertas(Alerta::Dias30).count() + t.alertas(Alerta::Dias90).count();
        let recetas = if t.total.total() == 0 { "Sin recetas en el periodo".to_string() } else { format!("{:.1} % de recetas surtidas completas", t.total.pct() * 100.0) };
        let filas = [
            ("Resumen", recetas, plural(t.total.total(), "receta", "recetas")),
            ("Faltantes", format!("{} en rojo · {} en ámbar", t.cuenta(Semaforo::Rojo), t.cuenta(Semaforo::Ambar)), plural(t.claves.len(), "clave", "claves")),
            ("Caducidades", format!("{} a 90 días o menos", plural(cerca, "lote", "lotes")), plural(t.lotes.len(), "lote", "lotes")),
            ("Recetas por unidad", "Completas, parciales y negadas".to_string(), plural(t.por_unidad.len(), "unidad", "unidades")),
            ("Errores de captura", "Qué pasó y cómo corregirlo".to_string(), plural(errores, "renglón", "renglones")),
        ];
        filas
            .into_iter()
            .map(|(hoja, que, cuanto)| {
                view! {
                    <tr>
                        <td><span class="hoja">{hoja}</span><span class="desc">{que}</span></td>
                        <td class="pend">{cuanto}</td>
                    </tr>
                }
            })
            .collect_view()
    };

    view! {
        <section class="pantalla pantalla-reporte" aria-label="Reporte">
            <div class="encabezado">
                <h1 class="titular">{move || titular(periodo.get(), tablero.get().rango)}</h1>
                <p class="bajada">"El Excel se arma aquí mismo y se descarga a tu aparato, con cinco hojas listas para imprimir."</p>
            </div>
            <div class="segmentos periodo" role="radiogroup" aria-label="Periodo">
                {opcion(Periodo::Dia)}
                {opcion(Periodo::Semana)}
                {opcion(Periodo::Mes)}
            </div>
            <section class="panel">
                <header><h2>"Lo que trae el Excel"</h2><span>{move || format!("5 hojas · {} renglones revisados", miles(ctx.analisis.get().rev.renglones as i64))}</span></header>
                <table class="tabla-reporte">
                    <thead><tr><th>"Hoja"</th><th>"Cuánto"</th></tr></thead>
                    <tbody>{tabla}</tbody>
                </table>
                <div class="panel-cuerpo">
                    <button class="boton primario ancho" on:click=generar>"Descargar reporte (.xlsx)"</button>
                    <div role="status" aria-live="polite">
                        {move || match hecho.get() {
                            Hecho::Nada => ().into_any(),
                            Hecho::Listo(n, ms, peso) => view! {
                                <p class="listo">
                                    <b>"Listo: "</b><span class="mono">{n}</span>
                                    <span class="sub">{format!(" · hecho en {} en este aparato · {} KB", ms_texto(ms), miles((peso as i64 + 512) / 1024))}</span>
                                </p>
                            }.into_any(),
                            Hecho::Fallo(m) => view! { <p class="aviso-error">{m}</p> }.into_any(),
                        }}
                    </div>
                </div>
            </section>
            <p class="sub nota-final">"El periodo termina en el último día con movimientos del archivo. Las existencias y caducidades son las de hoy."</p>
        </section>
    }
}
