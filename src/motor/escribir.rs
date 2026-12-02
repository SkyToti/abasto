//! Escribir Excel en el aparato: la plantilla para capturar y el reporte formateado del periodo.

use super::abasto::{rango_texto, Alerta, Periodo, Semaforo, Tablero, CRITICO_RECETAS, META_RECETAS};
use super::catalogo::Catalogo;
use super::datos::Hoja;
use super::fecha::Fecha;
use super::leer::encabezados;
use super::reglas::{Regla, Revision};
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook, Worksheet, XlsxError};

const NOCHE: u32 = 0x0B1220;
const HUESO: u32 = 0xEDE6D6;

/// Una celda del reporte.
pub enum C {
    T(String),
    N(i64),
    F(Fecha),
    P(f64),
    /// Texto con relleno de semáforo.
    S(Semaforo, String),
}

struct Formatos {
    titulo: Format,
    sub: Format,
    enc: Format,
    texto: Format,
    num: Format,
    fecha: Format,
    pct: Format,
    sem: [Format; 3],
    sem_pct: [Format; 3],
}

fn color_sem(s: Semaforo) -> (u32, u32) {
    match s {
        Semaforo::Rojo => (0xF6CFCB, 0x7A1712),
        Semaforo::Ambar => (0xFBE3B6, 0x5C3A00),
        Semaforo::Verde => (0xD3EAD8, 0x1F4D2B),
    }
}

fn formatos() -> Formatos {
    let borde = || Format::new().set_border_bottom(FormatBorder::Thin).set_border_bottom_color(Color::RGB(0xD9D2C3)).set_align(FormatAlign::VerticalCenter);
    let sem = |s: Semaforo, pct: bool| {
        let (fondo, letra) = color_sem(s);
        let f = borde().set_background_color(Color::RGB(fondo)).set_font_color(Color::RGB(letra)).set_bold();
        if pct {
            f.set_num_format("0.0%")
        } else {
            f
        }
    };
    Formatos {
        titulo: Format::new().set_bold().set_font_size(16).set_font_color(Color::RGB(NOCHE)),
        sub: Format::new().set_font_color(Color::RGB(0x4A5468)),
        enc: Format::new().set_bold().set_background_color(Color::RGB(NOCHE)).set_font_color(Color::RGB(HUESO)).set_text_wrap().set_align(FormatAlign::VerticalCenter),
        texto: borde(),
        num: borde().set_num_format("#,##0"),
        fecha: borde().set_num_format("dd/mm/yyyy").set_align(FormatAlign::Left),
        pct: borde().set_num_format("0.0%"),
        sem: [sem(Semaforo::Rojo, false), sem(Semaforo::Ambar, false), sem(Semaforo::Verde, false)],
        sem_pct: [sem(Semaforo::Rojo, true), sem(Semaforo::Ambar, true), sem(Semaforo::Verde, true)],
    }
}

fn i(s: Semaforo) -> usize {
    match s {
        Semaforo::Rojo => 0,
        Semaforo::Ambar => 1,
        Semaforo::Verde => 2,
    }
}

/// Encabezados en el renglón `fila`, datos debajo, anchos de columna, filtro y encabezado fijo.
fn tabla(ws: &mut Worksheet, f: &Formatos, fila: u32, enc: &[(&str, f64)], filas: &[Vec<C>]) -> Result<(), XlsxError> {
    for (j, (t, ancho)) in enc.iter().enumerate() {
        ws.write_string_with_format(fila, j as u16, *t, &f.enc)?;
        ws.set_column_width(j as u16, *ancho)?;
    }
    ws.set_row_height(fila, 30)?;
    for (k, r) in filas.iter().enumerate() {
        let row = fila + 1 + k as u32;
        for (j, c) in r.iter().enumerate() {
            let col = j as u16;
            match c {
                C::T(s) => ws.write_string_with_format(row, col, s, &f.texto)?,
                C::N(n) => ws.write_number_with_format(row, col, *n as f64, &f.num)?,
                C::F(d) => ws.write_number_with_format(row, col, d.serie_excel(), &f.fecha)?,
                C::P(p) => ws.write_number_with_format(row, col, *p, &f.pct)?,
                C::S(s, t) => ws.write_string_with_format(row, col, t, &f.sem[i(*s)])?,
            };
        }
    }
    if !enc.is_empty() {
        ws.autofilter(fila, 0, fila + filas.len().max(1) as u32, enc.len() as u16 - 1)?;
    }
    ws.set_freeze_panes(fila + 1, 0)?;
    imprimible(ws);
    Ok(())
}

/// Al imprimir: horizontal y todas las columnas en una hoja de ancho.
fn imprimible(ws: &mut Worksheet) {
    ws.set_landscape();
    ws.set_print_fit_to_pages(1, 0);
}

fn hoja_nombre(wb: &mut Workbook, nombre: &str) -> Result<(), XlsxError> {
    wb.add_worksheet().set_name(nombre)?;
    Ok(())
}

/// La plantilla vacía para capturar: tres hojas con sus encabezados y dos renglones de ejemplo.
pub fn plantilla(hoy: Fecha) -> Result<Vec<u8>, String> {
    let r = || -> Result<Vec<u8>, XlsxError> {
        let f = formatos();
        let cat = Catalogo::ejemplo();
        let ins = |k: usize| &cat.insumos[k];
        let u = |k: usize| cat.unidades[k].nombre.clone();
        let mut wb = Workbook::new();
        let anchos = |h: Hoja| -> Vec<(&'static str, f64)> {
            encabezados(h)
                .into_iter()
                .map(|e| {
                    let w = match e {
                        "Descripción" => 48.0,
                        "Unidad médica" => 34.0,
                        "Clave" => 18.0,
                        _ => 16.0,
                    };
                    (e, w)
                })
                .collect()
        };
        hoja_nombre(&mut wb, "Pedidos")?;
        hoja_nombre(&mut wb, "Inventario")?;
        hoja_nombre(&mut wb, "Recetas")?;
        let ayer = hoy.mas_dias(-1);
        {
            let ws = wb.worksheet_from_name("Pedidos")?;
            let filas = vec![
                vec![C::T("OS-24001".into()), C::F(ayer), C::T(u(0)), C::T(ins(0).clave.clone()), C::T(ins(0).descripcion.clone()), C::N(120)],
                vec![C::T("OS-24001".into()), C::F(ayer), C::T(u(0)), C::T(ins(27).clave.clone()), C::T(ins(27).descripcion.clone()), C::N(300)],
            ];
            tabla(ws, &f, 0, &anchos(Hoja::Pedidos), &filas)?;
            ws.set_column_format(3, &Format::new().set_num_format("@"))?;
        }
        {
            let ws = wb.worksheet_from_name("Inventario")?;
            let filas = vec![
                vec![C::T(ins(0).clave.clone()), C::T(ins(0).descripcion.clone()), C::T("AB1234".into()), C::F(hoy.mas_meses(18)), C::N(2400), C::N(600)],
                vec![C::T(ins(27).clave.clone()), C::T(ins(27).descripcion.clone()), C::T("JX5521".into()), C::F(hoy.mas_meses(30)), C::N(5000), C::N(1500)],
            ];
            tabla(ws, &f, 0, &anchos(Hoja::Inventario), &filas)?;
            ws.set_column_format(0, &Format::new().set_num_format("@"))?;
        }
        {
            let ws = wb.worksheet_from_name("Recetas")?;
            let filas = vec![
                vec![C::T("R-310001".into()), C::F(ayer), C::T(u(0)), C::T("1.º".into()), C::T(ins(0).clave.clone()), C::N(2), C::N(2)],
                vec![C::T("R-310002".into()), C::F(ayer), C::T(u(6)), C::T("2.º".into()), C::T(ins(6).clave.clone()), C::N(3), C::N(1)],
            ];
            tabla(ws, &f, 0, &anchos(Hoja::Recetas), &filas)?;
            ws.set_column_format(4, &Format::new().set_num_format("@"))?;
        }
        wb.save_to_buffer()
    };
    r().map_err(|e| e.to_string())
}

/// El reporte del periodo: resumen con indicadores, faltantes, caducidades, recetas por unidad y errores.
pub fn reporte(rev: &Revision, tab: &Tablero, periodo: Periodo, origen: &str) -> Result<Vec<u8>, String> {
    let r = || -> Result<Vec<u8>, XlsxError> {
        let f = formatos();
        let mut wb = Workbook::new();
        for n in ["Resumen", "Faltantes", "Caducidades", "Recetas por unidad", "Errores de captura"] {
            hoja_nombre(&mut wb, n)?;
        }
        let rango = tab.rango.map(rango_texto).unwrap_or_else(|| "Todo el archivo".into());
        let en_periodo = |d: Option<Fecha>| match (d, tab.rango) {
            (Some(d), Some((a, b))) => d >= a && d <= b,
            _ => true,
        };
        let errores: Vec<_> = rev.hallazgos.iter().filter(|h| en_periodo(h.fecha)).collect();

        // ---- Resumen
        {
            let ws = wb.worksheet_from_name("Resumen")?;
            ws.write_string_with_format(0, 0, format!("Reporte de abasto · {}", periodo.nombre()), &f.titulo)?;
            ws.write_string_with_format(1, 0, format!("{rango} · generado el {}", rev.hoy.larga()), &f.sub)?;
            ws.write_string_with_format(2, 0, origen, &f.sub)?;
            ws.set_column_width(0, 46)?;
            ws.set_column_width(1, 16)?;
            ws.set_column_width(2, 58)?;
            let t = &tab.total;
            let piezas_pend: i64 = tab.claves.iter().map(|c| c.pendiente).sum();
            let mut filas: Vec<Vec<C>> = vec![vec![
                C::T("Recetas surtidas completas".into()),
                C::P(t.pct()),
                C::S(t.semaforo(), format!("Meta de referencia {:.0} % · crítico ≤ {:.1} %", META_RECETAS * 100.0, CRITICO_RECETAS * 100.0)),
            ]];
            filas.push(vec![C::T("Recetas en el periodo".into()), C::N(t.total() as i64), C::T(String::new())]);
            filas.push(vec![C::T("Recetas completas".into()), C::N(t.completas as i64), C::T("Todas sus claves surtidas en las piezas recetadas".into())]);
            filas.push(vec![C::T("Recetas parciales".into()), C::N(t.parciales as i64), C::T("Se surtió una parte".into())]);
            filas.push(vec![C::T("Recetas negadas".into()), C::N(t.negadas as i64), C::T("No se surtió ninguna pieza".into())]);
            for n in &tab.por_nivel {
                filas.push(vec![C::T(format!("Surtidas completas · {}", n.nombre)), C::P(n.pct()), C::S(n.semaforo(), n.semaforo().nombre().into())]);
            }
            filas.push(vec![C::T("Claves en rojo (la existencia no alcanza)".into()), C::N(tab.cuenta(Semaforo::Rojo) as i64), C::S(Semaforo::Rojo, "Resurtir ya".into())]);
            filas.push(vec![C::T("Claves en ámbar (quedan bajo el mínimo)".into()), C::N(tab.cuenta(Semaforo::Ambar) as i64), C::S(Semaforo::Ambar, "Programar resurtido".into())]);
            filas.push(vec![C::T("Claves en verde".into()), C::N(tab.cuenta(Semaforo::Verde) as i64), C::S(Semaforo::Verde, "Con abasto".into())]);
            filas.push(vec![C::T("Piezas pendientes por surtir".into()), C::N(piezas_pend), C::T(String::new())]);
            for a in Alerta::TODAS {
                filas.push(vec![C::T(format!("Lotes: {}", a.titulo().to_lowercase())), C::N(tab.alertas(a).count() as i64), C::T(a.consejo().into())]);
            }
            filas.push(vec![C::T("Renglones revisados".into()), C::N(rev.renglones as i64), C::T(String::new())]);
            filas.push(vec![C::T("Errores de captura en el periodo".into()), C::N(errores.len() as i64), C::T("Detalle en la hoja «Errores de captura»".into())]);
            for (k, fila) in filas.iter().enumerate() {
                let row = 5 + k as u32;
                for (j, c) in fila.iter().enumerate() {
                    let col = j as u16;
                    match c {
                        C::T(s) => ws.write_string_with_format(row, col, s, &f.texto)?,
                        C::N(n) => ws.write_number_with_format(row, col, *n as f64, &f.num)?,
                        C::P(p) => ws.write_number_with_format(row, col, *p, &f.sem_pct[i(super::abasto::semaforo_recetas(*p))])?,
                        C::S(s, t) => ws.write_string_with_format(row, col, t, &f.sem[i(*s)])?,
                        C::F(d) => ws.write_number_with_format(row, col, d.serie_excel(), &f.fecha)?,
                    };
                }
            }
            ws.write_string_with_format(4, 0, "Indicador", &f.enc)?;
            ws.write_string_with_format(4, 1, "Valor", &f.enc)?;
            ws.write_string_with_format(4, 2, "Nota", &f.enc)?;
            imprimible(ws);
            ws.set_active(true);
        }

        // ---- Faltantes
        {
            let ws = wb.worksheet_from_name("Faltantes")?;
            let filas: Vec<Vec<C>> = tab
                .claves
                .iter()
                .map(|c| vec![C::S(c.semaforo, c.semaforo.nombre().into()), C::T(c.clave.clone()), C::T(c.descripcion.clone()), C::N(c.pedido), C::N(c.existencia), C::N(c.minimo), C::N(c.pendiente), C::N(c.sugerido)])
                .collect();
            tabla(
                ws,
                &f,
                0,
                &[("Semáforo", 11.0), ("Clave", 17.0), ("Descripción", 50.0), ("Pedido (piezas)", 14.0), ("Existencia útil", 14.0), ("Mínimo", 11.0), ("Pendiente por surtir", 14.0), ("Sugerido a resurtir", 14.0)],
                &filas,
            )?;
        }

        // ---- Caducidades
        {
            let ws = wb.worksheet_from_name("Caducidades")?;
            let filas: Vec<Vec<C>> = tab
                .lotes
                .iter()
                .map(|l| {
                    let s = match l.alerta {
                        Alerta::Dias30 => Semaforo::Rojo,
                        Alerta::Dias90 | Alerta::NoSeRecibe => Semaforo::Ambar,
                        Alerta::Canje => Semaforo::Verde,
                    };
                    vec![C::S(s, l.alerta.corto().into()), C::T(l.clave.clone()), C::T(l.descripcion.clone()), C::T(l.lote.clone()), C::F(l.caducidad), C::N(l.dias as i64), C::N(l.piezas)]
                })
                .collect();
            tabla(ws, &f, 0, &[("Alerta", 12.0), ("Clave", 17.0), ("Descripción", 50.0), ("Lote", 12.0), ("Caducidad", 13.0), ("Días que quedan", 12.0), ("Piezas", 11.0)], &filas)?;
        }

        // ---- Recetas por unidad
        {
            let ws = wb.worksheet_from_name("Recetas por unidad")?;
            let filas: Vec<Vec<C>> = tab
                .por_unidad
                .iter()
                .map(|u| {
                    let nivel = match u.nivel {
                        1 => "1.er nivel",
                        2 => "2.º nivel",
                        _ => "Sin nivel",
                    };
                    vec![C::T(u.nombre.clone()), C::T(nivel.into()), C::N(u.total() as i64), C::N(u.completas as i64), C::N(u.parciales as i64), C::N(u.negadas as i64), C::S(u.semaforo(), format!("{:.1} %", u.pct() * 100.0))]
                })
                .collect();
            tabla(ws, &f, 0, &[("Unidad médica", 36.0), ("Nivel", 11.0), ("Recetas", 10.0), ("Completas", 11.0), ("Parciales", 10.0), ("Negadas", 10.0), ("% completas", 12.0)], &filas)?;
        }

        // ---- Errores de captura
        {
            let ws = wb.worksheet_from_name("Errores de captura")?;
            let mut orden: Vec<_> = errores.clone();
            orden.sort_by_key(|h| (Regla::TODAS.iter().position(|r| *r == h.regla), h.hoja, h.renglon));
            let filas: Vec<Vec<C>> = orden
                .iter()
                .map(|h| vec![C::T(h.regla.titulo().into()), C::T(h.hoja.nombre().into()), C::N(h.renglon as i64), C::T(h.referencia.clone()), C::T(h.que.clone()), C::T(h.como.clone())])
                .collect();
            tabla(ws, &f, 0, &[("Qué tipo", 30.0), ("Hoja", 11.0), ("Renglón", 9.0), ("Referencia", 18.0), ("Qué pasó", 60.0), ("Cómo corregirlo", 60.0)], &filas)?;
        }
        wb.save_to_buffer()
    };
    r().map_err(|e| e.to_string())
}
