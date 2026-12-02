//! Catálogo de EJEMPLO: unidades médicas inventadas e insumos comunes con claves en el formato del
//! Compendio Nacional (GGG.GGG.EEEE.VV). Medicamentos en el grupo 010; el material de curación usa 060
//! solo como ejemplo (no se presume que esas claves sean las oficiales).

use super::texto::normalizar;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Unidad {
    pub nombre: String,
    /// 1 = primer nivel (Cuadro Básico) · 2 = segundo nivel (Catálogo).
    pub nivel: u8,
}

#[derive(Clone, Debug)]
pub struct Insumo {
    pub clave: String,
    pub descripcion: String,
    /// Piezas que suele llevar un renglón de pedido (solo para los datos de ejemplo).
    pub tipico: i64,
    pub medicamento: bool,
}

/// (clave, descripción, piezas típicas por renglón de pedido)
const MEDICAMENTOS: &[(&str, &str, i64)] = &[
    ("010.000.0104.00", "Paracetamol tableta 500 mg, caja con 10", 120),
    ("010.000.0101.00", "Ácido acetilsalicílico tableta 500 mg, caja con 20", 60),
    ("010.000.3407.00", "Naproxeno tableta 250 mg, caja con 30", 60),
    ("010.000.0109.00", "Metamizol sódico solución inyectable 1 g/2 ml, 3 ampolletas", 30),
    ("010.000.5165.00", "Metformina tableta 850 mg, caja con 30", 90),
    ("010.000.1042.00", "Glibenclamida tableta 5 mg, caja con 50", 50),
    ("010.000.1050.00", "Insulina humana NPH 100 UI/ml, frasco ámpula 10 ml", 25),
    ("010.000.1051.00", "Insulina humana regular 100 UI/ml, frasco ámpula 10 ml", 15),
    ("010.000.2501.00", "Enalapril tableta 10 mg, caja con 30", 80),
    ("010.000.0574.00", "Captopril tableta 25 mg, caja con 30", 50),
    ("010.000.2520.00", "Losartán tableta 50 mg, caja con 30", 80),
    ("010.000.0599.00", "Nifedipino cápsula 10 mg, caja con 20", 30),
    ("010.000.2308.00", "Furosemida tableta 40 mg, caja con 20", 30),
    ("010.000.2128.00", "Amoxicilina cápsula 500 mg, caja con 15", 70),
    ("010.000.1903.00", "Trimetoprima con sulfametoxazol tableta 80/400 mg, caja con 20", 40),
    ("010.000.1308.00", "Metronidazol tableta 500 mg, caja con 20", 30),
    ("010.000.5186.00", "Omeprazol cápsula 20 mg, caja con 14", 70),
    ("010.000.1206.00", "Butilhioscina gragea 10 mg, caja con 10", 30),
    ("010.000.0472.00", "Prednisona tableta 5 mg, caja con 20", 25),
    ("010.000.0402.00", "Clorfenamina tableta 4 mg, caja con 20", 30),
    ("010.000.0429.00", "Salbutamol suspensión en aerosol 100 µg, inhalador", 20),
    ("010.000.4241.00", "Dexametasona solución inyectable 8 mg/2 ml, ampolleta", 25),
    ("010.000.1703.00", "Sulfato ferroso tableta 200 mg, caja con 30", 40),
    ("010.000.3623.00", "Electrolitos orales polvo, sobre 27.9 g", 100),
    ("010.000.3608.00", "Cloruro de sodio 0.9 % solución inyectable, bolsa 500 ml", 60),
    ("010.000.3601.00", "Glucosa 5 % solución inyectable, bolsa 1000 ml", 40),
];

const CURACION: &[(&str, &str, i64)] = &[
    ("060.066.0015.00", "Gasa seca 10 × 10 cm, sobre con 2", 400),
    ("060.345.0207.00", "Jeringa desechable 5 ml con aguja 21 G", 300),
    ("060.345.0215.00", "Jeringa desechable 10 ml con aguja 21 G", 200),
    ("060.168.0011.00", "Guante de exploración de látex mediano, caja con 100", 40),
    ("060.168.0029.00", "Guante quirúrgico estéril 7½, par", 120),
    ("060.004.0109.00", "Algodón plisado, rollo de 500 g", 20),
    ("060.088.0021.00", "Cubrebocas tricapa, caja con 50", 30),
    ("060.840.0012.00", "Venda elástica 10 cm × 5 m", 60),
    ("060.909.0106.00", "Tela adhesiva 2.5 cm × 10 m", 40),
    ("060.125.0136.00", "Catéter intravenoso 22 G", 150),
    ("060.345.0039.00", "Equipo para venoclisis normogotero", 120),
    ("060.731.0018.00", "Sonda Foley 16 Fr", 30),
    ("060.456.0013.00", "Torunda de algodón, bolsa con 500", 25),
    ("060.066.0254.00", "Apósito transparente 6 × 7 cm", 100),
];

const UNIDADES: &[(&str, u8)] = &[
    ("Centro de Salud Ejemplo Norte", 1),
    ("Centro de Salud Ejemplo Sur", 1),
    ("Centro de Salud Ejemplo Oriente", 1),
    ("Centro de Salud Ejemplo Poniente", 1),
    ("Centro de Salud Ejemplo Las Lomas", 1),
    ("Centro de Salud Ejemplo San Miguel", 1),
    ("Hospital General Ejemplo Centro", 2),
    ("Hospital General Ejemplo del Valle", 2),
];

#[derive(Clone, Debug)]
pub struct Catalogo {
    pub unidades: Vec<Unidad>,
    pub insumos: Vec<Insumo>,
    por_clave: HashMap<String, usize>,
    por_unidad: HashMap<String, usize>,
    /// Nombre normalizado → índice (para sugerir la unidad bien escrita).
    unidad_norm: Vec<String>,
    /// Si el catálogo se armó a partir del archivo de la persona (sin hoja de catálogo).
    #[cfg_attr(not(test), allow(dead_code))]
    pub deducido: bool,
}

impl Catalogo {
    pub fn ejemplo() -> Catalogo {
        let mut insumos = Vec::new();
        for (c, d, t) in MEDICAMENTOS {
            insumos.push(Insumo { clave: c.to_string(), descripcion: d.to_string(), tipico: *t, medicamento: true });
        }
        for (c, d, t) in CURACION {
            insumos.push(Insumo { clave: c.to_string(), descripcion: d.to_string(), tipico: *t, medicamento: false });
        }
        let unidades = UNIDADES.iter().map(|(n, v)| Unidad { nombre: n.to_string(), nivel: *v }).collect();
        Catalogo::nuevo(unidades, insumos, false)
    }

    pub fn nuevo(unidades: Vec<Unidad>, insumos: Vec<Insumo>, deducido: bool) -> Catalogo {
        let por_clave = insumos.iter().enumerate().map(|(i, x)| (x.clave.clone(), i)).collect();
        let por_unidad = unidades.iter().enumerate().map(|(i, u)| (u.nombre.clone(), i)).collect();
        let unidad_norm = unidades.iter().map(|u| normalizar_unidad(&u.nombre)).collect();
        Catalogo { unidades, insumos, por_clave, por_unidad, unidad_norm, deducido }
    }

    pub fn insumo(&self, clave: &str) -> Option<&Insumo> {
        self.por_clave.get(clave).map(|&i| &self.insumos[i])
    }

    pub fn unidad(&self, nombre: &str) -> Option<&Unidad> {
        self.por_unidad.get(nombre).map(|&i| &self.unidades[i])
    }

    pub fn descripcion(&self, clave: &str) -> String {
        self.insumo(clave).map(|i| i.descripcion.clone()).unwrap_or_default()
    }

    /// La unidad del catálogo que más se parece a lo capturado (abreviaturas y dedazos).
    pub fn unidad_parecida(&self, capturada: &str) -> Option<&Unidad> {
        let n = normalizar_unidad(capturada);
        if n.is_empty() {
            return None;
        }
        let mut mejor: Option<(usize, usize)> = None;
        for (i, u) in self.unidad_norm.iter().enumerate() {
            let d = distancia(&n, u);
            if mejor.map_or(true, |(_, md)| d < md) {
                mejor = Some((i, d));
            }
        }
        let (i, d) = mejor?;
        let tope = (self.unidad_norm[i].chars().count() / 4).max(3);
        (d <= tope).then(|| &self.unidades[i])
    }

    /// El insumo cuya descripción se parece más a la capturada (para sugerir la clave correcta).
    pub fn insumo_por_descripcion(&self, descripcion: &str) -> Option<&Insumo> {
        let palabras: Vec<String> = normalizar(descripcion).split(' ').filter(|p| p.len() > 2).map(str::to_string).collect();
        if palabras.is_empty() {
            return None;
        }
        let mut mejor: Option<(usize, f32)> = None;
        for (i, ins) in self.insumos.iter().enumerate() {
            let suyas = normalizar(&ins.descripcion);
            let comunes = palabras.iter().filter(|p| suyas.split(' ').any(|s| s == p.as_str())).count();
            let puntos = comunes as f32 / palabras.len() as f32;
            // La primera palabra (el genérico) pesa doble.
            let puntos = puntos + if suyas.split(' ').next() == Some(palabras[0].as_str()) { 0.5 } else { 0.0 };
            if mejor.map_or(true, |(_, m)| puntos > m) {
                mejor = Some((i, puntos));
            }
        }
        let (i, p) = mejor?;
        (p >= 0.8).then(|| &self.insumos[i])
    }
}

/// Minúsculas, sin acentos ni puntos, y abreviaturas comunes desarrolladas («C.S.» → «centro de salud»).
pub fn normalizar_unidad(s: &str) -> String {
    let crudo = s.to_lowercase().replace("c.s.", "centro de salud ").replace("h.g.", "hospital general ");
    let n = normalizar(&crudo);
    let mut fuera = Vec::new();
    let partes: Vec<&str> = n.split(' ').collect();
    let mut i = 0;
    while i < partes.len() {
        let p = partes[i];
        match p {
            "cs" => fuera.extend(["centro", "de", "salud"]),
            "hg" => fuera.extend(["hospital", "general"]),
            "hosp" => fuera.push("hospital"),
            "gral" => fuera.push("general"),
            "ctro" => fuera.push("centro"),
            "sal" => fuera.push("salud"),
            otro => fuera.push(otro),
        }
        i += 1;
    }
    fuera.join(" ")
}

/// Distancia de edición (Levenshtein) por caracteres.
pub fn distancia(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let costo = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + costo);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn catalogo_de_ejemplo_completo_y_bien_formado() {
        let c = Catalogo::ejemplo();
        assert_eq!(c.unidades.len(), 8);
        assert_eq!(c.insumos.len(), 40);
        for i in &c.insumos {
            assert!(super::super::reglas::clave_valida(&i.clave), "{}", i.clave);
            assert_eq!(i.medicamento, i.clave.starts_with("010."));
        }
    }

    #[test]
    fn sugiere_unidad_por_abreviatura_y_dedazo() {
        let c = Catalogo::ejemplo();
        assert_eq!(c.unidad_parecida("C.S. Ejemplo Norte").unwrap().nombre, "Centro de Salud Ejemplo Norte");
        assert_eq!(c.unidad_parecida("Hosp. Gral. Ejemplo Centro").unwrap().nombre, "Hospital General Ejemplo Centro");
        assert_eq!(c.unidad_parecida("Centro de Salud Ejemplo Nrote").unwrap().nombre, "Centro de Salud Ejemplo Norte");
        assert!(c.unidad_parecida("Clínica Particular Los Pinos").is_none());
    }

    #[test]
    fn sugiere_insumo_por_descripcion() {
        let c = Catalogo::ejemplo();
        assert_eq!(c.insumo_por_descripcion("PARACETAMOL TAB 500MG").unwrap().clave, "010.000.0104.00");
        assert!(c.insumo_por_descripcion("Tornillo de 3/8").is_none());
    }
}
