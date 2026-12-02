//! Escribir Excel en el aparato: la plantilla para capturar (con listas y validaciones) y el reporte
//! del periodo (tablero con gráficas, tablas de Excel con totales, formato condicional y listo para
//! imprimir).

use super::abasto::{rango_texto, Alerta, Periodo, Semaforo, Tablero, CRITICO_RECETAS, META_RECETAS};
use super::catalogo::Catalogo;
use super::datos::Hoja;
use super::fecha::Fecha;
use super::leer::encabezados;
use super::reglas::{Regla, Revision};
use super::texto::miles;
use rust_xlsxwriter::{
    Chart, ChartDataLabel, ChartFont, ChartFormat, ChartLegendPosition, ChartLine, ChartPoint, ChartSolidFill, ChartType, Color, ConditionalFormatCell,
    ConditionalFormatCellRule, ConditionalFormatCustomIcon, ConditionalFormatDataBar, ConditionalFormatIconSet, ConditionalFormatIconType, ConditionalFormatText,
    ConditionalFormatTextRule, ConditionalFormatType, DataValidation, DataValidationErrorStyle, DataValidationRule, DocProperties, ExcelDateTime, Format, FormatAlign,
    FormatBorder, Formula, Table, TableColumn, TableFunction, TableStyle, Workbook, Worksheet, XlsxError,
};
use std::collections::HashSet;

// Paleta (la misma de la pantalla).
const NOCHE: u32 = 0x0B1220;
const HUESO: u32 = 0xEDE6D6;
const GRIS: u32 = 0x5E6A7E;
const LINEA: u32 = 0xE2E6EC;
const FONDO: u32 = 0xF3F5F8;
const ROJO: u32 = 0xB42318;
const AMBAR: u32 = 0xB54708;
const VERDE: u32 = 0x1F7A4D;

/// Relleno tenue y letra de cada color de semáforo.
fn tenue(s: Semaforo) -> (u32, u32) {
    match s {
        Semaforo::Rojo => (0xFBE4E1, 0x8A1C12),
        Semaforo::Ambar => (0xFDEFD7, 0x7A3A06),
        Semaforo::Verde => (0xDDF1E4, 0x175C3A),
    }
}

fn fuerte(s: Semaforo) -> u32 {
    match s {
        Semaforo::Rojo => ROJO,
        Semaforo::Ambar => AMBAR,
        Semaforo::Verde => VERDE,
    }
}

/// «01/12/2026», como lo escribe un almacenista.
fn dmy(f: Fecha) -> String {
    let (a, m, d) = f.ymd();
    format!("{d:02}/{m:02}/{a}")
}

/// Una celda de tabla.
enum C {
    T(String),
    N(i64),
    F(Fecha),
    P(f64),
}

impl C {
    /// Ancho aproximado en caracteres, como se verá en Excel.
    fn ancho(&self) -> usize {
        match self {
            C::T(s) => s.chars().count(),
            C::N(n) => miles(*n).chars().count(),
            C::F(_) => 10,
            C::P(_) => 6,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tipo {
    Texto,
    /// Texto largo: se parte en renglones.
    Largo,
    Num,
    /// Número de renglón: centrado y sin separador de miles.
    Renglon,
    Fecha,
    Pct,
}

#[derive(Clone, Copy, PartialEq)]
enum Total {
    No,
    Suma,
    /// Porcentaje del total: columna de arriba entre columna de abajo.
    Cociente(&'static str, &'static str),
}

struct Col {
    nombre: &'static str,
    tipo: Tipo,
    total: Total,
}

const fn col(nombre: &'static str, tipo: Tipo) -> Col {
    Col { nombre, tipo, total: Total::No }
}

const fn suma(nombre: &'static str) -> Col {
    Col { nombre, tipo: Tipo::Num, total: Total::Suma }
}

struct Formatos {
    titulo: Format,
    sub: Format,
    enc: Format,
    enc_der: Format,
    enc_centro: Format,
    texto: Format,
    renglon: Format,
    largo: Format,
    num: Format,
    fecha: Format,
    pct: Format,
    total_txt: Format,
    total_num: Format,
    total_pct: Format,
}

fn formatos() -> Formatos {
    let dato = || Format::new().set_align(FormatAlign::Top);
    let total = || Format::new().set_bold().set_font_color(Color::RGB(NOCHE));
    let enc = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(NOCHE))
        .set_text_wrap()
        .set_align(FormatAlign::VerticalCenter);
    Formatos {
        titulo: Format::new().set_bold().set_font_size(16).set_font_color(Color::RGB(NOCHE)),
        sub: Format::new().set_font_size(10).set_font_color(Color::RGB(GRIS)),
        enc_der: enc.clone().set_align(FormatAlign::Right),
        enc_centro: enc.clone().set_align(FormatAlign::Center),
        enc,
        texto: dato(),
        renglon: dato().set_num_format("0").set_align(FormatAlign::Center),
        largo: dato().set_text_wrap(),
        num: dato().set_num_format("#,##0"),
        fecha: dato().set_num_format("dd/mm/yyyy").set_align(FormatAlign::Left),
        pct: dato().set_num_format("0.0%"),
        total_txt: total(),
        total_num: total().set_num_format("#,##0"),
        total_pct: total().set_num_format("0.0%"),
    }
}

/// Encabezado y pie de página de todas las hojas impresas.
struct Pie {
    encabezado: String,
    pie: String,
}

/// Horizontal, una hoja de ancho (o la escala dada), márgenes estrechos, encabezado y pie; repite el
/// encabezado de la tabla.
fn imprimir(ws: &mut Worksheet, p: &Pie, repetir: Option<u32>, escala: Option<u16>) -> Result<(), XlsxError> {
    ws.set_landscape();
    match escala {
        // Con «ajustar a páginas» se ignoran los saltos de página manuales.
        Some(e) => ws.set_print_scale(e),
        None => ws.set_print_fit_to_pages(1, 0),
    };
    ws.set_margins(0.25, 0.25, 0.75, 0.75, 0.3, 0.3);
    ws.set_print_center_horizontally(true);
    ws.set_header(&p.encabezado);
    ws.set_footer(&p.pie);
    if let Some(r) = repetir {
        ws.set_repeat_rows(r, r)?;
    }
    Ok(())
}

/// Renglón del encabezado de las tablas del reporte (debajo de título y explicación).
const ENC: u32 = 3;

/// Título, una línea de cómo leerla y una tabla de Excel con estilo, filtros, renglones alternados y,
/// si alguna columna suma, renglón de totales. Devuelve el primer y último renglón de datos.
#[allow(clippy::too_many_arguments)]
fn hoja_tabla(ws: &mut Worksheet, fm: &Formatos, titulo: &str, como_leer: &str, nombre_tabla: &str, cols: &[Col], filas: &[Vec<C>], pie: &Pie) -> Result<(u32, u32), XlsxError> {
    ws.set_screen_gridlines(false);
    ws.write_string_with_format(0, 0, titulo, &fm.titulo)?;
    ws.set_row_height(0, 24)?;
    ws.write_string_with_format(1, 0, como_leer, &fm.sub)?;
    ws.set_row_height(2, 8)?;
    ws.set_row_height(ENC, 32)?;

    let primera = ENC + 1;
    let ultima = ENC + filas.len().max(1) as u32;
    if filas.is_empty() {
        ws.write_string_with_format(primera, 0, "Nada que mostrar en este periodo.", &fm.texto)?;
    }
    for (k, fila) in filas.iter().enumerate() {
        let r = primera + k as u32;
        for (j, c) in fila.iter().enumerate() {
            let j16 = j as u16;
            let largo = cols.get(j).is_some_and(|c| c.tipo == Tipo::Largo);
            match c {
                C::T(s) => ws.write_string_with_format(r, j16, s, if largo { &fm.largo } else { &fm.texto })?,
                C::N(n) if cols.get(j).is_some_and(|c| c.tipo == Tipo::Renglon) => ws.write_number_with_format(r, j16, *n as f64, &fm.renglon)?,
                C::N(n) => ws.write_number_with_format(r, j16, *n as f64, &fm.num)?,
                C::F(d) => ws.write_number_with_format(r, j16, d.serie_excel(), &fm.fecha)?,
                C::P(p) => ws.write_number_with_format(r, j16, *p, &fm.pct)?,
            };
        }
    }

    let hay_total = cols.iter().any(|c| c.total != Total::No);
    let fin = if hay_total { ultima + 1 } else { ultima };
    let suma_de = |nombre: &str| -> i64 {
        let Some(j) = cols.iter().position(|c| c.nombre == nombre) else { return 0 };
        filas.iter().map(|f| if let Some(C::N(n)) = f.get(j) { *n } else { 0 }).sum()
    };
    let columnas: Vec<TableColumn> = cols
        .iter()
        .enumerate()
        .map(|(j, c)| {
            let f_enc = match c.tipo {
                Tipo::Num | Tipo::Pct => &fm.enc_der,
                Tipo::Renglon => &fm.enc_centro,
                _ => &fm.enc,
            };
            let mut t = TableColumn::new().set_header(c.nombre).set_header_format(f_enc);
            if hay_total {
                t = match c.total {
                    _ if j == 0 => t.set_total_label("Total"),
                    Total::Suma => t.set_total_function(TableFunction::Sum),
                    Total::Cociente(a, b) => t.set_total_function(TableFunction::Custom(Formula::new(format!("IFERROR(SUBTOTAL(109,[{a}])/SUBTOTAL(109,[{b}]),0)")))),
                    Total::No => t,
                };
            }
            t
        })
        .collect();
    let tabla = Table::new().set_name(nombre_tabla).set_style(TableStyle::Medium2).set_columns(&columnas).set_total_row(hay_total);
    ws.add_table(ENC, 0, fin, cols.len() as u16 - 1, &tabla)?;

    // Totales con su resultado ya calculado: el visor del celular no recalcula fórmulas.
    if hay_total {
        ws.write_string_with_format(fin, 0, "Total", &fm.total_txt)?;
        for (j, c) in cols.iter().enumerate() {
            let j16 = j as u16;
            match c.total {
                Total::Suma => {
                    let f = Formula::new(format!("SUBTOTAL(109,{nombre_tabla}[{}])", c.nombre)).set_result(suma_de(c.nombre).to_string());
                    ws.write_formula_with_format(fin, j16, f, &fm.total_num)?;
                }
                Total::Cociente(a, b) => {
                    let (x, y) = (suma_de(a), suma_de(b));
                    let v = if y > 0 { x as f64 / y as f64 } else { 0.0 };
                    let f = Formula::new(format!("IFERROR(SUBTOTAL(109,{nombre_tabla}[{a}])/SUBTOTAL(109,{nombre_tabla}[{b}]),0)")).set_result(v.to_string());
                    ws.write_formula_with_format(fin, j16, f, &fm.total_pct)?;
                }
                Total::No => {}
            }
        }
    }

    // Anchos al contenido (el encabezado deja lugar a la flecha del filtro).
    for (j, c) in cols.iter().enumerate() {
        let datos = filas.iter().filter_map(|f| f.get(j)).map(C::ancho).max().unwrap_or(0);
        let enc = c.nombre.chars().count() + 3;
        let (tope, aire) = match c.tipo {
            Tipo::Largo => (48, 2),
            Tipo::Texto => (60, 2),
            _ => (30, 4),
        };
        let w = (datos.max(enc) + aire).clamp(8, tope);
        ws.set_column_width(j as u16, w as f64)?;
    }
    ws.set_freeze_panes(ENC + 1, 0)?;
    imprimir(ws, pie, Some(ENC), None)?;
    Ok((primera, ultima))
}

/// Pinta el texto de la columna según su semáforo: «Rojo», «Ámbar», «Verde» o lo que se pase.
fn color_por_texto(ws: &mut Worksheet, r0: u32, r1: u32, c: u16, reglas: &[(&str, Semaforo)]) -> Result<(), XlsxError> {
    for (texto, s) in reglas {
        let (fondo, letra) = tenue(*s);
        let cf = ConditionalFormatText::new()
            .set_rule(ConditionalFormatTextRule::Contains((*texto).to_string()))
            .set_format(Format::new().set_background_color(Color::RGB(fondo)).set_font_color(Color::RGB(letra)).set_bold());
        ws.add_conditional_format(r0, c, r1, c, &cf)?;
    }
    Ok(())
}

const SEMAFORO_TXT: [(&str, Semaforo); 3] = [("Rojo", Semaforo::Rojo), ("Ámbar", Semaforo::Ambar), ("Verde", Semaforo::Verde)];

fn barra(ws: &mut Worksheet, r0: u32, r1: u32, c: u16, color: u32, tope: Option<f64>) -> Result<(), XlsxError> {
    let mut cf = ConditionalFormatDataBar::new().set_fill_color(Color::RGB(color)).set_solid_fill(true).set_border_off(true);
    if let Some(t) = tope {
        cf = cf.set_minimum(ConditionalFormatType::Number, 0).set_maximum(ConditionalFormatType::Number, t);
    }
    ws.add_conditional_format(r0, c, r1, c, &cf)?;
    Ok(())
}

/// Verde ≥ meta, rojo ≤ crítico, ámbar en medio: el mismo semáforo de la pantalla.
fn semaforo_pct(ws: &mut Worksheet, r0: u32, c0: u16, r1: u32, c1: u16, letra_grande: bool) -> Result<(), XlsxError> {
    let f = |s: Semaforo| {
        let (fondo, letra) = tenue(s);
        if letra_grande {
            Format::new().set_font_color(Color::RGB(fuerte(s)))
        } else {
            Format::new().set_background_color(Color::RGB(fondo)).set_font_color(Color::RGB(letra)).set_bold()
        }
    };
    let verde = ConditionalFormatCell::new().set_rule(ConditionalFormatCellRule::GreaterThanOrEqualTo(META_RECETAS)).set_format(f(Semaforo::Verde));
    let rojo = ConditionalFormatCell::new().set_rule(ConditionalFormatCellRule::LessThanOrEqualTo(CRITICO_RECETAS)).set_format(f(Semaforo::Rojo));
    let ambar = ConditionalFormatCell::new().set_rule(ConditionalFormatCellRule::Between(CRITICO_RECETAS, META_RECETAS)).set_format(f(Semaforo::Ambar));
    ws.add_conditional_format(r0, c0, r1, c1, &verde)?;
    ws.add_conditional_format(r0, c0, r1, c1, &rojo)?;
    ws.add_conditional_format(r0, c0, r1, c1, &ambar)?;
    Ok(())
}

/// «del día», «de la semana», «del mes».
fn del_periodo(p: Periodo) -> &'static str {
    match p {
        Periodo::Dia => "del día",
        Periodo::Semana => "de la semana",
        Periodo::Mes => "del mes",
    }
}

fn nivel_txt(n: u8) -> &'static str {
    match n {
        1 => "1.er nivel",
        2 => "2.º nivel",
        _ => "Sin nivel",
    }
}

// ------------------------------------------------------------------------------------------------
// Plantilla

/// Para cada columna de la plantilla: ancho, ayuda al entrar a la celda y regla que no deja capturar mal.
fn validacion(columna: &str, unidades: &str) -> Result<(f64, DataValidation), XlsxError> {
    let entero = |minimo: i32, titulo: &str, ayuda: &str, error: &str| -> Result<DataValidation, XlsxError> {
        DataValidation::new()
            .allow_whole_number(DataValidationRule::GreaterThanOrEqualTo(minimo))
            .set_input_title(titulo)?
            .set_input_message(ayuda)?
            .set_error_title("Cantidad no válida")?
            .set_error_message(error)
    };
    let texto = |min: u32, max: u32, titulo: &str, ayuda: &str, error: &str| -> Result<DataValidation, XlsxError> {
        DataValidation::new()
            .allow_text_length(DataValidationRule::Between(min, max))
            .set_input_title(titulo)?
            .set_input_message(ayuda)?
            .set_error_title("Revisa este dato")?
            .set_error_message(error)
    };
    let desde = ExcelDateTime::from_ymd(2000, 1, 1)?;
    let hasta = ExcelDateTime::from_ymd(2100, 12, 31)?;
    let fecha = |titulo: &str, ayuda: &str| -> Result<DataValidation, XlsxError> {
        DataValidation::new()
            .allow_date(DataValidationRule::Between(desde.clone(), hasta.clone()))
            .set_input_title(titulo)?
            .set_input_message(ayuda)?
            .set_error_title("Fecha no válida")?
            .set_error_message("Escribe la fecha como dd/mm/aaaa, por ejemplo 15/11/2026.")
    };
    Ok(match columna {
        "Folio" => (14.0, texto(1, 30, "Folio", "Folio de la orden de suministro o de la remisión. Se repite en cada clave del mismo pedido.", "El folio no puede quedar vacío ni pasar de 30 caracteres.")?),
        "Folio de receta" => (16.0, texto(1, 30, "Folio de receta", "Folio de la receta. Se repite en cada clave de la misma receta.", "El folio no puede quedar vacío ni pasar de 30 caracteres.")?),
        "Fecha" => (13.0, fecha("Fecha", "Fecha del pedido o de la receta, como dd/mm/aaaa.")?),
        "Caducidad" => (13.0, fecha("Caducidad", "Caducidad del lote como viene en la caja, dd/mm/aaaa.")?),
        "Unidad médica" => (
            38.0,
            DataValidation::new()
                .allow_list_formula(Formula::new(unidades))
                .set_input_title("Unidad médica")?
                .set_input_message("Elígela de la lista. Si es nueva, escríbela igual que siempre: te avisamos para que la revises.")?
                .set_error_title("Unidad no dada de alta")?
                .set_error_message("Esta unidad no está en la lista. ¿La escribiste bien? Elige «Sí» solo si es una unidad nueva.")?
                .set_error_style(DataValidationErrorStyle::Warning),
        ),
        "Nivel" => (
            10.0,
            DataValidation::new()
                .allow_list_strings(&["1", "2"])?
                .set_input_title("Nivel de atención")?
                .set_input_message("1 = centro de salud (1.er nivel). 2 = hospital (2.º nivel).")?
                .set_error_title("Nivel no válido")?
                .set_error_message("El nivel es 1 o 2. Elígelo de la lista.")?,
        ),
        "Clave" => (
            19.0,
            DataValidation::new()
                .allow_text_length(DataValidationRule::EqualTo(15))
                .set_input_title("Clave del Compendio")?
                .set_input_message("15 caracteres con puntos, por ejemplo 010.000.0104.00. Escríbela como texto para no perder el 0 del inicio.")?
                .set_error_title("Clave incompleta")?
                .set_error_message("La clave lleva 15 caracteres: 3 dígitos, punto, 3, punto, 4, punto, 2. Ejemplo: 010.000.0104.00.")?,
        ),
        "Descripción" => (48.0, texto(0, 250, "Descripción", "Como viene en el catálogo. Si la dejas vacía la tomamos de la clave.", "La descripción no puede pasar de 250 caracteres.")?),
        "Lote" => (12.0, texto(1, 20, "Lote", "Número de lote como viene en la caja.", "El lote no puede quedar vacío ni pasar de 20 caracteres.")?),
        "Cantidad" => (12.0, entero(1, "Cantidad en piezas", "Piezas pedidas, número entero mayor que cero.", "La cantidad es un número entero de piezas, mayor que cero.")?),
        "Existencia en piezas" => (16.0, entero(0, "Existencia en piezas", "Piezas de este lote en almacén, número entero.", "La existencia es un número entero de piezas, 0 o más.")?),
        "Mínimo" => (11.0, entero(0, "Mínimo", "Piezas que siempre deben quedar de esta clave. Puede quedar vacío.", "El mínimo es un número entero de piezas, 0 o más.")?),
        "Piezas recetadas" => (16.0, entero(1, "Piezas recetadas", "Piezas que pidió el médico, número entero mayor que cero.", "Las piezas recetadas son un número entero mayor que cero.")?),
        "Piezas surtidas" => (16.0, entero(0, "Piezas surtidas", "Piezas que se entregaron. 0 si se negó.", "Las piezas surtidas son un número entero, 0 o más.")?),
        _ => (16.0, DataValidation::new().allow_any_value().set_input_message(columna)?),
    })
}

/// Renglones de la plantilla con validación (el resto de la hoja queda libre).
const RENGLONES_PLANTILLA: u32 = 5000;

/// La plantilla para capturar: tres hojas con su tabla de Excel, dos renglones de ejemplo, listas y
/// validaciones que no dejan capturar mal (con ayuda y mensaje en español en cada columna).
pub fn plantilla(hoy: Fecha) -> Result<Vec<u8>, String> {
    let r = || -> Result<Vec<u8>, XlsxError> {
        let fm = formatos();
        let cat = Catalogo::ejemplo();
        let ins = |k: usize| &cat.insumos[k];
        let u = |k: usize| cat.unidades[k].nombre.clone();
        let ayer = hoy.mas_dias(-1);
        let mut wb = Workbook::new();
        wb.set_properties(
            &DocProperties::new()
                .set_title("Plantilla de captura · Abasto")
                .set_author("Diego Benítez")
                .set_subject("Pedidos, inventario y recetas para revisar en Abasto"),
        );
        let unidades = format!("=Listas!$A$2:$A${}", cat.unidades.len() + 1);
        let hojas: [(Hoja, &str, Vec<Vec<C>>); 3] = [
            (
                Hoja::Pedidos,
                "TablaPedidos",
                vec![
                    vec![C::T("OS-24001".into()), C::F(ayer), C::T(u(0)), C::T(ins(0).clave.clone()), C::T(ins(0).descripcion.clone()), C::N(120)],
                    vec![C::T("OS-24001".into()), C::F(ayer), C::T(u(0)), C::T(ins(27).clave.clone()), C::T(ins(27).descripcion.clone()), C::N(300)],
                ],
            ),
            (
                Hoja::Inventario,
                "TablaInventario",
                vec![
                    vec![C::T(ins(0).clave.clone()), C::T(ins(0).descripcion.clone()), C::T("AB1234".into()), C::F(hoy.mas_meses(18)), C::N(2400), C::N(600)],
                    vec![C::T(ins(27).clave.clone()), C::T(ins(27).descripcion.clone()), C::T("JX5521".into()), C::F(hoy.mas_meses(30)), C::N(5000), C::N(1500)],
                ],
            ),
            (
                Hoja::Recetas,
                "TablaRecetas",
                vec![
                    vec![C::T("R-310001".into()), C::F(ayer), C::T(u(0)), C::N(1), C::T(ins(0).clave.clone()), C::N(2), C::N(2)],
                    vec![C::T("R-310002".into()), C::F(ayer), C::T(u(6)), C::N(2), C::T(ins(6).clave.clone()), C::N(3), C::N(1)],
                ],
            ),
        ];
        let texto = Format::new().set_num_format("@");
        let fecha = Format::new().set_num_format("dd/mm/yyyy").set_align(FormatAlign::Left);
        let num = Format::new().set_num_format("#,##0");
        let centro = Format::new().set_align(FormatAlign::Center);
        for (hoja, nombre_tabla, filas) in &hojas {
            let ws = wb.add_worksheet();
            ws.set_name(hoja.nombre())?;
            let enc = encabezados(*hoja);
            let mut columnas = Vec::new();
            for (j, e) in enc.iter().enumerate() {
                let j16 = j as u16;
                let (ancho, dv) = validacion(e, &unidades)?;
                ws.set_column_width(j16, ancho)?;
                ws.add_data_validation(1, j16, RENGLONES_PLANTILLA, j16, &dv)?;
                let f_enc = match *e {
                    "Cantidad" | "Existencia en piezas" | "Mínimo" | "Piezas recetadas" | "Piezas surtidas" => &fm.enc_der,
                    "Nivel" => &fm.enc_centro,
                    _ => &fm.enc,
                };
                columnas.push(TableColumn::new().set_header(*e).set_header_format(f_enc));
                match *e {
                    "Clave" | "Folio" | "Folio de receta" | "Lote" => {
                        ws.set_column_format(j16, &texto)?;
                    }
                    "Fecha" | "Caducidad" => {
                        ws.set_column_format(j16, &fecha)?;
                    }
                    "Nivel" => {
                        ws.set_column_format(j16, &centro)?;
                    }
                    _ => {}
                }
            }
            for (k, fila) in filas.iter().enumerate() {
                let r = 1 + k as u32;
                for (j, c) in fila.iter().enumerate() {
                    let j16 = j as u16;
                    match c {
                        C::T(s) if enc[j] == "Clave" || enc[j].starts_with("Folio") || enc[j] == "Lote" => ws.write_string_with_format(r, j16, s, &texto)?,
                        C::T(s) => ws.write_string(r, j16, s)?,
                        C::N(n) if enc[j] == "Nivel" => ws.write_number_with_format(r, j16, *n as f64, &centro)?,
                        C::N(n) => ws.write_number_with_format(r, j16, *n as f64, &num)?,
                        C::F(d) => ws.write_number_with_format(r, j16, d.serie_excel(), &fecha)?,
                        C::P(p) => ws.write_number_with_format(r, j16, *p, &fm.pct)?,
                    };
                }
            }
            let tabla = Table::new().set_name(*nombre_tabla).set_style(TableStyle::Medium2).set_columns(&columnas);
            ws.add_table(0, 0, filas.len() as u32, enc.len() as u16 - 1, &tabla)?;
            ws.set_row_height(0, 30)?;
            ws.set_freeze_panes(1, 0)?;
            ws.set_landscape();
            ws.set_print_fit_to_pages(1, 0);
            ws.set_repeat_rows(0, 0)?;
        }
        // Lista de unidades para el menú desplegable (hoja oculta).
        let ws = wb.add_worksheet();
        ws.set_name("Listas")?;
        ws.write_string_with_format(0, 0, "Unidades dadas de alta", &fm.enc)?;
        for (k, un) in cat.unidades.iter().enumerate() {
            ws.write_string(1 + k as u32, 0, &un.nombre)?;
        }
        ws.set_column_width(0, 40)?;
        ws.set_hidden(true);
        wb.worksheet_from_name("Pedidos")?.set_active(true);
        wb.save_to_buffer()
    };
    r().map_err(|e| e.to_string())
}

// ------------------------------------------------------------------------------------------------
// Reporte

/// Un renglón de la tabla de indicadores del resumen.
enum Ind {
    Seccion(&'static str),
    N(String, i64, String),
    P(String, f64, String),
}

/// Columnas del resumen: 8 iguales, para 4 indicadores grandes de 2 columnas cada uno.
const RES_COLS: u16 = 8;
const RES_ANCHO: f64 = 15.0;

/// El reporte del periodo: resumen con indicadores y gráficas, faltantes, caducidades, recetas por
/// unidad y errores de captura.
pub fn reporte(rev: &Revision, tab: &Tablero, periodo: Periodo, origen: &str) -> Result<Vec<u8>, String> {
    let r = || -> Result<Vec<u8>, XlsxError> {
        let fm = formatos();
        let rango = tab.rango.map(rango_texto).unwrap_or_else(|| "Todo el archivo".into());
        let titulo = format!("Reporte de abasto · {}", periodo.nombre());
        let pie = Pie {
            encabezado: format!("&C&\"Calibri,Bold\"Abasto · Reporte {} &\"Calibri,Regular\"· {rango}", del_periodo(periodo)),
            pie: format!("&CPágina &P de &N · Generado el {}", dmy(rev.hoy)),
        };
        let en_periodo = |d: Option<Fecha>| match (d, tab.rango) {
            (Some(d), Some((a, b))) => d >= a && d <= b,
            _ => true,
        };
        let errores: Vec<_> = rev.hallazgos.iter().filter(|h| en_periodo(h.fecha)).collect();
        let por_corregir = errores.iter().map(|h| (h.hoja, h.renglon)).collect::<HashSet<_>>().len();
        let t = &tab.total;
        let piezas_pend: i64 = tab.claves.iter().map(|c| c.pendiente).sum();

        let mut wb = Workbook::new();
        wb.set_properties(
            &DocProperties::new()
                .set_title(&titulo)
                .set_author("Diego Benítez")
                .set_subject(format!("Recetas surtidas, faltantes, caducidades y errores de captura · {rango}"))
                .set_comment(format!("Origen de los datos: {origen}")),
        );
        let nombres = ["Resumen", "Faltantes", "Caducidades", "Recetas por unidad", "Errores de captura"];
        let pestañas = [NOCHE, ROJO, AMBAR, VERDE, GRIS];
        for (n, c) in nombres.iter().zip(pestañas) {
            let ws = wb.add_worksheet();
            ws.set_name(*n)?;
            ws.set_tab_color(Color::RGB(c));
        }

        // ---- Faltantes
        {
            let ws = wb.worksheet_from_name("Faltantes")?;
            let filas: Vec<Vec<C>> = tab
                .claves
                .iter()
                .map(|c| vec![C::T(c.semaforo.nombre().into()), C::T(c.clave.clone()), C::T(c.descripcion.clone()), C::N(c.pedido), C::N(c.existencia), C::N(c.minimo), C::N(c.pendiente), C::N(c.sugerido)])
                .collect();
            let cols = [
                col("Estado", Tipo::Texto),
                col("Clave", Tipo::Texto),
                col("Descripción", Tipo::Texto),
                suma("Pedido (piezas)"),
                suma("Existencia útil"),
                col("Mínimo", Tipo::Num),
                suma("Pendiente por surtir"),
                suma("Sugerido a resurtir"),
            ];
            let (a, b) = hoja_tabla(
                ws,
                &fm,
                "Faltantes por clave",
                "Rojo: la existencia útil no alcanza lo pedido. Ámbar: alcanza, pero queda bajo el mínimo. La barra mide las piezas pendientes por surtir.",
                "TablaFaltantes",
                &cols,
                &filas,
                &pie,
            )?;
            if !filas.is_empty() {
                color_por_texto(ws, a, b, 0, &SEMAFORO_TXT)?;
                barra(ws, a, b, 6, 0xF2A29A, None)?;
            }
        }

        // ---- Caducidades
        let piezas_30: i64 = tab.alertas(Alerta::Dias30).map(|l| l.piezas).sum();
        {
            let ws = wb.worksheet_from_name("Caducidades")?;
            let filas: Vec<Vec<C>> = tab
                .lotes
                .iter()
                .map(|l| vec![C::T(l.alerta.corto().into()), C::T(l.clave.clone()), C::T(l.descripcion.clone()), C::T(l.lote.clone()), C::F(l.caducidad), C::N(l.dias as i64), C::N(l.piezas)])
                .collect();
            let cols = [
                col("Alerta", Tipo::Texto),
                col("Clave", Tipo::Texto),
                col("Descripción", Tipo::Texto),
                col("Lote", Tipo::Texto),
                col("Caducidad", Tipo::Fecha),
                col("Días que quedan", Tipo::Num),
                suma("Piezas por caducar"),
            ];
            let (a, b) = hoja_tabla(
                ws,
                &fm,
                "Lotes por caducar",
                "Primero en caducar, primero en salir. Semáforo de días: rojo 30 o menos, ámbar hasta 90, verde más de 90. Menos de 9 meses no se recibe; menos de 12, con carta de canje.",
                "TablaCaducidades",
                &cols,
                &filas,
                &pie,
            )?;
            if !filas.is_empty() {
                color_por_texto(ws, a, b, 0, &[("30 días", Semaforo::Rojo), ("90 días", Semaforo::Ambar), ("< 9 meses", Semaforo::Ambar)])?;
                let iconos = [
                    ConditionalFormatCustomIcon::new().set_rule(ConditionalFormatType::Number, 0),
                    ConditionalFormatCustomIcon::new().set_rule(ConditionalFormatType::Number, 30).set_greater_than(true),
                    ConditionalFormatCustomIcon::new().set_rule(ConditionalFormatType::Number, 90).set_greater_than(true),
                ];
                let cf = ConditionalFormatIconSet::new().set_icon_type(ConditionalFormatIconType::ThreeTrafficLights).set_icons(&iconos);
                ws.add_conditional_format(a, 5, b, 5, &cf)?;
            }
        }

        // ---- Recetas por unidad
        let (ru_a, ru_b) = {
            let ws = wb.worksheet_from_name("Recetas por unidad")?;
            let filas: Vec<Vec<C>> = tab
                .por_unidad
                .iter()
                .map(|u| {
                    vec![
                        C::T(u.nombre.clone()),
                        C::T(nivel_txt(u.nivel).into()),
                        C::N(u.total() as i64),
                        C::N(u.completas as i64),
                        C::N(u.parciales as i64),
                        C::N(u.negadas as i64),
                        C::P(u.pct()),
                        C::T(u.semaforo().nombre().into()),
                    ]
                })
                .collect();
            let cols = [
                col("Unidad médica", Tipo::Texto),
                col("Nivel", Tipo::Texto),
                suma("Recetas"),
                suma("Completas"),
                suma("Parciales"),
                suma("Negadas"),
                Col { nombre: "% completas", tipo: Tipo::Pct, total: Total::Cociente("Completas", "Recetas") },
                col("Estado", Tipo::Texto),
            ];
            let (a, b) = hoja_tabla(
                ws,
                &fm,
                "Recetas surtidas completas por unidad",
                &format!(
                    "De la peor a la mejor. Meta de referencia: {:.0} % (verde); {:.1} % o menos es crítico (rojo). Completa = todas sus claves en las piezas recetadas.",
                    META_RECETAS * 100.0,
                    CRITICO_RECETAS * 100.0
                ),
                "TablaRecetas",
                &cols,
                &filas,
                &pie,
            )?;
            if !filas.is_empty() {
                barra(ws, a, b, 6, 0x9DB4D8, Some(1.0))?;
                color_por_texto(ws, a, b, 7, &SEMAFORO_TXT)?;
            }
            (a, b)
        };

        // ---- Errores de captura
        {
            let ws = wb.worksheet_from_name("Errores de captura")?;
            let mut orden: Vec<_> = errores.clone();
            orden.sort_by_key(|h| (Regla::TODAS.iter().position(|r| *r == h.regla), h.hoja, h.renglon));
            let filas: Vec<Vec<C>> = orden
                .iter()
                .map(|h| vec![C::T(h.regla.titulo().into()), C::T(h.hoja.nombre().into()), C::N(h.renglon as i64), C::T(h.campo.into()), C::T(h.referencia.clone()), C::T(h.que.clone()), C::T(h.como.clone())])
                .collect();
            let cols = [
                col("Qué tipo", Tipo::Texto),
                col("Hoja", Tipo::Texto),
                col("Renglón", Tipo::Renglon),
                col("Columna", Tipo::Texto),
                col("Referencia", Tipo::Texto),
                col("Qué pasó", Tipo::Largo),
                col("Cómo corregirlo", Tipo::Largo),
            ];
            hoja_tabla(
                ws,
                &fm,
                "Errores de captura",
                "Cada renglón dice en qué hoja, renglón y columna del archivo está el error y cómo corregirlo. Filtra por «Qué tipo» para ir de uno en uno.",
                "TablaErrores",
                &cols,
                &filas,
                &pie,
            )?;
        }

        // ---- Resumen: banda de título, 4 indicadores grandes, 2 gráficas y la tabla por secciones.
        {
            let ws = wb.worksheet_from_name("Resumen")?;
            ws.set_screen_gridlines(false);
            ws.set_active(true);
            for c in 0..RES_COLS {
                ws.set_column_width(c, RES_ANCHO)?;
            }
            let banda = Format::new().set_background_color(Color::RGB(NOCHE)).set_indent(1);
            ws.merge_range(0, 0, 1, RES_COLS - 1, &titulo, &banda.clone().set_bold().set_font_size(20).set_font_color(Color::White).set_align(FormatAlign::Left).set_align(FormatAlign::VerticalCenter))?;
            ws.set_row_height(0, 22)?;
            ws.set_row_height(1, 22)?;
            ws.merge_range(2, 0, 2, RES_COLS - 1, &format!("{rango}  ·  {origen}"), &banda.clone().set_font_size(10).set_font_color(Color::RGB(HUESO)).set_align(FormatAlign::Left).set_align(FormatAlign::Top))?;
            ws.set_row_height(2, 20)?;
            ws.set_row_height(3, 10)?;

            // Indicadores grandes.
            let caja = || Format::new().set_align(FormatAlign::Left).set_background_color(Color::White).set_border_left(FormatBorder::Thin).set_border_right(FormatBorder::Thin).set_border_color(Color::RGB(LINEA)).set_indent(1);
            let k_etq = caja().set_border_top(FormatBorder::Thin).set_font_size(10).set_font_color(Color::RGB(GRIS)).set_align(FormatAlign::Bottom);
            let k_num = caja().set_bold().set_font_size(26).set_font_color(Color::RGB(NOCHE)).set_align(FormatAlign::Left).set_align(FormatAlign::VerticalCenter);
            let k_nota = caja().set_border_bottom(FormatBorder::Thin).set_font_size(9).set_font_color(Color::RGB(GRIS)).set_align(FormatAlign::Top).set_text_wrap();
            let lotes_30 = tab.alertas(Alerta::Dias30).count() as i64;
            let kpis: [(&str, Option<f64>, i64, String); 4] = [
                ("Recetas surtidas completas", Some(t.pct()), 0, format!("Meta de referencia: {:.0} %", META_RECETAS * 100.0)),
                ("Claves sin abasto", None, tab.cuenta(Semaforo::Rojo) as i64, format!("de {} claves pedidas", tab.claves.len())),
                ("Lotes que caducan en ≤ 30 días", None, lotes_30, format!("{} piezas: surtir primero", miles(piezas_30))),
                ("Renglones por corregir", None, por_corregir as i64, format!("de {} renglones revisados", miles(rev.renglones as i64))),
            ];
            for (k, (etq, pct, n, nota)) in kpis.iter().enumerate() {
                let c0 = 2 * k as u16;
                ws.merge_range(4, c0, 4, c0 + 1, etq, &k_etq)?;
                match pct {
                    Some(p) => {
                        let f = k_num.clone().set_num_format("0.0%");
                        ws.merge_range(5, c0, 5, c0 + 1, "", &f)?;
                        ws.write_number_with_format(5, c0, *p, &f)?;
                        semaforo_pct(ws, 5, c0, 5, c0, true)?;
                    }
                    None => {
                        let f = k_num.clone().set_num_format("#,##0");
                        ws.merge_range(5, c0, 5, c0 + 1, "", &f)?;
                        ws.write_number_with_format(5, c0, *n as f64, &f)?;
                        let color = if k == 3 { AMBAR } else { ROJO };
                        let cf = ConditionalFormatCell::new().set_rule(ConditionalFormatCellRule::GreaterThan(0)).set_format(Format::new().set_font_color(Color::RGB(color)));
                        ws.add_conditional_format(5, c0, 5, c0, &cf)?;
                    }
                }
                ws.merge_range(6, c0, 6, c0 + 1, nota, &k_nota)?;
            }
            ws.set_row_height(4, 22)?;
            ws.set_row_height(5, 38)?;
            ws.set_row_height(6, 20)?;
            ws.set_row_height(7, 12)?;

            // La tabla de indicadores va debajo de las gráficas: primero se arma para saber dónde caen
            // los números que dibuja la dona.
            let mut ind = vec![Ind::Seccion("Recetas")];
            ind.push(Ind::P(
                "Surtidas completas".into(),
                t.pct(),
                format!("Meta de referencia {:.0} % · crítico ≤ {:.1} %", META_RECETAS * 100.0, CRITICO_RECETAS * 100.0),
            ));
            ind.push(Ind::N("Recetas en el periodo".into(), t.total() as i64, String::new()));
            ind.push(Ind::N("Completas".into(), t.completas as i64, "Todas sus claves surtidas en las piezas recetadas".into()));
            ind.push(Ind::N("Parciales".into(), t.parciales as i64, "Se surtió una parte".into()));
            ind.push(Ind::N("Negadas".into(), t.negadas as i64, "No se surtió ninguna pieza".into()));
            for n in &tab.por_nivel {
                ind.push(Ind::P(format!("Surtidas completas · {}", n.nombre), n.pct(), format!("{} recetas", miles(n.total() as i64))));
            }
            ind.push(Ind::Seccion("Abasto"));
            ind.push(Ind::N("Claves en rojo (la existencia no alcanza)".into(), tab.cuenta(Semaforo::Rojo) as i64, "Resurtir ya".into()));
            ind.push(Ind::N("Claves en ámbar (quedan bajo el mínimo)".into(), tab.cuenta(Semaforo::Ambar) as i64, "Programar resurtido".into()));
            ind.push(Ind::N("Claves en verde".into(), tab.cuenta(Semaforo::Verde) as i64, "Con abasto".into()));
            ind.push(Ind::N("Piezas pendientes por surtir".into(), piezas_pend, "Detalle en la hoja «Faltantes»".into()));
            if let Some((clave, desc, n)) = &tab.peor_clave {
                ind.push(Ind::N("Recetas incompletas por la clave que más falta".into(), *n as i64, format!("{clave} · {desc}")));
            }
            ind.push(Ind::Seccion("Caducidades"));
            for a in Alerta::TODAS {
                let piezas: i64 = tab.alertas(a).map(|l| l.piezas).sum();
                ind.push(Ind::N(format!("Lotes: {}", a.titulo().to_lowercase()), tab.alertas(a).count() as i64, format!("{} piezas · {}", miles(piezas), a.consejo())));
            }
            ind.push(Ind::Seccion("Captura"));
            ind.push(Ind::N("Renglones revisados".into(), rev.renglones as i64, String::new()));
            ind.push(Ind::N("Renglones por corregir en el periodo".into(), por_corregir as i64, "Detalle en la hoja «Errores de captura»".into()));
            for regla in Regla::TODAS {
                let n = errores.iter().filter(|h| h.regla == regla).count();
                if n > 0 {
                    ind.push(Ind::N(format!("· {}", regla.titulo()), n as i64, String::new()));
                }
            }

            // Gráficas: alto según cuántas unidades haya.
            let n_unid = tab.por_unidad.len() as u32;
            let alto = (60 + 30 * n_unid).clamp(300, 640);
            let r_graf = 8;
            let renglones_graf = if t.total() > 0 { alto.div_ceil(20) + 1 } else { 2 };
            let r_tabla = r_graf + renglones_graf;

            // Tabla de indicadores.
            let enc = fm.enc.clone().set_indent(1);
            ws.merge_range(r_tabla, 0, r_tabla, 2, "Indicador", &enc)?;
            ws.write_string_with_format(r_tabla, 3, "Valor", &fm.enc_der)?;
            ws.merge_range(r_tabla, 4, r_tabla, RES_COLS - 1, "Nota", &enc)?;
            ws.set_row_height(r_tabla, 24)?;
            ws.set_page_breaks(&[r_tabla])?;
            let linea = || Format::new().set_border_bottom(FormatBorder::Thin).set_border_bottom_color(Color::RGB(LINEA)).set_align(FormatAlign::VerticalCenter);
            let f_sec = Format::new()
                .set_bold()
                .set_font_color(Color::RGB(NOCHE))
                .set_background_color(Color::RGB(FONDO))
                .set_border_bottom(FormatBorder::Medium)
                .set_border_bottom_color(Color::RGB(NOCHE))
                .set_align(FormatAlign::VerticalCenter)
                .set_indent(1);
            let f_txt = linea().set_indent(1);
            let f_num = linea().set_num_format("#,##0");
            let f_pct = linea().set_num_format("0.0%").set_bold();
            let f_nota = linea().set_font_size(10).set_font_color(Color::RGB(GRIS)).set_text_wrap().set_indent(1);
            let mut fila_de: Vec<(&str, u32)> = Vec::new();
            let mut r = r_tabla + 1;
            for i in &ind {
                match i {
                    Ind::Seccion(s) => {
                        ws.merge_range(r, 0, r, RES_COLS - 1, s, &f_sec)?;
                        ws.set_row_height(r, 22)?;
                    }
                    Ind::N(txt, _, nota) | Ind::P(txt, _, nota) => {
                        ws.merge_range(r, 0, r, 2, txt, &f_txt)?;
                        match i {
                            Ind::P(_, p, _) => {
                                ws.write_number_with_format(r, 3, *p, &f_pct)?;
                                semaforo_pct(ws, r, 3, r, 3, false)?;
                            }
                            Ind::N(_, n, _) => {
                                ws.write_number_with_format(r, 3, *n as f64, &f_num)?;
                            }
                            Ind::Seccion(_) => {}
                        }
                        ws.merge_range(r, 4, r, RES_COLS - 1, nota, &f_nota)?;
                        ws.set_row_height(r, if nota.chars().count() > 88 { 30 } else { 18 })?;
                        let clave = match txt.as_str() {
                            "Completas" => Some("c"),
                            "Parciales" => Some("p"),
                            "Negadas" => Some("n"),
                            _ => None,
                        };
                        if let Some(k) = clave {
                            fila_de.push((k, r));
                        }
                    }
                }
                r += 1;
            }

            if t.total() > 0 {
                let ancho_px = |cols: u32| (RES_ANCHO * 7.0 + 5.0) as u32 * cols;
                let borde = ChartLine::new().set_color(Color::RGB(LINEA)).clone();
                let fuente_titulo = ChartFont::new().set_size(12).set_bold().set_color(Color::RGB(NOCHE)).clone();
                let relleno = |c: u32| ChartFormat::new().set_solid_fill(ChartSolidFill::new().set_color(Color::RGB(c))).clone();

                // 1) Barras: % de recetas completas por unidad, de la peor a la mejor.
                if n_unid > 0 {
                    let mut ch = Chart::new(ChartType::Bar);
                    let puntos: Vec<ChartPoint> = tab.por_unidad.iter().map(|u| ChartPoint::new().set_format(&mut relleno(fuerte(u.semaforo())))).collect();
                    ch.add_series()
                        .set_name("% completas")
                        .set_categories(("Recetas por unidad", ru_a, 0, ru_b, 0))
                        .set_values(("Recetas por unidad", ru_a, 6, ru_b, 6))
                        .set_points(&puntos)
                        .set_gap(55)
                        .set_data_label(ChartDataLabel::new().show_value().set_num_format("0.0%"));
                    ch.title().set_name(&format!("Recetas completas por unidad · meta {:.0} %", META_RECETAS * 100.0)).set_font(&fuente_titulo);
                    // En barras horizontales el eje X es el de valores y el Y el de las unidades.
                    ch.y_axis().set_reverse().set_font(ChartFont::new().set_size(9).set_color(Color::RGB(NOCHE)));
                    ch.x_axis().set_min(0).set_max(1).set_num_format("0%").set_major_gridlines(false).set_hidden(true);
                    ch.legend().set_hidden();
                    ch.chart_area().set_format(ChartFormat::new().set_border(&borde));
                    ch.set_width(ancho_px(5) - 8).set_height(alto);
                    ws.insert_chart_with_offset(r_graf, 0, &ch, 0, 0)?;
                }

                // 2) Dona: cómo salieron las recetas.
                let fila = |k: &str| fila_de.iter().find(|(x, _)| *x == k).map(|(_, r)| *r).unwrap_or(0);
                let (rc, rn) = (fila("c"), fila("n"));
                let mut dona = Chart::new(ChartType::Doughnut);
                dona.add_series()
                    .set_name("Recetas")
                    .set_categories(("Resumen", rc, 0, rn, 0))
                    .set_values(("Resumen", rc, 3, rn, 3))
                    .set_points(&[ChartPoint::new().set_format(&mut relleno(VERDE)), ChartPoint::new().set_format(&mut relleno(0xE8A33D)), ChartPoint::new().set_format(&mut relleno(ROJO))])
                    .set_data_label(ChartDataLabel::new().show_percentage().set_num_format("0.0%").set_font(ChartFont::new().set_size(9).set_bold().set_color(Color::White)));
                dona.set_hole_size(55);
                dona.title().set_name(&format!("Cómo salieron las {} recetas", miles(t.total() as i64))).set_font(&fuente_titulo);
                dona.legend().set_position(ChartLegendPosition::Bottom).set_font(ChartFont::new().set_size(9).set_color(Color::RGB(NOCHE)));
                dona.chart_area().set_format(ChartFormat::new().set_border(&borde));
                dona.set_width(ancho_px(3)).set_height(alto);
                ws.insert_chart_with_offset(r_graf, 5, &dona, 8, 0)?;
            } else {
                ws.merge_range(r_graf, 0, r_graf, RES_COLS - 1, "Sin recetas en este periodo: no hay gráficas que dibujar.", &fm.sub)?;
            }
            // Tablero en la primera hoja y la tabla de indicadores completa en la segunda.
            imprimir(ws, &pie, None, Some(80))?;
        }

        wb.save_to_buffer()
    };
    r().map_err(|e| e.to_string())
}
