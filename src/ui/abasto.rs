//! Pantalla 2 · Abasto: recetas surtidas completas (el corazón), lo pendiente por surtir por clave
//! con su semáforo y los lotes por caducar.

use super::Ctx;
use crate::motor::abasto::{Alerta, ClaveAbasto, LoteAlerta, Semaforo, Surtimiento, Tablero, CRITICO_RECETAS, META_RECETAS};
use crate::motor::texto::{miles, plural, porcentaje};
use leptos::prelude::*;

fn ancho(parte: usize, total: usize) -> String {
    if total == 0 {
        "0%".into()
    } else {
        format!("{:.2}%", parte as f64 * 100.0 / total as f64)
    }
}

/// Barra completas · parciales · negadas.
fn barra(s: &Surtimiento) -> impl IntoView {
    let t = s.total();
    view! {
        <div class="apilada" role="img" aria-label=format!("{} completas, {} parciales, {} negadas", s.completas, s.parciales, s.negadas)>
            <span class="completas" style:width=ancho(s.completas, t)></span>
            <span class="parciales" style:width=ancho(s.parciales, t)></span>
            <span class="negadas" style:width=ancho(s.negadas, t)></span>
        </div>
    }
}

fn indicador(t: &Tablero) -> impl IntoView {
    let s = &t.total;
    if s.total() == 0 {
        return view! {
            <div class="tarjeta vacio">
                <p class="vacio-titulo">"Sin recetas para medir"</p>
                <p>"Carga la hoja Recetas (folio de receta, unidad médica, clave, piezas recetadas y surtidas) para ver el porcentaje de recetas surtidas completas."</p>
            </div>
        }
        .into_any();
    }
    let sem = s.semaforo();
    let estado = match sem {
        Semaforo::Verde => "En la meta",
        Semaforo::Ambar => "Debajo de la meta",
        Semaforo::Rojo => "Crítico",
    };
    let pista = t.peor_clave.clone().map(|(c, d, n)| {
        view! {
            <p class="pista">
                "Lo que más baja el indicador: " <b>{d}</b> " (" {c} "), con " {plural(n, "receta", "recetas")} " sin surtir completas."
            </p>
        }
    });
    view! {
        <div class=format!("tarjeta indicador borde-{}", sem.css())>
            <p class="etiqueta">"Recetas surtidas completas"</p>
            <p class="enorme">{porcentaje(s.pct())}<span class=format!("sello {}", sem.css())>{estado}</span></p>
            {barra(s)}
            <ul class="leyenda">
                <li><i class="punto completas"></i><b>{miles(s.completas as i64)}</b>" completas"</li>
                <li><i class="punto parciales"></i><b>{miles(s.parciales as i64)}</b>" parciales"</li>
                <li><i class="punto negadas"></i><b>{miles(s.negadas as i64)}</b>" negadas"</li>
            </ul>
            <p class="chica">{format!(
                "De {} recetas. Meta de referencia: {:.0} % de recetas surtidas completas · crítico: {:.1} % o menos.",
                miles(s.total() as i64), META_RECETAS * 100.0, CRITICO_RECETAS * 100.0
            )}</p>
            {pista}
        </div>
    }
    .into_any()
}

fn fila_surtimiento(s: &Surtimiento, mostrar_nivel: bool) -> impl IntoView {
    let sem = s.semaforo();
    let nivel = match s.nivel {
        1 => "1.er nivel",
        2 => "2.º nivel",
        _ => "",
    };
    view! {
        <li class="fila-surt">
            <div class="fila-surt-arriba">
                <span class="fila-nombre">{s.nombre.clone()}</span>
                <span class=format!("pct {}", sem.css())>{porcentaje(s.pct())}</span>
            </div>
            {barra(s)}
            <p class="chica">
                {(mostrar_nivel && !nivel.is_empty()).then(|| format!("{nivel} · "))}
                {format!("{} recetas · {} parciales · {} negadas", miles(s.total() as i64), miles(s.parciales as i64), miles(s.negadas as i64))}
            </p>
        </li>
    }
}

fn recetas_detalle(t: &Tablero) -> impl IntoView {
    if t.total.total() == 0 {
        return ().into_any();
    }
    view! {
        <div class="tarjeta">
            <h2>"Por nivel de atención"</h2>
            <ul class="lista-surt">{t.por_nivel.iter().map(|n| fila_surtimiento(n, false)).collect_view()}</ul>
        </div>
        <div class="tarjeta">
            <h2>"Por unidad médica"</h2>
            <p class="chica">"De la que peor surte a la que mejor."</p>
            <ul class="lista-surt">{t.por_unidad.iter().map(|u| fila_surtimiento(u, true)).collect_view()}</ul>
        </div>
    }
    .into_any()
}

fn fila_clave(c: &ClaveAbasto) -> impl IntoView {
    let s = c.semaforo;
    view! {
        <li class="fila-clave">
            <i class=format!("punto {}", s.css()) aria-label=s.nombre()></i>
            <div class="fila-clave-nombre">
                <p class="clave">{c.clave.clone()}</p>
                <p class="desc">{c.descripcion.clone()}</p>
            </div>
            <dl class="numeros">
                <div><dt>"Pedido"</dt><dd>{miles(c.pedido)}</dd></div>
                <div><dt>"Existencia"</dt><dd>{miles(c.existencia)}</dd></div>
                <div><dt>"Pendiente"</dt><dd class:fuerte={c.pendiente > 0}>{miles(c.pendiente)}</dd></div>
                <div><dt>"Resurtir"</dt><dd class:fuerte={c.sugerido > 0}>{miles(c.sugerido)}</dd></div>
            </dl>
        </li>
    }
}

fn faltantes(t: &Tablero) -> impl IntoView {
    if t.claves.is_empty() {
        return view! {
            <div class="tarjeta vacio">
                <p class="vacio-titulo">"Sin pedidos ni inventario"</p>
                <p>"Carga las hojas Pedidos e Inventario para ver qué falta surtir por clave."</p>
            </div>
        }
        .into_any();
    }
    let verdes = RwSignal::new(false);
    let (r, a, v) = (t.cuenta(Semaforo::Rojo), t.cuenta(Semaforo::Ambar), t.cuenta(Semaforo::Verde));
    let urgentes: Vec<_> = t.claves.iter().filter(|c| c.semaforo != Semaforo::Verde).map(fila_clave).collect();
    let en_verde: Vec<ClaveAbasto> = t.claves.iter().filter(|c| c.semaforo == Semaforo::Verde).cloned().collect();
    view! {
        <div class="tarjeta">
            <h2>"Pendiente por surtir"</h2>
            <p class="chica">"Por clave: lo pedido contra la existencia útil (sin lotes caducados). «Resurtir» cubre lo pedido y deja el mínimo."</p>
            <ul class="conteo-semaforo">
                <li class="rojo"><b>{r}</b>" en rojo · no alcanza"</li>
                <li class="ambar"><b>{a}</b>" en ámbar · queda bajo el mínimo"</li>
                <li class="verde"><b>{v}</b>" en verde · con abasto"</li>
            </ul>
            <ul class="lista-claves">{urgentes}</ul>
            {(v > 0).then(|| view! {
                <button class="boton ver-mas" aria-expanded=move || verdes.get().to_string() on:click=move |_| verdes.update(|x| *x = !*x)>
                    {move || if verdes.get() { "Ocultar las claves en verde".to_string() } else { format!("Ver las {v} claves en verde") }}
                </button>
                <Show when=move || verdes.get()>
                    <ul class="lista-claves">{en_verde.iter().map(fila_clave).collect_view()}</ul>
                </Show>
            })}
        </div>
    }
    .into_any()
}

fn fila_lote(l: &LoteAlerta) -> impl IntoView {
    let cuando = if l.dias == 0 { "caduca hoy".to_string() } else { format!("en {}", plural(l.dias as usize, "día", "días")) };
    view! {
        <li class="fila-lote">
            <div class="fila-clave-nombre">
                <p class="clave">{format!("{} · lote {}", l.clave, l.lote)}</p>
                <p class="desc">{l.descripcion.clone()}</p>
            </div>
            <div class="fila-lote-datos">
                <p class="fecha">{l.caducidad.larga()}</p>
                <p class="chica">{format!("{} · {} piezas", cuando, miles(l.piezas))}</p>
            </div>
        </li>
    }
}

fn caducidades(t: &Tablero) -> impl IntoView {
    if t.lotes.is_empty() {
        return view! {
            <div class="tarjeta vacio">
                <p class="vacio-titulo">"Nada por caducar en los próximos 12 meses"</p>
                <p>"Si cargas tu inventario con lote y caducidad, aquí aparecen los lotes a vigilar."</p>
            </div>
        }
        .into_any();
    }
    let grupos = Alerta::TODAS
        .into_iter()
        .map(|a| {
            let lotes: Vec<LoteAlerta> = t.alertas(a).cloned().collect();
            let n = lotes.len();
            let abierto = matches!(a, Alerta::Dias30);
            view! {
                <details class=format!("sub-grupo alerta-{}", match a { Alerta::Dias30 => "rojo", Alerta::Dias90 => "ambar", _ => "neutro" }) open=abierto>
                    <summary>
                        <span class="grupo-titulo">{a.titulo()}</span>
                        <span class="cuenta">{n}</span>
                        <svg class="flecha" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
                    </summary>
                    <p class="por-que">{a.consejo()}</p>
                    {if n == 0 {
                        view! { <p class="chica">"Ningún lote en este caso."</p> }.into_any()
                    } else {
                        view! { <ul class="lista-claves">{lotes.iter().map(fila_lote).collect_view()}</ul> }.into_any()
                    }}
                </details>
            }
        })
        .collect_view();
    view! {
        <div class="tarjeta">
            <h2>"Caducidades"</h2>
            <p class="chica">"Lotes con piezas, del que caduca primero al último. Las reglas de recepción (9 y 12 meses) son de referencia: ejemplo oficial INSABI/UNOPS 2021."</p>
            {grupos}
        </div>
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
            <section class="pantalla pantalla-abasto" aria-labelledby="t-abasto">
                <h1 id="t-abasto" class="oculto-visual">"Abasto"</h1>
                <div class="col-a">
                    {indicador(t)}
                    {recetas_detalle(t)}
                </div>
                <div class="col-b">
                    {faltantes(t)}
                    {caducidades(t)}
                </div>
                {(fuera > 0).then(|| view! {
                    <p class="chica nota-final">{format!(
                        "No cuento {} con errores de captura hasta que se corrijan (pestaña Revisar captura).",
                        plural(fuera, "renglón", "renglones")
                    )}</p>
                })}
            </section>
        }
    }
}
