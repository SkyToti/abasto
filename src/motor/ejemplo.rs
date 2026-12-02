//! Datos de EJEMPLO, siempre iguales (semilla fija) y con fechas alrededor de «hoy».
//! Cuentan una historia: unas claves en rojo (insulinas, losartán, amoxicilina…) tumban el surtimiento
//! de recetas en ciertas unidades, y hay errores de captura sembrados a propósito.

use super::catalogo::Catalogo;
use super::datos::{Hoja, Libro, Lote, Pedido, Receta};
use super::fecha::Fecha;
use std::collections::HashSet;

/// SplitMix64: pequeño, rápido y determinista.
pub struct Azar(u64);

impl Azar {
    pub fn new(semilla: u64) -> Azar {
        Azar(semilla)
    }
    pub fn sig(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Entero en [a, b].
    pub fn entre(&mut self, a: i64, b: i64) -> i64 {
        a + (self.sig() % ((b - a + 1) as u64)) as i64
    }
    /// Real en [0, 1).
    pub fn real(&mut self) -> f64 {
        (self.sig() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn elegir<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.sig() as usize % v.len()]
    }
}

pub const SEMILLA: u64 = 20_261_202;

/// Claves que en la historia de ejemplo no alcanzan (rojo) o quedan bajo el mínimo (ámbar).
const ROJAS: &[&str] = &["010.000.1050.00", "010.000.1051.00", "010.000.2520.00", "010.000.2128.00", "010.000.3608.00", "060.168.0029.00", "060.125.0136.00"];
const AMBAR: &[&str] = &["010.000.5165.00", "010.000.5186.00", "010.000.0429.00", "060.345.0207.00", "060.066.0015.00"];

/// Qué tanto falla el surtimiento en cada unidad (probabilidad base de que un renglón de receta no se surta completo).
const FALLA_UNIDAD: &[f64] = &[0.016, 0.005, 0.069, 0.034, 0.13, 0.081, 0.075, 0.143];

#[derive(Clone, Copy)]
pub struct Tamano {
    pub pedidos: usize,
    pub lotes: usize,
    pub recetas: usize,
    /// Tope de renglones de recetas (para el archivo grande de exactamente 10,000 renglones).
    pub recetas_renglones: Option<usize>,
}

impl Tamano {
    /// 1,500 renglones de pedido, 300 lotes y 2,000 recetas.
    pub const NORMAL: Tamano = Tamano { pedidos: 1500, lotes: 300, recetas: 2000, recetas_renglones: None };
    /// 10,000 renglones en total, para probar un archivo grande.
    pub const GRANDE: Tamano = Tamano { pedidos: 6000, lotes: 1000, recetas: 100_000, recetas_renglones: Some(3000) };
}

fn dmy(f: Fecha) -> String {
    let (a, m, d) = f.ymd();
    format!("{d:02}/{m:02}/{a}")
}

/// Un día hábil entre hoy-29 y hoy (los pedidos y recetas de un mes).
fn dia_del_mes(az: &mut Azar, hoy: Fecha) -> Fecha {
    loop {
        let f = hoy.mas_dias(-az.entre(0, 29) as i32);
        if f.dia_semana() < 6 {
            return f;
        }
    }
}

pub fn generar(hoy: Fecha, t: Tamano) -> Libro {
    let cat = Catalogo::ejemplo();
    let mut az = Azar::new(SEMILLA);
    let unidades = &cat.unidades;
    let insumos = &cat.insumos;

    // ---- Pedidos: órdenes de suministro con 3 a 8 claves distintas.
    let mut pedidos: Vec<Pedido> = Vec::with_capacity(t.pedidos);
    let mut folio = 0;
    while pedidos.len() < t.pedidos {
        folio += 1;
        let u = az.entre(0, unidades.len() as i64 - 1) as usize;
        let unidad = &unidades[u];
        let fecha = dia_del_mes(&mut az, hoy);
        let n = az.entre(3, 8) as usize;
        let mut usadas = HashSet::new();
        for _ in 0..n {
            if pedidos.len() >= t.pedidos {
                break;
            }
            let ins = loop {
                let i = az.elegir(insumos);
                if usadas.insert(i.clave.clone()) {
                    break i;
                }
            };
            let factor = if unidad.nivel == 2 { 2.5 } else { 1.0 };
            let cantidad = ((ins.tipico as f64) * factor * (0.5 + az.real())).round().max(1.0) as i64;
            pedidos.push(Pedido {
                renglon: pedidos.len() as u32 + 2,
                folio: format!("OS-{:05}", 24_000 + folio),
                fecha: dmy(fecha),
                unidad: unidad.nombre.clone(),
                clave: ins.clave.clone(),
                descripcion: ins.descripcion.clone(),
                cantidad: cantidad.to_string(),
            });
        }
    }

    // ---- Inventario: la existencia de cada clave se arma contra lo pedido, según su color en la historia.
    let demanda = |clave: &str| -> i64 { pedidos.iter().filter(|p| p.clave == clave).map(|p| p.cantidad.parse::<i64>().unwrap_or(0)).sum() };
    let mut inventario: Vec<Lote> = Vec::with_capacity(t.lotes);
    let por_clave = t.lotes / insumos.len();
    let sobran = t.lotes % insumos.len();
    for (k, ins) in insumos.iter().enumerate() {
        let d = demanda(&ins.clave).max(10);
        let minimo = (d as f64 * 0.3).round() as i64;
        let total = if ROJAS.contains(&ins.clave.as_str()) {
            (d as f64 * (0.35 + 0.35 * az.real())) as i64
        } else if AMBAR.contains(&ins.clave.as_str()) {
            d + (minimo as f64 * (0.3 + 0.4 * az.real())) as i64
        } else {
            (d as f64 * (1.6 + 0.8 * az.real())) as i64
        };
        let n = por_clave + usize::from(k < sobran);
        let mut resto = total;
        for j in 0..n {
            let piezas = if j + 1 == n { resto } else { (total / n as i64) + az.entre(-(total / (n as i64 * 4)), total / (n as i64 * 4)) };
            let piezas = piezas.clamp(0, resto.max(0));
            resto -= piezas;
            let cad = hoy.mas_dias(az.entre(380, 1000) as i32);
            inventario.push(Lote {
                renglon: inventario.len() as u32 + 2,
                clave: ins.clave.clone(),
                descripcion: ins.descripcion.clone(),
                lote: format!("{}{}{:04}", (b'A' + (az.entre(0, 25) as u8)) as char, (b'A' + (az.entre(0, 25) as u8)) as char, az.entre(1000, 9999)),
                caducidad: dmy(cad),
                existencia: piezas.to_string(),
                minimo: minimo.to_string(),
            });
        }
    }
    // Lotes por caducar: unos a 30 días, otros a 90, otros con menos de 9 y de 12 meses.
    let escala = (t.lotes / 300).max(1);
    let mut tocados: HashSet<usize> = HashSet::new();
    let n_lotes = inventario.len();
    let elegir_lote = |az: &mut Azar, tocados: &mut HashSet<usize>| loop {
        let i = az.entre(0, n_lotes as i64 - 1) as usize;
        if tocados.insert(i) {
            break i;
        }
    };
    for (cuantos, de, a) in [(8, 3, 30), (12, 31, 90), (10, 95, 260), (10, 280, 355)] {
        for _ in 0..cuantos * escala {
            let i = elegir_lote(&mut az, &mut tocados);
            inventario[i].caducidad = dmy(hoy.mas_dias(az.entre(de, a) as i32));
        }
    }

    // ---- Recetas: 1 a 3 claves de medicamento; se surten peor donde la unidad falla más o la clave está en rojo.
    let medicamentos: Vec<_> = insumos.iter().filter(|i| i.medicamento).collect();
    let mut recetas: Vec<Receta> = Vec::new();
    for r in 0..t.recetas {
        if t.recetas_renglones.is_some_and(|m| recetas.len() >= m) {
            break;
        }
        // Los hospitales generan más recetas.
        let u = if az.real() < 0.35 { 6 + az.entre(0, 1) as usize } else { az.entre(0, 5) as usize };
        let unidad = &unidades[u];
        let fecha = dia_del_mes(&mut az, hoy);
        let n = *az.elegir(&[1, 1, 2, 2, 2, 3]);
        let mut usadas = HashSet::new();
        for _ in 0..n {
            let ins = loop {
                let i = *az.elegir(&medicamentos);
                if usadas.insert(i.clave.clone()) {
                    break i;
                }
            };
            let recetadas = az.entre(1, 4);
            let falla = FALLA_UNIDAD[u] + if ROJAS.contains(&ins.clave.as_str()) { 0.18 } else { 0.0 };
            let surtidas = if az.real() < falla {
                if recetadas > 1 && az.real() < 0.5 {
                    az.entre(1, recetadas - 1)
                } else {
                    0
                }
            } else {
                recetadas
            };
            recetas.push(Receta {
                renglon: recetas.len() as u32 + 2,
                folio: format!("R-{:06}", 310_000 + r),
                fecha: dmy(fecha),
                unidad: unidad.nombre.clone(),
                nivel: if unidad.nivel == 1 { "1.º".into() } else { "2.º".into() },
                clave: ins.clave.clone(),
                recetadas: recetadas.to_string(),
                surtidas: surtidas.to_string(),
            });
        }
    }

    if let Some(m) = t.recetas_renglones {
        recetas.truncate(m);
    }
    sembrar_errores(&mut az, hoy, &mut pedidos, &mut inventario, &mut recetas, &mut tocados, (t.pedidos / 1500).max(1));
    Libro { pedidos, inventario, recetas, hojas: vec![Hoja::Pedidos, Hoja::Inventario, Hoja::Recetas] }
}

/// Errores realistas, a propósito, en renglones distintos.
fn sembrar_errores(az: &mut Azar, hoy: Fecha, pedidos: &mut [Pedido], inventario: &mut [Lote], recetas: &mut [Receta], lotes_tocados: &mut HashSet<usize>, escala: usize) {
    let (a, m, _) = hoy.ymd();
    let mut usados: HashSet<usize> = HashSet::new();
    let tomar = |az: &mut Azar, n: usize, usados: &mut HashSet<usize>| loop {
        let i = az.entre(1, n as i64 - 1) as usize;
        if usados.insert(i) {
            break i;
        }
    };

    for _ in 0..escala {
        // Clave mal escrita.
        for mala in ["sin puntos", "corta", "letra O", "guiones", "punto de más", "11 dígitos", "espacio", "sin puntos", "corta", "guiones"] {
            let i = tomar(az, pedidos.len(), &mut usados);
            let c = pedidos[i].clave.clone();
            let d: String = c.chars().filter(|x| x.is_ascii_digit()).collect();
            pedidos[i].clave = match mala {
                "sin puntos" => d,
                "corta" => format!("{}.{}.{}.{}", &d[0..3], &d[3..6], &d[7..10], &d[10..12]),
                "letra O" => c.replacen('0', "O", 1),
                "guiones" => c.replace('.', "-"),
                "punto de más" => format!("{}.{}", &c[..7], &c[7..]),
                "11 dígitos" => c[1..].to_string(),
                _ => c.replacen('.', " .", 1),
            };
        }
        // Clave bien escrita que no existe.
        for (clave, desc) in [
            ("010.000.0140.00", "Paracetamol tableta 500 mg, caja con 10"),
            ("010.000.5156.00", "Metformina tableta 850 mg"),
            ("010.000.9999.00", "Ibuprofeno tableta 400 mg, caja con 10"),
            ("060.168.0110.00", "Guante de exploración de látex mediano"),
            ("010.000.2152.00", "Amoxicilina cápsula 500 mg"),
            ("060.345.9207.00", "Jeringa 3 ml"),
            ("010.000.1501.00", "Losartán tableta 50 mg, caja con 30"),
        ] {
            let i = tomar(az, pedidos.len(), &mut usados);
            pedidos[i].clave = clave.into();
            pedidos[i].descripcion = desc.into();
        }
        // Unidad mal escrita o que no existe.
        for u in [
            "C.S. Ejemplo Norte",
            "Hosp. Gral. Ejemplo Centro",
            "Centro de Salud Ejemplo Nrote",
            "Centro de Salud Ej. Las Lomas",
            "Clínica Particular Los Pinos",
            "",
            "Hospital General Ejemplo Valle",
            "C.S. Ejemplo San Miguel",
            "Centro de Salud Ejemplo Ote.",
        ] {
            let i = tomar(az, pedidos.len(), &mut usados);
            pedidos[i].unidad = u.into();
        }
        // Duplicados: mismo folio y misma clave que el renglón de arriba.
        let mut hechos = 0;
        while hechos < 12 {
            let i = tomar(az, pedidos.len(), &mut usados);
            if pedidos[i - 1].folio == pedidos[i].folio && !usados.contains(&(i - 1)) {
                pedidos[i].clave = pedidos[i - 1].clave.clone();
                pedidos[i].descripcion = pedidos[i - 1].descripcion.clone();
                hechos += 1;
            }
        }
        // Cantidades.
        for como in ["cero", "negativa", "x10", "x100", "x10", "texto", "decimal", "cero", "x100", "negativa"] {
            let i = tomar(az, pedidos.len(), &mut usados);
            let n: i64 = pedidos[i].cantidad.parse().unwrap_or(1);
            pedidos[i].cantidad = match como {
                "cero" => "0".into(),
                "negativa" => format!("-{}", n.min(50)),
                "x10" => (n.max(40) * 100).to_string(),
                "x100" => (n.max(40) * 1000).to_string(),
                "texto" => "doce".into(),
                _ => "2.5".into(),
            };
        }
        // Fechas imposibles.
        for f in [format!("31/02/{a}"), format!("{a}-13-05"), format!("15/{m:02}/{}", a + 36), "".into(), "ayer".into(), format!("12/{m:02}/{}", a - 100)] {
            let i = tomar(az, pedidos.len(), &mut usados);
            pedidos[i].fecha = f;
        }

        // Inventario: lotes caducados que siguen sumando, una clave mal escrita, una existencia negativa.
        for k in 0..9 {
            let i = loop {
                let i = az.entre(0, inventario.len() as i64 - 1) as usize;
                // La mitad en claves en rojo: ahí el lote caducado esconde el faltante.
                if lotes_tocados.insert(i) && (k % 2 == 1 || ROJAS.contains(&inventario[i].clave.as_str())) {
                    break i;
                }
            };
            inventario[i].caducidad = dmy(hoy.mas_dias(-az.entre(3, 120) as i32));
        }
        for k in 0..3 {
            let i = loop {
                let i = az.entre(0, inventario.len() as i64 - 1) as usize;
                if lotes_tocados.insert(i) {
                    break i;
                }
            };
            match k {
                0 => inventario[i].clave = inventario[i].clave.replace('.', ""),
                1 => inventario[i].existencia = format!("-{}", az.entre(5, 40)),
                _ => inventario[i].caducidad = format!("30/02/{}", a + 2),
            }
        }

        // Recetas: unidad, clave, fecha y piezas.
        let mut usadas_r: HashSet<usize> = HashSet::new();
        for k in 0..14 {
            let i = tomar(az, recetas.len(), &mut usadas_r);
            match k {
                0 => recetas[i].unidad = "C.S. Ejemplo Sur".into(),
                1 => recetas[i].unidad = "Hospital Gral Ejemplo del Valle".into(),
                2 => recetas[i].unidad = "Centro de Salud Ejemplo Ponienet".into(),
                3 => recetas[i].unidad = "Unidad Médica Ejemplo 14".into(),
                4 => recetas[i].clave = recetas[i].clave.replace('.', ""),
                5 => recetas[i].clave = recetas[i].clave.replace('.', "-"),
                6 => recetas[i].clave = "010.000.1052.00".into(),
                7 => recetas[i].fecha = format!("31/04/{a}"),
                8 => recetas[i].fecha = format!("02/{m:02}/{}", a + 1),
                9 => recetas[i].fecha = "".into(),
                10 | 11 => {
                    let n: i64 = recetas[i].recetadas.parse().unwrap_or(1);
                    recetas[i].surtidas = (n + 2).to_string();
                }
                12 => recetas[i].recetadas = "0".into(),
                _ => recetas[i].surtidas = "-1".into(),
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn mismo_resultado_siempre() {
        let hoy = Fecha::desde_ymd(2026, 12, 2).unwrap();
        let a = generar(hoy, Tamano::NORMAL);
        let b = generar(hoy, Tamano::NORMAL);
        assert_eq!(a.pedidos, b.pedidos);
        assert_eq!(a.inventario, b.inventario);
        assert_eq!(a.recetas, b.recetas);
    }

    #[test]
    fn tamanos_pedidos() {
        let hoy = Fecha::desde_ymd(2026, 12, 2).unwrap();
        let a = generar(hoy, Tamano::NORMAL);
        assert_eq!(a.pedidos.len(), 1500);
        assert_eq!(a.inventario.len(), 300);
        let folios: HashSet<&str> = a.recetas.iter().map(|r| r.folio.as_str()).collect();
        assert_eq!(folios.len(), 2000);
        let g = generar(hoy, Tamano::GRANDE);
        assert!(g.renglones() >= 10_000, "{}", g.renglones());
    }
}
