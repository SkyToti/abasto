//! Leer el Excel (.xlsx) o CSV de la persona. Reconoce las hojas por su nombre o por sus encabezados,
//! acepta sinónimos comunes («Existencia (piezas)», «Stock mínimo») y, si faltan columnas, dice cuáles.

use super::datos::{Hoja, Libro, Lote, Pedido, Receta};
use super::fecha::Fecha;
use super::texto::normalizar;
use calamine::{Data, Reader, Xlsx};
use std::io::Cursor;

struct Col {
    nombre: &'static str,
    sinonimos: &'static [&'static str],
    requerida: bool,
}

const fn col(nombre: &'static str, sinonimos: &'static [&'static str], requerida: bool) -> Col {
    Col { nombre, sinonimos, requerida }
}

const CLAVE: Col = col("Clave", &["clave", "clave cnis", "clave del insumo", "clave insumo", "clave compendio", "clave cuadro basico", "cve"], true);
const DESCRIPCION: Col = col("Descripción", &["descripcion", "descripcion del insumo", "insumo", "nombre", "articulo", "producto"], false);
const FECHA: Col = col("Fecha", &["fecha", "fecha del pedido", "fecha pedido", "fecha de pedido", "fecha de la receta", "fecha receta"], true);
const UNIDAD: Col = col("Unidad médica", &["unidad medica", "unidad", "um", "unidad de salud", "clinica", "hospital"], true);

const PEDIDOS: [Col; 6] = [
    col("Folio", &["folio", "folio del pedido", "folio pedido", "no pedido", "num pedido", "pedido", "orden de suministro", "orden", "remision", "folio remision"], true),
    FECHA,
    UNIDAD,
    CLAVE,
    DESCRIPCION,
    col("Cantidad", &["cantidad", "piezas", "cantidad piezas", "cantidad en piezas", "cantidad solicitada", "piezas solicitadas", "cantidad pedida"], true),
];
const INVENTARIO: [Col; 6] = [
    CLAVE,
    DESCRIPCION,
    col("Lote", &["lote", "no lote", "numero de lote", "num lote"], true),
    col("Caducidad", &["caducidad", "fecha de caducidad", "fecha caducidad", "vence", "vencimiento"], true),
    col("Existencia en piezas", &["existencia en piezas", "existencia piezas", "existencia", "existencias", "piezas", "cantidad", "stock"], true),
    col("Mínimo", &["minimo", "minimo en piezas", "minimo piezas", "stock minimo", "existencia minima", "punto de reorden"], false),
];
const RECETAS: [Col; 7] = [
    col("Folio de receta", &["folio de receta", "folio receta", "receta", "folio", "no receta", "num receta"], true),
    FECHA,
    UNIDAD,
    col("Nivel", &["nivel", "nivel de atencion", "nivel atencion"], false),
    CLAVE,
    col("Piezas recetadas", &["piezas recetadas", "recetadas", "cantidad recetada", "prescritas", "piezas prescritas"], true),
    col("Piezas surtidas", &["piezas surtidas", "surtidas", "cantidad surtida", "entregadas", "piezas entregadas"], true),
];

fn columnas(h: Hoja) -> &'static [Col] {
    match h {
        Hoja::Pedidos => &PEDIDOS,
        Hoja::Inventario => &INVENTARIO,
        Hoja::Recetas => &RECETAS,
    }
}

/// Los encabezados de la plantilla, en orden.
pub fn encabezados(h: Hoja) -> Vec<&'static str> {
    columnas(h).iter().map(|c| c.nombre).collect()
}

#[derive(Debug, PartialEq, Clone)]
pub enum ErrorLectura {
    /// Excel viejo (.xls) u otro formato.
    Formato(String),
    /// El archivo no trae ninguna hoja reconocible.
    SinHojas,
    /// Una hoja se reconoció pero le faltan columnas obligatorias.
    Columnas { hoja: Hoja, nombre_hoja: String, faltan: Vec<&'static str>, encontradas: Vec<String> },
}

impl ErrorLectura {
    /// (qué pasó, qué hacer)
    pub fn mensaje(&self) -> (String, String) {
        match self {
            ErrorLectura::Formato(s) => (s.clone(), "Ábrelo en Excel y guárdalo como «Libro de Excel (.xlsx)» o como CSV.".into()),
            ErrorLectura::SinHojas => (
                "No encontré las hojas Pedidos, Inventario ni Recetas.".into(),
                "Descarga la plantilla, pega tus datos debajo de los encabezados y vuelve a cargarla.".into(),
            ),
            ErrorLectura::Columnas { hoja, nombre_hoja, faltan, encontradas } => {
                let donde = if nombre_hoja.is_empty() || nombre_hoja == hoja.nombre() { format!("la hoja {}", hoja.nombre()) } else { format!("la hoja «{nombre_hoja}» ({})", hoja.nombre()) };
                let vistas = if encontradas.is_empty() { "ningún encabezado".to_string() } else { encontradas.join(", ") };
                (
                    format!("En {donde} faltan estas columnas: {}.", faltan.join(", ")),
                    format!("Encontré: {vistas}. Usa los encabezados de la plantilla (pueden ir en otro orden)."),
                )
            }
        }
    }
}

/// Una tabla cruda: renglones con su número de renglón (1 = primero de la hoja).
struct Tabla {
    nombre: String,
    filas: Vec<(u32, Vec<String>)>,
}

fn celda(d: &Data) -> String {
    match d {
        Data::String(s) => s.clone(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", *f as i64),
        Data::Float(f) => f.to_string(),
        Data::DateTime(dt) => Fecha::desde_serie_excel(dt.as_f64()).map(|f| f.iso()).unwrap_or_default(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Bool(b) => if *b { "VERDADERO" } else { "FALSO" }.into(),
        Data::Error(_) => "#ERROR".into(),
        Data::Empty => String::new(),
    }
}

fn tablas_xlsx(bytes: &[u8]) -> Result<Vec<Tabla>, ErrorLectura> {
    let mut libro: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).map_err(|_| ErrorLectura::Formato("El archivo parece de Excel pero está dañado o protegido con contraseña.".into()))?;
    let mut tablas = Vec::new();
    for nombre in libro.sheet_names() {
        let Ok(rango) = libro.worksheet_range(&nombre) else { continue };
        let inicio = rango.start().map(|(r, _)| r).unwrap_or(0);
        let col0 = rango.start().map(|(_, c)| c).unwrap_or(0) as usize;
        let filas = rango
            .rows()
            .enumerate()
            .map(|(i, f)| {
                let mut v = vec![String::new(); col0];
                v.extend(f.iter().map(celda));
                (inicio + i as u32 + 1, v)
            })
            .collect();
        tablas.push(Tabla { nombre, filas });
    }
    Ok(tablas)
}

/// UTF-8 (con o sin BOM) o, si no, Windows-1252/Latin-1 (como guarda Excel en México).
fn decodificar(bytes: &[u8]) -> String {
    let b = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => b.iter().map(|&x| x as char).collect(),
    }
}

pub fn partir_csv(texto: &str) -> Vec<Vec<String>> {
    let primera = texto.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let sep = [';', ',', '\t'].into_iter().max_by_key(|s| primera.matches(*s).count()).unwrap_or(',');
    let mut filas = Vec::new();
    let mut fila = Vec::new();
    let mut campo = String::new();
    let mut comillas = false;
    let mut it = texto.chars().peekable();
    while let Some(c) = it.next() {
        if comillas {
            if c == '"' {
                if it.peek() == Some(&'"') {
                    campo.push('"');
                    it.next();
                } else {
                    comillas = false;
                }
            } else {
                campo.push(c);
            }
        } else if c == '"' {
            comillas = true;
        } else if c == sep {
            fila.push(std::mem::take(&mut campo));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && it.peek() == Some(&'\n') {
                it.next();
            }
            fila.push(std::mem::take(&mut campo));
            filas.push(std::mem::take(&mut fila));
        } else {
            campo.push(c);
        }
    }
    if !campo.is_empty() || !fila.is_empty() {
        fila.push(campo);
        filas.push(fila);
    }
    filas
}

fn hoja_por_nombre(nombre: &str) -> Option<Hoja> {
    let n = normalizar(nombre);
    if n.contains("receta") {
        Some(Hoja::Recetas)
    } else if n.contains("inventario") || n.contains("existencia") || n.contains("almacen") || n.contains("lote") {
        Some(Hoja::Inventario)
    } else if n.contains("pedido") || n.contains("orden") || n.contains("remision") || n.contains("suministro") {
        Some(Hoja::Pedidos)
    } else {
        None
    }
}

/// Índice de cada columna (None si no está), usando cada encabezado una sola vez.
fn mapear(enc: &[String], cols: &[Col]) -> Vec<Option<usize>> {
    let norm: Vec<String> = enc.iter().map(|e| normalizar(e)).collect();
    let mut usados = vec![false; norm.len()];
    let mut fuera = vec![None; cols.len()];
    // Primero los sinónimos más largos (más específicos): «folio de receta» antes que «folio».
    let mut orden: Vec<(usize, usize, &str)> = Vec::new();
    for (ci, c) in cols.iter().enumerate() {
        for (si, s) in c.sinonimos.iter().enumerate() {
            orden.push((ci, si, s));
        }
    }
    orden.sort_by(|a, b| b.2.len().cmp(&a.2.len()).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));
    for (ci, _, s) in orden {
        if fuera[ci].is_some() {
            continue;
        }
        if let Some(j) = norm.iter().enumerate().position(|(j, n)| !usados[j] && n == s) {
            usados[j] = true;
            fuera[ci] = Some(j);
        }
    }
    fuera
}

fn puntaje(enc: &[String], h: Hoja) -> usize {
    mapear(enc, columnas(h)).iter().zip(columnas(h)).filter(|(m, c)| m.is_some() && c.requerida).count()
}

/// Qué hoja es por sus encabezados: las recetas traen «surtidas», el inventario «lote» o «caducidad».
fn hoja_por_encabezados(enc: &[String]) -> Option<Hoja> {
    let mejor = [Hoja::Recetas, Hoja::Inventario, Hoja::Pedidos].into_iter().map(|h| (h, puntaje(enc, h))).max_by_key(|&(h, p)| (p, std::cmp::Reverse(h as u8)))?;
    (mejor.1 >= 3).then_some(mejor.0)
}

fn convertir(t: &Tabla, origen: &str) -> Result<Option<(Hoja, Libro)>, ErrorLectura> {
    // El encabezado: el primer renglón (de los primeros 10) con al menos dos títulos conocidos.
    let todas: Vec<&Col> = PEDIDOS.iter().chain(INVENTARIO.iter()).chain(RECETAS.iter()).collect();
    let es_titulo = |s: &String| {
        let n = normalizar(s);
        !n.is_empty() && todas.iter().any(|c| c.sinonimos.contains(&n.as_str()))
    };
    let pos = t.filas.iter().take(10).position(|(_, f)| f.iter().filter(|s| es_titulo(s)).count() >= 2);
    let por_nombre = hoja_por_nombre(&t.nombre).or_else(|| hoja_por_nombre(origen));
    let Some(pos) = pos else {
        // Hoja con nombre reconocible pero sin encabezados: decir qué falta. Si está vacía, se ignora.
        return match por_nombre {
            Some(h) if t.filas.iter().any(|(_, f)| f.iter().any(|s| !s.trim().is_empty())) => Err(ErrorLectura::Columnas {
                hoja: h,
                nombre_hoja: t.nombre.clone(),
                faltan: columnas(h).iter().filter(|c| c.requerida).map(|c| c.nombre).collect(),
                encontradas: Vec::new(),
            }),
            _ => Ok(None),
        };
    };
    let enc = &t.filas[pos].1;
    let hoja = match (hoja_por_encabezados(enc), por_nombre) {
        (Some(h), _) => h,
        (None, Some(h)) => h,
        (None, None) => return Ok(None),
    };
    let cols = columnas(hoja);
    let mapa = mapear(enc, cols);
    let faltan: Vec<&'static str> = cols.iter().zip(&mapa).filter(|(c, m)| c.requerida && m.is_none()).map(|(c, _)| c.nombre).collect();
    if !faltan.is_empty() {
        return Err(ErrorLectura::Columnas {
            hoja,
            nombre_hoja: t.nombre.clone(),
            faltan,
            encontradas: enc.iter().filter(|e| !e.trim().is_empty()).map(|e| e.trim().to_string()).collect(),
        });
    }
    let vacio = String::new();
    let mut libro = Libro { hojas: vec![hoja], ..Default::default() };
    for (renglon, f) in &t.filas[pos + 1..] {
        if f.iter().all(|s| s.trim().is_empty()) {
            continue;
        }
        let v = |i: usize| -> String { mapa[i].and_then(|j| f.get(j)).unwrap_or(&vacio).trim().to_string() };
        let renglon = *renglon;
        match hoja {
            Hoja::Pedidos => libro.pedidos.push(Pedido { renglon, folio: v(0), fecha: v(1), unidad: v(2), clave: v(3), descripcion: v(4), cantidad: v(5) }),
            Hoja::Inventario => libro.inventario.push(Lote { renglon, clave: v(0), descripcion: v(1), lote: v(2), caducidad: v(3), existencia: v(4), minimo: v(5) }),
            Hoja::Recetas => libro.recetas.push(Receta { renglon, folio: v(0), fecha: v(1), unidad: v(2), nivel: v(3), clave: v(4), recetadas: v(5), surtidas: v(6) }),
        }
    }
    Ok(Some((hoja, libro)))
}

/// Junta las hojas de varios archivos; si una hoja viene dos veces, gana la última.
pub fn juntar(base: &mut Libro, otro: Libro) {
    for h in otro.hojas {
        match h {
            Hoja::Pedidos => base.pedidos = otro.pedidos.clone(),
            Hoja::Inventario => base.inventario = otro.inventario.clone(),
            Hoja::Recetas => base.recetas = otro.recetas.clone(),
        }
        if !base.hojas.contains(&h) {
            base.hojas.push(h);
        }
    }
}

/// Lee un archivo (.xlsx o .csv) por su contenido, no solo por su nombre.
pub fn leer_archivo(nombre: &str, bytes: &[u8]) -> Result<Libro, ErrorLectura> {
    let tablas = if bytes.starts_with(b"PK") {
        tablas_xlsx(bytes)?
    } else if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Err(ErrorLectura::Formato("Es un Excel antiguo (.xls), y aquí se lee el formato nuevo.".into()));
    } else if bytes.starts_with(b"%PDF") || bytes.iter().take(512).any(|&b| b == 0) {
        return Err(ErrorLectura::Formato(format!("«{nombre}» no es un Excel ni un CSV.")));
    } else {
        let filas = partir_csv(&decodificar(bytes)).into_iter().enumerate().map(|(i, f)| (i as u32 + 1, f)).collect();
        vec![Tabla { nombre: String::new(), filas }]
    };
    let mut libro = Libro::default();
    for t in &tablas {
        if let Some((_, l)) = convertir(t, nombre)? {
            juntar(&mut libro, l);
        }
    }
    if libro.hojas.is_empty() {
        return Err(ErrorLectura::SinHojas);
    }
    libro.hojas.sort();
    Ok(libro)
}
