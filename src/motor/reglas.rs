//! Revisión de captura: cada renglón contra las siete reglas. Lo que pasa limpio sale con tipos
//! (fecha, piezas) para los cálculos de abasto; lo que no, sale como hallazgo con qué pasó y cómo corregirlo.

use super::catalogo::{normalizar_unidad, Catalogo, Insumo, Unidad};
use super::datos::{Hoja, Libro};
use super::fecha::{Fecha, FechaMala};
use super::texto::{miles, normalizar};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Regla {
    ClaveFormato,
    ClaveDesconocida,
    UnidadNoAlta,
    Duplicado,
    Cantidad,
    Fecha,
    CaducidadVencida,
}

impl Regla {
    pub const TODAS: [Regla; 7] = [
        Regla::CaducidadVencida,
        Regla::Duplicado,
        Regla::Cantidad,
        Regla::ClaveFormato,
        Regla::ClaveDesconocida,
        Regla::UnidadNoAlta,
        Regla::Fecha,
    ];

    pub fn titulo(self) -> &'static str {
        match self {
            Regla::ClaveFormato => "Clave mal escrita",
            Regla::ClaveDesconocida => "Clave que no está en el catálogo",
            Regla::UnidadNoAlta => "Unidad médica no dada de alta",
            Regla::Duplicado => "Pedido duplicado (mismo folio y clave)",
            Regla::Cantidad => "Cantidad en cero, negativa o fuera de lo normal",
            Regla::Fecha => "Fecha imposible",
            Regla::CaducidadVencida => "Lote caducado contado como existencia",
        }
    }

    /// Por qué importa, en una línea.
    pub fn por_que(self) -> &'static str {
        match self {
            Regla::ClaveFormato => "Una clave mal escrita no cruza con el catálogo ni con el inventario: la pieza se queda sin surtir.",
            Regla::ClaveDesconocida => "Si la clave no existe en el catálogo no se puede remisionar ni comprobar lo surtido.",
            Regla::UnidadNoAlta => "Lo surtido a un nombre mal escrito no cuadra en la remisión ni en el indicador de esa unidad.",
            Regla::Duplicado => "Se surtiría dos veces la misma clave de la misma orden de suministro.",
            Regla::Cantidad => "Una cantidad mal capturada mueve todo el cálculo de lo pendiente por surtir.",
            Regla::Fecha => "Sin una fecha real el renglón no entra en el reporte del periodo.",
            Regla::CaducidadVencida => "Esas piezas no se pueden surtir: inflan la existencia y esconden el faltante.",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hallazgo {
    pub regla: Regla,
    pub hoja: Hoja,
    pub renglon: u32,
    /// «Folio PED-00123», «Lote B2611», «Receta R-0001».
    pub referencia: String,
    pub que: String,
    pub como: String,
    /// Fecha del renglón si se pudo leer (para filtrar el reporte por periodo).
    pub fecha: Option<Fecha>,
    /// La columna donde está el problema («Clave», «Caducidad», «Piezas surtidas»…).
    pub campo: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PedidoOk {
    pub folio: String,
    pub fecha: Fecha,
    pub unidad: String,
    pub clave: String,
    pub cantidad: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoteOk {
    pub clave: String,
    pub lote: String,
    pub caducidad: Fecha,
    pub existencia: i64,
    pub minimo: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecetaOk {
    pub folio: String,
    pub fecha: Fecha,
    pub unidad: String,
    pub nivel: u8,
    pub clave: String,
    pub recetadas: i64,
    pub surtidas: i64,
}

#[derive(Clone, Debug)]
pub struct Revision {
    pub hallazgos: Vec<Hallazgo>,
    pub renglones: usize,
    pub renglones_con_error: usize,
    pub pedidos: Vec<PedidoOk>,
    pub lotes: Vec<LoteOk>,
    pub recetas: Vec<RecetaOk>,
    pub catalogo: Catalogo,
    pub hoy: Fecha,
}

impl Revision {
    pub fn de(&self, r: Regla) -> impl Iterator<Item = &Hallazgo> {
        self.hallazgos.iter().filter(move |h| h.regla == r)
    }
}

/// `000.000.0000.00`: 12 dígitos en grupos de 3, 3, 4 y 2 separados por punto.
pub fn clave_valida(c: &str) -> bool {
    let b = c.as_bytes();
    b.len() == 15
        && b.iter().enumerate().all(|(i, &x)| if matches!(i, 3 | 7 | 12) { x == b'.' } else { x.is_ascii_digit() })
}

/// Lo que probablemente quisieron escribir: los 12 dígitos acomodados (letra O por cero, l/I por uno).
pub fn clave_arreglada(c: &str) -> Option<String> {
    let d: String = c
        .chars()
        .filter_map(|ch| match ch {
            '0'..='9' => Some(ch),
            'O' | 'o' => Some('0'),
            'l' | 'I' => Some('1'),
            _ => None,
        })
        .collect();
    // Excel guarda «010000010400» como número y le quita el cero de enfrente.
    let d = if d.len() == 11 && c.bytes().all(|b| b.is_ascii_digit()) { format!("0{d}") } else { d };
    (d.len() == 12).then(|| format!("{}.{}.{}.{}", &d[0..3], &d[3..6], &d[6..10], &d[10..12]))
}

#[derive(Debug, PartialEq)]
pub enum PiezasMalas {
    Vacia,
    NoEsEntero,
}

/// Piezas enteras. Acepta «1,200» y «12.0» (así llegan algunos números de Excel).
pub fn leer_piezas(s: &str) -> Result<i64, PiezasMalas> {
    let t = s.trim();
    if t.is_empty() {
        return Err(PiezasMalas::Vacia);
    }
    let sin_comas: String = t.chars().filter(|&c| c != ',' && c != ' ').collect();
    let entero = sin_comas.strip_suffix(".0").or_else(|| sin_comas.strip_suffix(".00")).unwrap_or(&sin_comas);
    entero.parse::<i64>().map_err(|_| PiezasMalas::NoEsEntero)
}

fn leer_nivel(s: &str) -> Option<u8> {
    let n = normalizar(s);
    let n = n.as_str();
    if n.starts_with('1') || n.starts_with("prim") || n == "i" {
        Some(1)
    } else if n.starts_with('2') || n.starts_with("seg") || n == "ii" {
        Some(2)
    } else {
        None
    }
}

/// Catálogo para un archivo que no trae el suyo: el de ejemplo más las claves de su inventario y las
/// unidades que aparecen 3 veces o más (si no son un dedazo de otra que ya conocemos).
pub fn deducir_catalogo(libro: &Libro, base: &Catalogo) -> Catalogo {
    let mut insumos: Vec<Insumo> = base.insumos.clone();
    let mut vistas: HashSet<String> = insumos.iter().map(|i| i.clave.clone()).collect();
    for l in &libro.inventario {
        let c = l.clave.trim();
        if clave_valida(c) && vistas.insert(c.to_string()) {
            insumos.push(Insumo { clave: c.to_string(), descripcion: l.descripcion.trim().to_string(), tipico: 0, medicamento: c.starts_with("010.") });
        }
    }
    let mut cuenta: HashMap<&str, (usize, Option<u8>)> = HashMap::new();
    for p in &libro.pedidos {
        cuenta.entry(p.unidad.trim()).or_default().0 += 1;
    }
    for r in &libro.recetas {
        let e = cuenta.entry(r.unidad.trim()).or_default();
        e.0 += 1;
        if e.1.is_none() {
            e.1 = leer_nivel(&r.nivel);
        }
    }
    let mut candidatas: Vec<(&str, usize, Option<u8>)> = cuenta.into_iter().filter(|(n, _)| !n.is_empty()).map(|(n, (c, v))| (n, c, v)).collect();
    // Las más frecuentes primero: un dedazo raro nunca le gana a la forma de siempre.
    candidatas.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let mut unidades: Vec<Unidad> = base.unidades.clone();
    for (nombre, veces, nivel) in candidatas {
        if veces < 3 || unidades.iter().any(|u| u.nombre == nombre) {
            continue;
        }
        let parcial = Catalogo::nuevo(unidades.clone(), Vec::new(), true);
        if parcial.unidad_parecida(nombre).is_some() {
            continue;
        }
        let nivel = nivel.unwrap_or(if normalizar_unidad(nombre).contains("hospital") { 2 } else { 1 });
        unidades.push(Unidad { nombre: nombre.to_string(), nivel });
    }
    Catalogo::nuevo(unidades, insumos, true)
}

struct Revisor<'a> {
    cat: &'a Catalogo,
    hoy: Fecha,
    hallazgos: Vec<Hallazgo>,
}

impl Revisor<'_> {
    fn anotar(&mut self, regla: Regla, hoja: Hoja, renglon: u32, referencia: &str, fecha: Option<Fecha>, que: String, como: String) {
        let campo = match (regla, hoja) {
            (Regla::ClaveFormato | Regla::ClaveDesconocida, _) => "Clave",
            (Regla::UnidadNoAlta, _) => "Unidad médica",
            (Regla::Duplicado, _) => "Folio y clave",
            (Regla::Cantidad, Hoja::Pedidos) => "Cantidad",
            (Regla::Cantidad, Hoja::Inventario) => "Existencia",
            (Regla::Cantidad, Hoja::Recetas) => "Piezas surtidas",
            (Regla::Fecha, Hoja::Inventario) => "Caducidad",
            (Regla::Fecha, _) => "Fecha",
            (Regla::CaducidadVencida, _) => "Caducidad y existencia",
        };
        self.hallazgos.push(Hallazgo { regla, hoja, renglon, referencia: referencia.to_string(), que, como, fecha, campo });
    }

    /// Corrige la columna del último hallazgo cuando no es la de siempre.
    fn en_campo(&mut self, campo: &'static str) {
        if let Some(h) = self.hallazgos.last_mut() {
            h.campo = campo;
        }
    }

    /// Fecha de captura (pedido o receta): existe, no es futura ni de otro siglo.
    fn fecha(&mut self, hoja: Hoja, renglon: u32, refe: &str, texto: &str) -> Option<Fecha> {
        let (que, como) = match Fecha::leer(texto) {
            Ok(f) if f > self.hoy => (
                format!("La fecha {} todavía no llega.", f.larga()),
                format!("Revisa el año o el mes: hoy es {}.", self.hoy.larga()),
            ),
            Ok(f) if f.ymd().0 < 2000 => (format!("La fecha {} es demasiado antigua.", f.larga()), "Revisa el año: parece mal capturado.".to_string()),
            Ok(f) => return Some(f),
            Err(FechaMala::Vacia) => ("El renglón no trae fecha.".to_string(), "Captura la fecha de la orden de suministro o de la receta.".to_string()),
            Err(FechaMala::NoExiste) => (format!("La fecha «{}» no existe en el calendario.", texto.trim()), "Corrígela con la fecha del documento.".to_string()),
            Err(FechaMala::NoEntiendo) => (format!("No se entiende la fecha «{}».", texto.trim()), "Escríbela como día/mes/año, por ejemplo 15/11/2026.".to_string()),
        };
        self.anotar(Regla::Fecha, hoja, renglon, refe, None, que, como);
        None
    }

    /// Clave con forma correcta y que exista en el catálogo.
    fn clave(&mut self, hoja: Hoja, renglon: u32, refe: &str, fecha: Option<Fecha>, clave: &str, descripcion: &str) -> bool {
        let c = clave.trim();
        if c.is_empty() {
            self.anotar(Regla::ClaveFormato, hoja, renglon, refe, fecha, "El renglón no trae clave.".into(), "Captura la clave del insumo (12 dígitos, como 010.000.0104.00).".into());
            return false;
        }
        if !clave_valida(c) {
            let como = match clave_arreglada(c) {
                Some(a) => match self.cat.insumo(&a) {
                    Some(i) => format!("Escríbela «{a}» ({}).", i.descripcion),
                    None => format!("Con la forma correcta sería «{a}»; confírmala contra el catálogo."),
                },
                None => "Son 12 dígitos en grupos de 3, 3, 4 y 2 separados por punto: 010.000.0104.00.".into(),
            };
            self.anotar(Regla::ClaveFormato, hoja, renglon, refe, fecha, format!("La clave «{c}» no tiene la forma 000.000.0000.00."), como);
            return false;
        }
        if self.cat.insumo(c).is_none() {
            let como = match self.cat.insumo_por_descripcion(descripcion) {
                Some(i) => format!("Por la descripción debe ser «{}» ({}). Corrígela.", i.clave, i.descripcion),
                None => "Confírmala con compras o dala de alta en el catálogo antes de surtirla.".into(),
            };
            self.anotar(Regla::ClaveDesconocida, hoja, renglon, refe, fecha, format!("La clave «{c}» está bien escrita pero no existe en el catálogo."), como);
            return false;
        }
        true
    }

    fn unidad(&mut self, hoja: Hoja, renglon: u32, refe: &str, fecha: Option<Fecha>, unidad: &str) -> Option<u8> {
        let u = unidad.trim();
        if let Some(x) = self.cat.unidad(u) {
            return Some(x.nivel);
        }
        let (que, como) = if u.is_empty() {
            ("El renglón no dice a qué unidad médica va.".to_string(), "Captura la unidad médica tal como está dada de alta.".to_string())
        } else {
            let como = match self.cat.unidad_parecida(u) {
                Some(x) => format!("Escríbela igual que en el catálogo: «{}».", x.nombre),
                None => "Confirma el nombre con la unidad o dala de alta antes de surtirle.".to_string(),
            };
            (format!("«{u}» no está dada de alta como unidad médica."), como)
        };
        self.anotar(Regla::UnidadNoAlta, hoja, renglon, refe, fecha, que, como);
        None
    }

    fn piezas(&mut self, hoja: Hoja, renglon: u32, refe: &str, fecha: Option<Fecha>, campo: &str, texto: &str) -> Option<i64> {
        let r = self.piezas_sin_campo(hoja, renglon, refe, fecha, campo, texto);
        if r.is_none() && campo == "piezas recetadas" {
            self.en_campo("Piezas recetadas");
        }
        r
    }

    fn piezas_sin_campo(&mut self, hoja: Hoja, renglon: u32, refe: &str, fecha: Option<Fecha>, campo: &str, texto: &str) -> Option<i64> {
        match leer_piezas(texto) {
            Ok(n) => Some(n),
            Err(PiezasMalas::Vacia) => {
                self.anotar(Regla::Cantidad, hoja, renglon, refe, fecha, format!("Falta {campo}."), "Captura las piezas en número entero.".into());
                None
            }
            Err(PiezasMalas::NoEsEntero) => {
                self.anotar(
                    Regla::Cantidad,
                    hoja,
                    renglon,
                    refe,
                    fecha,
                    format!("«{}» no es un número entero de piezas ({campo}).", texto.trim()),
                    "Captura piezas enteras, sin letras ni decimales.".into(),
                );
                None
            }
        }
    }
}

fn mediana(v: &mut [i64]) -> i64 {
    if v.is_empty() {
        return 0;
    }
    v.sort_unstable();
    v[v.len() / 2]
}

/// Revisa todo el libro. `cat` es el catálogo contra el que se compara (el de ejemplo o el deducido).
pub fn revisar(libro: &Libro, cat: &Catalogo, hoy: Fecha) -> Revision {
    let mut r = Revisor { cat, hoy, hallazgos: Vec::new() };
    let mut pedidos = Vec::with_capacity(libro.pedidos.len());
    let mut lotes = Vec::with_capacity(libro.inventario.len());
    let mut recetas = Vec::with_capacity(libro.recetas.len());

    // Lo normal de cada clave (mediana de piezas por renglón), para notar un cero de más.
    let mut por_clave: HashMap<&str, Vec<i64>> = HashMap::new();
    for p in &libro.pedidos {
        if let Ok(n) = leer_piezas(&p.cantidad) {
            if n > 0 {
                por_clave.entry(p.clave.trim()).or_default().push(n);
            }
        }
    }
    let normal: HashMap<&str, i64> = por_clave.iter_mut().map(|(c, v)| (*c, mediana(v))).collect();

    let mut vistos: HashMap<(String, &str), u32> = HashMap::new();
    for p in &libro.pedidos {
        let antes = r.hallazgos.len();
        let refe = format!("Folio {}", p.folio.trim());
        let fecha = r.fecha(Hoja::Pedidos, p.renglon, &refe, &p.fecha);
        r.unidad(Hoja::Pedidos, p.renglon, &refe, fecha, &p.unidad);
        r.clave(Hoja::Pedidos, p.renglon, &refe, fecha, &p.clave, &p.descripcion);
        let folio = p.folio.trim().to_uppercase();
        if !folio.is_empty() && !p.clave.trim().is_empty() {
            if let Some(&primero) = vistos.get(&(folio.clone(), p.clave.trim())) {
                r.anotar(
                    Regla::Duplicado,
                    Hoja::Pedidos,
                    p.renglon,
                    &refe,
                    fecha,
                    format!("El folio {} ya trae la clave {} en el renglón {primero}.", p.folio.trim(), p.clave.trim()),
                    "Si es la misma orden, borra este renglón; si son piezas adicionales, súmalas en un solo renglón.".into(),
                );
            } else {
                vistos.insert((folio, p.clave.trim()), p.renglon);
            }
        }
        if let Some(n) = r.piezas(Hoja::Pedidos, p.renglon, &refe, fecha, "la cantidad", &p.cantidad) {
            let tipico = normal.get(p.clave.trim()).copied().unwrap_or(0);
            if n == 0 {
                r.anotar(Regla::Cantidad, Hoja::Pedidos, p.renglon, &refe, fecha, "La cantidad está en cero.".into(), "Captura las piezas pedidas o borra el renglón.".into());
            } else if n < 0 {
                r.anotar(
                    Regla::Cantidad,
                    Hoja::Pedidos,
                    p.renglon,
                    &refe,
                    fecha,
                    format!("La cantidad es negativa ({}).", miles(n)),
                    "Las devoluciones van aparte: aquí captura las piezas pedidas, en positivo.".into(),
                );
            } else if (tipico > 0 && n > tipico * 10 && n > 100) || n > 1_000_000 {
                // ¿Cuántos ceros sobran para que quede en lo normal?
                let (mut m, mut ceros) = (n, 0);
                while m % 10 == 0 && m > tipico * 3 {
                    m /= 10;
                    ceros += 1;
                }
                let como = if tipico > 0 && ceros > 0 && m <= tipico * 3 {
                    let sobra = if ceros == 1 { "sobra un cero".to_string() } else { format!("sobran {ceros} ceros") };
                    format!("Confírmala con la unidad: parece que {sobra} (¿eran {}?).", miles(m))
                } else {
                    "Confírmala con la unidad antes de surtir.".to_string()
                };
                let que = if tipico > 0 {
                    format!("Se pidieron {} piezas; esta clave normalmente lleva {}.", miles(n), miles(tipico))
                } else {
                    format!("Se pidieron {} piezas: es fuera de lo normal.", miles(n))
                };
                r.anotar(Regla::Cantidad, Hoja::Pedidos, p.renglon, &refe, fecha, que, como);
            }
            if r.hallazgos.len() == antes {
                if let Some(f) = fecha {
                    pedidos.push(PedidoOk { folio: p.folio.trim().to_string(), fecha: f, unidad: p.unidad.trim().to_string(), clave: p.clave.trim().to_string(), cantidad: n });
                }
            }
        }
    }

    for l in &libro.inventario {
        let antes = r.hallazgos.len();
        let refe = format!("Lote {}", l.lote.trim());
        let clave_ok = r.clave(Hoja::Inventario, l.renglon, &refe, None, &l.clave, &l.descripcion);
        let cad = match Fecha::leer(&l.caducidad) {
            Ok(f) => Some(f),
            Err(e) => {
                let que = match e {
                    FechaMala::Vacia => "El lote no trae caducidad.".to_string(),
                    _ => format!("La caducidad «{}» no es una fecha real.", l.caducidad.trim()),
                };
                r.anotar(Regla::Fecha, Hoja::Inventario, l.renglon, &refe, None, que, "Cópiala del empaque del lote (día/mes/año).".into());
                None
            }
        };
        let existencia = r.piezas(Hoja::Inventario, l.renglon, &refe, None, "la existencia", &l.existencia);
        if let Some(e) = existencia {
            if e < 0 {
                r.anotar(
                    Regla::Cantidad,
                    Hoja::Inventario,
                    l.renglon,
                    &refe,
                    None,
                    format!("La existencia es negativa ({}).", miles(e)),
                    "Haz el conteo físico del lote y captura las piezas que hay.".into(),
                );
            }
        }
        if let (Some(c), Some(e)) = (cad, existencia) {
            if c < hoy && e > 0 {
                r.anotar(
                    Regla::CaducidadVencida,
                    Hoja::Inventario,
                    l.renglon,
                    &refe,
                    None,
                    format!("El lote {} caducó el {} y sigue contando {} piezas como existencia.", l.lote.trim(), c.larga(), miles(e)),
                    "Sácalo de la existencia disponible y pásalo a merma o destino final.".into(),
                );
            }
        }
        if r.hallazgos.len() == antes && clave_ok {
            if let (Some(c), Some(e)) = (cad, existencia) {
                let minimo = leer_piezas(&l.minimo).unwrap_or(0).max(0);
                lotes.push(LoteOk { clave: l.clave.trim().to_string(), lote: l.lote.trim().to_string(), caducidad: c, existencia: e, minimo });
            }
        }
    }

    for x in &libro.recetas {
        let antes = r.hallazgos.len();
        let refe = format!("Receta {}", x.folio.trim());
        let fecha = r.fecha(Hoja::Recetas, x.renglon, &refe, &x.fecha);
        let nivel_unidad = r.unidad(Hoja::Recetas, x.renglon, &refe, fecha, &x.unidad);
        r.clave(Hoja::Recetas, x.renglon, &refe, fecha, &x.clave, "");
        let rec = r.piezas(Hoja::Recetas, x.renglon, &refe, fecha, "piezas recetadas", &x.recetadas);
        let sur = r.piezas(Hoja::Recetas, x.renglon, &refe, fecha, "piezas surtidas", &x.surtidas);
        if let (Some(a), Some(b)) = (rec, sur) {
            if a <= 0 {
                r.anotar(Regla::Cantidad, Hoja::Recetas, x.renglon, &refe, fecha, format!("La receta dice {} piezas recetadas.", miles(a)), "Captura las piezas que indica la receta (1 o más).".into());
                r.en_campo("Piezas recetadas");
            } else if b < 0 {
                r.anotar(Regla::Cantidad, Hoja::Recetas, x.renglon, &refe, fecha, format!("Las piezas surtidas son negativas ({}).", miles(b)), "Si no se surtió nada, captura 0: cuenta como receta negada.".into());
            } else if b > a {
                r.anotar(
                    Regla::Cantidad,
                    Hoja::Recetas,
                    x.renglon,
                    &refe,
                    fecha,
                    format!("Se surtieron {} piezas de {} recetadas.", miles(b), miles(a)),
                    "No se puede surtir más de lo recetado: corrige las piezas surtidas.".into(),
                );
            }
            if r.hallazgos.len() == antes {
                if let Some(f) = fecha {
                    let nivel = leer_nivel(&x.nivel).or(nivel_unidad).unwrap_or(0);
                    recetas.push(RecetaOk { folio: x.folio.trim().to_string(), fecha: f, unidad: x.unidad.trim().to_string(), nivel, clave: x.clave.trim().to_string(), recetadas: a, surtidas: b });
                }
            }
        }
    }

    let renglones_con_error = r.hallazgos.iter().map(|h| (h.hoja, h.renglon)).collect::<HashSet<_>>().len();
    Revision { hallazgos: r.hallazgos, renglones: libro.renglones(), renglones_con_error, pedidos, lotes, recetas, catalogo: cat.clone(), hoy }
}
