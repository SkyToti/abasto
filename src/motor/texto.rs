//! Texto para personas: números con comas, porcentajes y comparaciones sin acentos.

/// Minúsculas, sin acentos, solo letras y números separados por un espacio.
pub fn normalizar(s: &str) -> String {
    let mut fuera = String::with_capacity(s.len());
    let mut espacio = true;
    for c in s.chars() {
        let c = match c {
            'á' | 'Á' | 'à' | 'ä' => 'a',
            'é' | 'É' | 'è' | 'ë' => 'e',
            'í' | 'Í' | 'ì' | 'ï' => 'i',
            'ó' | 'Ó' | 'ò' | 'ö' => 'o',
            'ú' | 'Ú' | 'ù' | 'ü' | 'Ü' => 'u',
            'ñ' | 'Ñ' => 'n',
            otro => otro.to_ascii_lowercase(),
        };
        if c.is_ascii_alphanumeric() {
            fuera.push(c);
            espacio = false;
        } else if !espacio {
            fuera.push(' ');
            espacio = true;
        }
    }
    if fuera.ends_with(' ') {
        fuera.pop();
    }
    fuera
}

/// 1500 → «1,500»
pub fn miles(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut fuera = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            fuera.push(',');
        }
        fuera.push(c);
    }
    if n < 0 {
        format!("-{fuera}")
    } else {
        fuera
    }
}

/// 0.8742 → «87.4 %»
#[cfg_attr(not(test), allow(dead_code))]
pub fn porcentaje(x: f64) -> String {
    format!("{:.1} %", x * 100.0)
}

/// «1 renglón» / «3 renglones»
pub fn plural(n: usize, uno: &str, varios: &str) -> String {
    if n == 1 {
        format!("1 {uno}")
    } else {
        format!("{} {varios}", miles(n as i64))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn numeros_para_personas() {
        assert_eq!(miles(0), "0");
        assert_eq!(miles(999), "999");
        assert_eq!(miles(1500), "1,500");
        assert_eq!(miles(-1234567), "-1,234,567");
        assert_eq!(porcentaje(0.8742), "87.4 %");
        assert_eq!(plural(1, "renglón", "renglones"), "1 renglón");
        assert_eq!(plural(10000, "renglón", "renglones"), "10,000 renglones");
    }

    #[test]
    fn normaliza_sin_acentos() {
        assert_eq!(normalizar("  Unidad Médica / Núm. "), "unidad medica num");
        assert_eq!(normalizar("CADUCIDAD"), "caducidad");
    }
}
