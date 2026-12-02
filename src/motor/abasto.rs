//! Abasto: lo pedido contra la existencia por clave, los lotes por caducar y el surtimiento de recetas
//! (completas, parciales y negadas) por unidad médica y nivel.

use super::fecha::Fecha;
use super::reglas::Revision;
use std::collections::HashMap;

/// Meta de referencia de recetas surtidas completas (verde) y umbral crítico (rojo).
pub const META_RECETAS: f64 = 0.84;
pub const CRITICO_RECETAS: f64 = 0.756;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Semaforo {
    Rojo,
    Ambar,
    Verde,
}

impl Semaforo {
    pub fn nombre(self) -> &'static str {
        match self {
            Semaforo::Rojo => "Rojo",
            Semaforo::Ambar => "Ámbar",
            Semaforo::Verde => "Verde",
        }
    }
    pub fn css(self) -> &'static str {
        match self {
            Semaforo::Rojo => "rojo",
            Semaforo::Ambar => "ambar",
            Semaforo::Verde => "verde",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClaveAbasto {
    pub clave: String,
    pub descripcion: String,
    pub pedido: i64,
    pub existencia: i64,
    pub minimo: i64,
    /// Piezas pedidas que la existencia no alcanza a cubrir.
    pub pendiente: i64,
    /// Para cubrir lo pedido y quedar en el mínimo.
    pub sugerido: i64,
    pub semaforo: Semaforo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Alerta {
    /// Caduca en 30 días o menos.
    Dias30,
    /// Caduca en 90 días o menos.
    Dias90,
    /// Le quedan menos de 9 meses: con la regla de referencia no se recibiría.
    NoSeRecibe,
    /// Le quedan menos de 12 meses: se recibe con carta de canje.
    Canje,
}

impl Alerta {
    pub const TODAS: [Alerta; 4] = [Alerta::Dias30, Alerta::Dias90, Alerta::NoSeRecibe, Alerta::Canje];
    pub fn titulo(self) -> &'static str {
        match self {
            Alerta::Dias30 => "Caduca en 30 días o menos",
            Alerta::Dias90 => "Caduca en 90 días o menos",
            Alerta::NoSeRecibe => "Menos de 9 meses de vida: no se recibe",
            Alerta::Canje => "Menos de 12 meses de vida: carta de canje",
        }
    }
    pub fn corto(self) -> &'static str {
        match self {
            Alerta::Dias30 => "≤ 30 días",
            Alerta::Dias90 => "≤ 90 días",
            Alerta::NoSeRecibe => "< 9 meses",
            Alerta::Canje => "< 12 meses",
        }
    }
    pub fn consejo(self) -> &'static str {
        match self {
            Alerta::Dias30 => "Surte estos lotes primero o gestiona su canje ya.",
            Alerta::Dias90 => "Dales salida antes que los lotes nuevos (primero en caducar, primero en salir).",
            Alerta::NoSeRecibe => "Regla de referencia: si un lote así llega en una remisión, no se recibe.",
            Alerta::Canje => "Regla de referencia: si un lote así llega, se recibe solo con carta de canje.",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoteAlerta {
    pub clave: String,
    pub descripcion: String,
    pub lote: String,
    pub caducidad: Fecha,
    pub dias: i32,
    pub piezas: i64,
    pub alerta: Alerta,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Surtimiento {
    pub nombre: String,
    pub nivel: u8,
    pub completas: usize,
    pub parciales: usize,
    pub negadas: usize,
}

impl Surtimiento {
    pub fn total(&self) -> usize {
        self.completas + self.parciales + self.negadas
    }
    pub fn pct(&self) -> f64 {
        if self.total() == 0 {
            0.0
        } else {
            self.completas as f64 / self.total() as f64
        }
    }
    pub fn semaforo(&self) -> Semaforo {
        semaforo_recetas(self.pct())
    }
}

pub fn semaforo_recetas(p: f64) -> Semaforo {
    if p >= META_RECETAS {
        Semaforo::Verde
    } else if p <= CRITICO_RECETAS {
        Semaforo::Rojo
    } else {
        Semaforo::Ambar
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Periodo {
    Dia,
    Semana,
    Mes,
}

impl Periodo {
    pub fn nombre(self) -> &'static str {
        match self {
            Periodo::Dia => "Día",
            Periodo::Semana => "Semana",
            Periodo::Mes => "Mes",
        }
    }
    pub fn archivo(self) -> &'static str {
        match self {
            Periodo::Dia => "dia",
            Periodo::Semana => "semana",
            Periodo::Mes => "mes",
        }
    }
    /// Último día, últimos 7 o últimos 30 días que terminan en `ultimo`.
    pub fn rango(self, ultimo: Fecha) -> (Fecha, Fecha) {
        let n = match self {
            Periodo::Dia => 0,
            Periodo::Semana => 6,
            Periodo::Mes => 29,
        };
        (ultimo.mas_dias(-n), ultimo)
    }
}

/// «1 dic 2026» o «Del 25 nov al 1 dic 2026».
pub fn rango_texto((a, b): (Fecha, Fecha)) -> String {
    if a == b {
        b.larga()
    } else if a.ymd().0 == b.ymd().0 {
        format!("Del {} al {}", a.corta(), b.larga())
    } else {
        format!("Del {} al {}", a.larga(), b.larga())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tablero {
    pub claves: Vec<ClaveAbasto>,
    pub lotes: Vec<LoteAlerta>,
    pub por_unidad: Vec<Surtimiento>,
    pub por_nivel: Vec<Surtimiento>,
    pub total: Surtimiento,
    /// Clave que más recetas deja sin surtir completas: (clave, descripción, recetas).
    pub peor_clave: Option<(String, String, usize)>,
    pub rango: Option<(Fecha, Fecha)>,
    pub pedidos: usize,
}

impl Tablero {
    pub fn cuenta(&self, s: Semaforo) -> usize {
        self.claves.iter().filter(|c| c.semaforo == s).count()
    }
    pub fn alertas(&self, a: Alerta) -> impl Iterator<Item = &LoteAlerta> {
        self.lotes.iter().filter(move |l| l.alerta == a)
    }
}

/// La fecha más reciente con pedidos o recetas válidos (para armar el periodo del reporte).
pub fn ultima_fecha(rev: &Revision) -> Fecha {
    rev.pedidos.iter().map(|p| p.fecha).chain(rev.recetas.iter().map(|r| r.fecha)).max().unwrap_or(rev.hoy)
}

pub fn calcular(rev: &Revision, rango: Option<(Fecha, Fecha)>) -> Tablero {
    let dentro = |f: Fecha| rango.map_or(true, |(a, b)| f >= a && f <= b);
    let hoy = rev.hoy;
    let cat = &rev.catalogo;

    // Existencia útil (sin caducados) y mínimo por clave.
    let mut exis: HashMap<&str, (i64, i64)> = HashMap::new();
    for l in &rev.lotes {
        let e = exis.entry(l.clave.as_str()).or_default();
        if l.caducidad >= hoy {
            e.0 += l.existencia;
        }
        e.1 = e.1.max(l.minimo);
    }
    let mut pedido: HashMap<&str, i64> = HashMap::new();
    let mut pedidos = 0;
    for p in rev.pedidos.iter().filter(|p| dentro(p.fecha)) {
        *pedido.entry(p.clave.as_str()).or_default() += p.cantidad;
        pedidos += 1;
    }
    let mut todas: Vec<&str> = exis.keys().chain(pedido.keys()).copied().collect();
    todas.sort_unstable();
    todas.dedup();
    let mut claves: Vec<ClaveAbasto> = todas
        .into_iter()
        .map(|c| {
            let (existencia, minimo) = exis.get(c).copied().unwrap_or((0, 0));
            let pedido = pedido.get(c).copied().unwrap_or(0);
            let semaforo = if existencia < pedido {
                Semaforo::Rojo
            } else if existencia - pedido < minimo {
                Semaforo::Ambar
            } else {
                Semaforo::Verde
            };
            ClaveAbasto {
                clave: c.to_string(),
                descripcion: cat.descripcion(c),
                pedido,
                existencia,
                minimo,
                pendiente: (pedido - existencia).max(0),
                sugerido: (pedido + minimo - existencia).max(0),
                semaforo,
            }
        })
        .collect();
    claves.sort_by(|a, b| a.semaforo.cmp(&b.semaforo).then(b.sugerido.cmp(&a.sugerido)).then(a.clave.cmp(&b.clave)));

    // Caducidades: cada lote vigente en su alerta más urgente.
    let (m9, m12) = (hoy.mas_meses(9), hoy.mas_meses(12));
    let mut lotes: Vec<LoteAlerta> = rev
        .lotes
        .iter()
        .filter(|l| l.existencia > 0 && l.caducidad >= hoy)
        .filter_map(|l| {
            let dias = l.caducidad.0 - hoy.0;
            let alerta = if dias <= 30 {
                Alerta::Dias30
            } else if dias <= 90 {
                Alerta::Dias90
            } else if l.caducidad < m9 {
                Alerta::NoSeRecibe
            } else if l.caducidad < m12 {
                Alerta::Canje
            } else {
                return None;
            };
            Some(LoteAlerta { clave: l.clave.clone(), descripcion: cat.descripcion(&l.clave), lote: l.lote.clone(), caducidad: l.caducidad, dias, piezas: l.existencia, alerta })
        })
        .collect();
    lotes.sort_by(|a, b| a.caducidad.cmp(&b.caducidad).then(a.clave.cmp(&b.clave)));

    // Recetas: una receta (folio) es completa si todas sus claves se surtieron completas,
    // negada si no se surtió ninguna pieza, y parcial en otro caso.
    struct Folio<'a> {
        unidad: &'a str,
        nivel: u8,
        recetadas_ok: bool,
        alguna: bool,
        claves_cortas: Vec<&'a str>,
    }
    let mut folios: HashMap<&str, Folio> = HashMap::new();
    let mut orden: Vec<&str> = Vec::new();
    for r in rev.recetas.iter().filter(|r| dentro(r.fecha)) {
        let f = folios.entry(r.folio.as_str()).or_insert_with(|| {
            orden.push(r.folio.as_str());
            Folio { unidad: r.unidad.as_str(), nivel: r.nivel, recetadas_ok: true, alguna: false, claves_cortas: Vec::new() }
        });
        if r.surtidas < r.recetadas {
            f.recetadas_ok = false;
            f.claves_cortas.push(r.clave.as_str());
        }
        if r.surtidas > 0 {
            f.alguna = true;
        }
    }
    let mut unidades: HashMap<&str, Surtimiento> = HashMap::new();
    let mut niveles: [Surtimiento; 2] = [
        Surtimiento { nombre: "1.er nivel (Cuadro Básico)".into(), nivel: 1, ..Default::default() },
        Surtimiento { nombre: "2.º nivel (Catálogo)".into(), nivel: 2, ..Default::default() },
    ];
    let mut total = Surtimiento { nombre: "Todas las unidades".into(), ..Default::default() };
    let mut cortas: HashMap<&str, usize> = HashMap::new();
    for folio in &orden {
        let f = &folios[folio];
        let u = unidades.entry(f.unidad).or_insert_with(|| Surtimiento { nombre: f.unidad.to_string(), nivel: f.nivel, ..Default::default() });
        let sumar = |s: &mut Surtimiento| {
            if f.recetadas_ok {
                s.completas += 1
            } else if !f.alguna {
                s.negadas += 1
            } else {
                s.parciales += 1
            }
        };
        sumar(u);
        sumar(&mut total);
        if (1..=2).contains(&f.nivel) {
            sumar(&mut niveles[f.nivel as usize - 1]);
        }
        for c in &f.claves_cortas {
            *cortas.entry(c).or_default() += 1;
        }
    }
    let mut por_unidad: Vec<Surtimiento> = unidades.into_values().collect();
    por_unidad.sort_by(|a, b| a.pct().total_cmp(&b.pct()).then(a.nombre.cmp(&b.nombre)));
    let peor_clave = cortas.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0))).map(|(c, n)| (c.to_string(), cat.descripcion(c), n));

    Tablero {
        claves,
        lotes,
        por_unidad,
        por_nivel: niveles.into_iter().filter(|n| n.total() > 0).collect(),
        total,
        peor_clave,
        rango,
        pedidos,
    }
}
