//! Fechas de calendario sin bibliotecas: días desde el 1 de enero de 1970.
//! Se leen como las captura un almacén en México (15/11/2026, 2026-11-15 o número de serie de Excel).

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Fecha(pub i32);

const MESES: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"];

fn bisiesto(a: i32) -> bool {
    (a % 4 == 0 && a % 100 != 0) || a % 400 == 0
}

pub fn dias_del_mes(a: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bisiesto(a) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Por qué una fecha no se pudo leer.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum FechaMala {
    Vacia,
    NoEntiendo,
    NoExiste,
}

impl Fecha {
    /// Algoritmo de días civiles (Howard Hinnant).
    pub fn desde_ymd(a: i32, m: u32, d: u32) -> Option<Fecha> {
        if !(1..=12).contains(&m) || d == 0 || d > dias_del_mes(a, m) {
            return None;
        }
        let a = if m <= 2 { a - 1 } else { a };
        let era = if a >= 0 { a } else { a - 399 } / 400;
        let ade = a - era * 400;
        let mp = (m + 9) % 12;
        let dda = (153 * mp + 2) / 5 + d - 1;
        let dde = ade as u32 * 365 + ade as u32 / 4 - ade as u32 / 100 + dda;
        Some(Fecha(era * 146_097 + dde as i32 - 719_468))
    }

    pub fn ymd(self) -> (i32, u32, u32) {
        let z = self.0 + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let dde = (z - era * 146_097) as u32;
        let ade = (dde - dde / 1460 + dde / 36_524 - dde / 146_096) / 365;
        let a = ade as i32 + era * 400;
        let dda = dde - (365 * ade + ade / 4 - ade / 100);
        let mp = (5 * dda + 2) / 153;
        let d = dda - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (if m <= 2 { a + 1 } else { a }, m, d)
    }

    pub fn mas_dias(self, n: i32) -> Fecha {
        Fecha(self.0 + n)
    }

    /// Suma meses de calendario; si el día no existe en el mes destino, toma el último del mes.
    pub fn mas_meses(self, n: i32) -> Fecha {
        let (a, m, d) = self.ymd();
        let total = a * 12 + (m as i32 - 1) + n;
        let (a2, m2) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
        let d2 = d.min(dias_del_mes(a2, m2));
        Fecha::desde_ymd(a2, m2, d2).unwrap_or(self)
    }

    /// Lunes = 0 … domingo = 6.
    pub fn dia_semana(self) -> i32 {
        (self.0 + 3).rem_euclid(7)
    }

    pub fn primero_de_mes(self) -> Fecha {
        let (a, m, _) = self.ymd();
        Fecha::desde_ymd(a, m, 1).unwrap_or(self)
    }

    /// Número de serie de Excel (1 = 1900-01-01, con su 29 de febrero de 1900 inexistente).
    pub fn desde_serie_excel(s: f64) -> Option<Fecha> {
        if !(1.0..=2_958_465.0).contains(&s) {
            return None;
        }
        Some(Fecha(s.floor() as i32 - 25_569))
    }

    pub fn serie_excel(self) -> f64 {
        (self.0 + 25_569) as f64
    }

    pub fn iso(self) -> String {
        let (a, m, d) = self.ymd();
        format!("{a:04}-{m:02}-{d:02}")
    }

    /// «15 nov 2026»
    pub fn larga(self) -> String {
        let (a, m, d) = self.ymd();
        format!("{d} {} {a}", MESES[(m - 1) as usize])
    }

    /// «15 nov»
    pub fn corta(self) -> String {
        let (_, m, d) = self.ymd();
        format!("{d} {}", MESES[(m - 1) as usize])
    }

    /// Lee lo que alguien escribió en una celda de fecha.
    pub fn leer(texto: &str) -> Result<Fecha, FechaMala> {
        let t = texto.trim();
        if t.is_empty() {
            return Err(FechaMala::Vacia);
        }
        // Número de serie de Excel guardado como número (p. ej. «46341»).
        if t.bytes().all(|b| b.is_ascii_digit()) && (4..=6).contains(&t.len()) {
            let n: f64 = t.parse().map_err(|_| FechaMala::NoEntiendo)?;
            if (20_000.0..80_000.0).contains(&n) {
                return Fecha::desde_serie_excel(n).ok_or(FechaMala::NoEntiendo);
            }
            return Err(FechaMala::NoEntiendo);
        }
        // Quita la hora si viene («2026-11-15 00:00:00», «2026-11-15T08:30»).
        let solo = t.split(|c| c == ' ' || c == 'T').next().unwrap_or(t);
        let partes: Vec<&str> = solo.split(|c| c == '-' || c == '/' || c == '.').collect();
        if partes.len() != 3 || partes.iter().any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit())) {
            return Err(FechaMala::NoEntiendo);
        }
        let n = |s: &str| s.parse::<i64>().unwrap_or(-1);
        let (a, m, d) = if partes[0].len() == 4 {
            (n(partes[0]), n(partes[1]), n(partes[2]))
        } else if partes[2].len() == 4 || partes[2].len() == 2 {
            // En México: día/mes/año.
            let mut a = n(partes[2]);
            if partes[2].len() == 2 {
                a += 2000;
            }
            (a, n(partes[1]), n(partes[0]))
        } else {
            return Err(FechaMala::NoEntiendo);
        };
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) || !(1..=9999).contains(&a) {
            return Err(FechaMala::NoExiste);
        }
        Fecha::desde_ymd(a as i32, m as u32, d as u32).ok_or(FechaMala::NoExiste)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        for (a, m, d) in [(1970, 1, 1), (2000, 2, 29), (2026, 12, 1), (2027, 3, 31), (1999, 12, 31)] {
            let f = Fecha::desde_ymd(a, m, d).unwrap();
            assert_eq!(f.ymd(), (a, m, d));
        }
        assert_eq!(Fecha::desde_ymd(1970, 1, 1), Some(Fecha(0)));
    }

    #[test]
    fn serie_de_excel() {
        // 46357 = 2026-12-01 en Excel.
        assert_eq!(Fecha::desde_serie_excel(46357.0).unwrap().iso(), "2026-12-01");
        assert_eq!(Fecha::desde_ymd(2026, 12, 1).unwrap().serie_excel(), 46357.0);
    }

    #[test]
    fn lee_formatos_de_mexico() {
        assert_eq!(Fecha::leer("15/11/2026").unwrap().iso(), "2026-11-15");
        assert_eq!(Fecha::leer("2026-11-15").unwrap().iso(), "2026-11-15");
        assert_eq!(Fecha::leer("2026-11-15 00:00:00").unwrap().iso(), "2026-11-15");
        assert_eq!(Fecha::leer("5-3-26").unwrap().iso(), "2026-03-05");
        assert_eq!(Fecha::leer("46357").unwrap().iso(), "2026-12-01");
    }

    #[test]
    fn rechaza_fechas_imposibles() {
        assert_eq!(Fecha::leer("31/02/2026"), Err(FechaMala::NoExiste));
        assert_eq!(Fecha::leer("2026-13-05"), Err(FechaMala::NoExiste));
        assert_eq!(Fecha::leer("29/02/2025"), Err(FechaMala::NoExiste));
        assert_eq!(Fecha::leer("mañana"), Err(FechaMala::NoEntiendo));
        assert_eq!(Fecha::leer("  "), Err(FechaMala::Vacia));
        assert!(Fecha::leer("29/02/2028").is_ok());
    }

    #[test]
    fn meses_y_semana() {
        let f = Fecha::desde_ymd(2026, 1, 31).unwrap();
        assert_eq!(f.mas_meses(1).iso(), "2026-02-28");
        assert_eq!(f.mas_meses(12).iso(), "2027-01-31");
        assert_eq!(f.mas_meses(-2).iso(), "2025-11-30");
        // 2026-12-01 es martes.
        assert_eq!(Fecha::desde_ymd(2026, 12, 1).unwrap().dia_semana(), 1);
        assert_eq!(f.larga(), "31 ene 2026");
    }
}
