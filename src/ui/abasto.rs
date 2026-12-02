//! Pantalla 2 · Abasto: recetas surtidas completas (el corazón), lo pendiente por surtir por clave
//! con su semáforo y los lotes por caducar.

use super::revisar::ms_texto;
use super::Ctx;
use crate::motor::abasto::{Alerta, ClaveAbasto, LoteAlerta, Semaforo, Surtimiento, Tablero, CRITICO_RECETAS, META_RECETAS};
use crate::motor::texto::{miles, plural};
use leptos::prelude::*;

/// Clase corta de color con significado: r, a, v.
fn c(s: Semaforo) -> &'static str {
    match s {
        Semaforo::Rojo => "r",
        Semaforo::Ambar => "a",
        Semaforo::Verde => "v",
    }
}

fn pct(x: f64) -> String {
    // Espacio duro: el «%» nunca se queda solo en otro renglón.
    format!("{:.1}\u{a0}%", x * 100.0)
}

/// «0» se lee mejor como raya en una tabla de pendientes.
fn o_raya(n: i64) -> String {
    if n == 0 {
        "—".into()
    } else {
        miles(n)
    }
}

/// La descripción hasta la primera coma: «Insulina humana NPH 100 UI/ml».
fn corta(d: &str) -> &str {
    d.split(',').next().unwrap_or(d).trim()
}

fn nombre_nivel(n: u8) -> &'static str {
    match n {
        1 => "1.er nivel",
        2 => "2.º nivel",
        _ => "",
    }
}

fn encabezado(t: &Tablero) -> AnyView {
    let s = &t.total;
    if s.total() == 0 {
        return view! {
            <div class="encabezado">
                <h1 class="titular">"Sin recetas para medir el surtimiento."</h1>
                <p class="bajada">"Carga la hoja Recetas (folio, unidad médica, clave, piezas recetadas y surtidas) para ver el porcentaje de recetas surtidas completas."</p>
            </div>
        }
        .into_any();
    }
    let p = s.pct();
    let dif = (p - META_RECETAS) * 100.0;
    let cola = if dif <= -0.05 {
        format!(": {:.1} puntos debajo de la meta.", -dif)
    } else if dif >= 0.05 {
        format!(": {:.1} puntos arriba de la meta.", dif)
    } else {
        ": justo en la meta.".to_string()
    };
    let mut bajada = Vec::new();
    if t.por_nivel.len() == 2 {
        let peor = if t.por_nivel[0].pct() <= t.por_nivel[1].pct() { &t.por_nivel[0] } else { &t.por_nivel[1] };
        if peor.pct() < META_RECETAS {
            bajada.push(format!("El {} arrastra el indicador ({}).", nombre_nivel(peor.nivel), pct(peor.pct())));
        }
    }
    let rojas = t.cuenta(Semaforo::Rojo);
    match &t.peor_clave {
        Some((clave, d, n)) => {
            let quien = if d.is_empty() { clave.as_str() } else { corta(d) };
            let mut f = format!("{quien} es la clave que más recetas deja incompletas ({n})");
            if rojas > 0 {
                f.push_str(&format!(", y {} no alcanza{} a cubrir lo pedido.", plural(rojas, "clave", "claves"), if rojas == 1 { "" } else { "n" }));
            } else {
                f.push('.');
            }
            bajada.push(f);
        }
        None if rojas > 0 => bajada.push(format!("{} no alcanza{} a cubrir lo pedido.", plural(rojas, "clave", "claves"), if rojas == 1 { "" } else { "n" })),
        None => {}
    }
    view! {
        <div class="encabezado">
            <h1 class="titular">"Se surtieron completas " <em class=c(s.semaforo())>{pct(p)}</em> " de las recetas" {cola}</h1>
            <p class="bajada">{bajada.join(" ")}</p>
        </div>
    }
    .into_any()
}

fn kpis(t: &Tablero, por_corregir: usize, renglones: usize, ms: f64) -> impl IntoView {
    let s = &t.total;
    let dif = (s.pct() - META_RECETAS) * 100.0;
    let sem = s.semaforo();
    let lotes30 = t.alertas(Alerta::Dias30).count();
    view! {
        <section class="kpis">
            <div class="kpi">
                <small>"Recetas surtidas completas"</small>
                <strong class=c(sem)>{if s.total() == 0 { "—".to_string() } else { pct(s.pct()) }}</strong>
                <p class="d">
                    {format!("Meta {:.0} % · ", META_RECETAS * 100.0)}
                    <em class=c(sem)>{if s.total() == 0 { "sin recetas".to_string() } else { format!("{}{:.1} pts", if dif < 0.0 { "−" } else { "+" }, dif.abs()) }}</em>
                </p>
            </div>
            <div class="kpi">
                <small>"Claves que no alcanzan"</small>
                <strong class:r={t.cuenta(Semaforo::Rojo) > 0}>{t.cuenta(Semaforo::Rojo)}</strong>
                <p class="d">{format!("{} bajo el mínimo · {} con abasto", t.cuenta(Semaforo::Ambar), t.cuenta(Semaforo::Verde))}</p>
            </div>
            <div class="kpi">
                <small>"Lotes que caducan en ≤\u{a0}30 días"</small>
                <strong>{lotes30}</strong>
                <p class="d">"Surtir primero o gestionar canje"</p>
            </div>
            <div class="kpi">
                <small>"Renglones por corregir"</small>
                <strong class:r={por_corregir > 0}>{miles(por_corregir as i64)}</strong>
                <p class="d">{format!("de {} revisados en {}", miles(renglones as i64), ms_texto(ms))}</p>
            </div>
        </section>
    }
}

fn fila_unidad(s: &Surtimiento, con_nivel: bool) -> impl IntoView {
    let sem = c(s.semaforo());
    view! {
        <div class="u" title=format!("{} recetas · {} completas · {} parciales · {} negadas", s.total(), s.completas, s.parciales, s.negadas)>
            <span class="nom">{s.nombre.clone()}{con_nivel.then(|| view! { <small>{nombre_nivel(s.nivel)}</small> })}</span>
            <span class=format!("p {sem}")>{pct(s.pct())}</span>
            <div class=format!("pista {sem}")>
                <i style:width=format!("{:.2}%", s.pct() * 100.0)></i>
                <span class="m" style:left=format!("{:.0}%", META_RECETAS * 100.0)></span>
            </div>
        </div>
    }
}

fn unidades(t: &Tablero) -> AnyView {
    if t.total.total() == 0 {
        return ().into_any();
    }
    view! {
        <section class="panel">
            <header><h2>"Recetas surtidas completas"</h2><span>{format!("meta {:.0} %", META_RECETAS * 100.0)}</span></header>
            <div class="unidades">
                <p class="grupo-u">"Por nivel de atención"</p>
                {t.por_nivel.iter().map(|n| fila_unidad(n, false)).collect_view()}
                <p class="grupo-u">"Por unidad médica · de la que peor surte a la que mejor"</p>
                {t.por_unidad.iter().map(|u| fila_unidad(u, true)).collect_view()}
            </div>
            <div class="ley">
                <span><i></i>{format!("Meta de referencia {:.0} %", META_RECETAS * 100.0)}</span>
                <span>{format!("Crítico ≤ {:.1} %", CRITICO_RECETAS * 100.0)}</span>
                <span>{format!("{} parciales · {} negadas", miles(t.total.parciales as i64), miles(t.total.negadas as i64))}</span>
            </div>
        </section>
    }
    .into_any()
}

fn fila_clave(k: &ClaveAbasto) -> impl IntoView {
    let s = c(k.semaforo);
    let estado = match k.semaforo {
        Semaforo::Rojo => "No alcanza",
        Semaforo::Ambar => "Bajo mínimo",
        Semaforo::Verde => "Con abasto",
    };
    view! {
        <tr>
            <td>
                <span class="clave">{k.clave.clone()}</span>
                <span class="desc">{k.descripcion.clone()}</span>
                <span class="movil">{format!("Pedido {} · Exist. {} · Resurtir {}", miles(k.pedido), miles(k.existencia), o_raya(k.sugerido))}</span>
            </td>
            <td class="x">{miles(k.pedido)}</td>
            <td class="x">{miles(k.existencia)}</td>
            <td class=format!("pend {s}")>{o_raya(k.pendiente)}</td>
            <td class="x">{o_raya(k.sugerido)}</td>
            <td class="x"><span class=format!("chip {s}")>{estado}</span></td>
        </tr>
    }
}

fn pendientes(t: &Tablero) -> AnyView {
    if t.claves.is_empty() {
        return view! {
            <section class="panel">
                <header><h2>"Pendiente por surtir"</h2></header>
                <p class="vacio">"Carga las hojas Pedidos e Inventario para ver qué falta surtir por clave."</p>
            </section>
        }
        .into_any();
    }
    let verdes = RwSignal::new(false);
    let alerta = t.claves.iter().filter(|k| k.semaforo != Semaforo::Verde).count();
    let urgentes: Vec<_> = t.claves.iter().filter(|k| k.semaforo != Semaforo::Verde).map(fila_clave).collect();
    let en_verde: Vec<ClaveAbasto> = t.claves.iter().filter(|k| k.semaforo == Semaforo::Verde).cloned().collect();
    let v = en_verde.len();
    view! {
        <section class="panel">
            <header><h2>"Pendiente por surtir"</h2><span>{format!("{alerta} de {} claves con alerta", t.claves.len())}</span></header>
            <table class="tabla-claves">
                <thead><tr><th>"Clave"</th><th class="x">"Pedido"</th><th class="x">"Existencia"</th><th>"Pendiente"</th><th class="x">"Resurtir"</th><th class="x">"Estado"</th></tr></thead>
                <tbody>{urgentes}</tbody>
                <Show when=move || verdes.get()>
                    <tbody>{en_verde.iter().map(fila_clave).collect_view()}</tbody>
                </Show>
            </table>
            <p class="pie-panel">
                <span>"Existencia útil: sin lotes caducados. «Resurtir» cubre lo pedido y deja el mínimo."</span>
                {(v > 0).then(|| view! {
                    <button class="enlace" aria-expanded=move || verdes.get().to_string() on:click=move |_| verdes.update(|x| *x = !*x)>
                        {move || if verdes.get() { "Ocultar las claves con abasto".to_string() } else { format!("Ver las {v} claves con abasto") }}
                    </button>
                })}
            </p>
        </section>
    }
    .into_any()
}

fn chip_alerta(a: Alerta) -> (&'static str, &'static str) {
    match a {
        Alerta::Dias30 => ("r", "≤ 30 días"),
        Alerta::Dias90 => ("a", "≤ 90 días"),
        Alerta::NoSeRecibe => ("a", "No se recibe"),
        Alerta::Canje => ("n", "Carta de canje"),
    }
}

fn fila_lote(l: &LoteAlerta) -> impl IntoView {
    let (cl, txt) = chip_alerta(l.alerta);
    let cuando = if l.dias == 0 { "hoy".to_string() } else { format!("en {}", plural(l.dias as usize, "día", "días")) };
    view! {
        <tr>
            <td><span class="clave">{l.lote.clone()}</span><span class="movil">{format!("{} · {}", l.caducidad.larga(), cuando)}</span></td>
            <td class="izq"><span class="clave">{l.clave.clone()}</span><span class="desc">{corta(&l.descripcion).to_string()}</span></td>
            <td class="x">{l.caducidad.larga()}<span class="desc sub">{cuando}</span></td>
            <td class="pend">{miles(l.piezas)}</td>
            <td class="x"><span class=format!("chip {cl}")>{txt}</span></td>
        </tr>
    }
}

fn caducidades(t: &Tablero) -> AnyView {
    if t.lotes.is_empty() {
        return view! {
            <section class="panel">
                <header><h2>"Caducidades"</h2></header>
                <p class="vacio">"Nada por caducar en los próximos 12 meses. Si cargas tu inventario con lote y caducidad, aquí aparecen los lotes a vigilar."</p>
            </section>
        }
        .into_any();
    }
    let cuenta: Vec<(Alerta, usize)> = Alerta::TODAS.into_iter().map(|a| (a, t.alertas(a).count())).collect();
    let inicial = cuenta.iter().find(|(_, n)| *n > 0).map(|(a, _)| *a).unwrap_or(Alerta::Dias30);
    let elegida = RwSignal::new(inicial);
    let lotes = t.lotes.clone();
    let filas = move || {
        let a = elegida.get();
        let v: Vec<_> = lotes.iter().filter(|l| l.alerta == a).map(fila_lote).collect();
        if v.is_empty() {
            view! { <tr><td colspan="5" class="vacio-celda">"Ningún lote en este caso."</td></tr> }.into_any()
        } else {
            v.into_any()
        }
    };
    view! {
        <section class="panel">
            <header><h2>"Caducidades"</h2><span>"Recepción: regla de referencia INSABI/UNOPS 2021"</span></header>
            <div class="panel-cuerpo">
                <div class="segmentos" role="radiogroup" aria-label="Qué lotes ver">
                    {cuenta.into_iter().map(|(a, n)| view! {
                        <button class="segmento" role="radio" aria-checked=move || (elegida.get() == a).to_string() on:click=move |_| elegida.set(a)>
                            {a.corto()}<b>{n}</b>
                        </button>
                    }).collect_view()}
                </div>
                <p class="sub consejo">{move || format!("{} · {}", elegida.get().titulo(), elegida.get().consejo())}</p>
            </div>
            <table class="tabla-lotes">
                <thead><tr><th>"Lote"</th><th class="izq">"Clave"</th><th class="x">"Caduca"</th><th>"Piezas"</th><th class="x">"Regla"</th></tr></thead>
                <tbody>{filas}</tbody>
            </table>
        </section>
    }
    .into_any()
}

#[component]
pub fn Abasto() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        let a = ctx.analisis.get();
        let t = &a.tablero;
        let fuera = a.rev.renglones_con_error;
        view! {
            <section class="pantalla" aria-label="Abasto">
                {encabezado(t)}
                {kpis(t, fuera, a.rev.renglones, a.ms)}
                <div class="grid">
                    {unidades(t)}
                    {pendientes(t)}
                </div>
                {caducidades(t)}
                {(fuera > 0).then(|| view! {
                    <p class="sub nota-final">{format!(
                        "No cuento {} con errores de captura hasta que se corrijan (pestaña Revisar captura).",
                        plural(fuera, "renglón", "renglones")
                    )}</p>
                })}
            </section>
        }
    }
}
