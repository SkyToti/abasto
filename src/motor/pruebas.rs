//! Pruebas del motor: cada regla con su caso que SÍ se marca y su caso que NO, los cálculos de abasto,
//! la lectura de Excel/CSV (incluidas columnas que faltan) y el reporte.

use super::abasto::{self, Alerta, Periodo, Semaforo};
use super::catalogo::Catalogo;
use super::datos::{Hoja, Libro, Lote, Pedido, Receta};
use super::ejemplo::{generar, Tamano};
use super::escribir;
use super::fecha::Fecha;
use super::leer::{self, ErrorLectura};
use super::reglas::{self, Regla, Revision};
use super::revisar_libro;

fn hoy() -> Fecha {
    Fecha::desde_ymd(2026, 12, 2).unwrap()
}

fn pedido(renglon: u32, folio: &str, fecha: &str, unidad: &str, clave: &str, cantidad: &str) -> Pedido {
    Pedido { renglon, folio: folio.into(), fecha: fecha.into(), unidad: unidad.into(), clave: clave.into(), descripcion: String::new(), cantidad: cantidad.into() }
}

fn lote(renglon: u32, clave: &str, lote: &str, caducidad: &str, existencia: &str, minimo: &str) -> Lote {
    Lote { renglon, clave: clave.into(), descripcion: String::new(), lote: lote.into(), caducidad: caducidad.into(), existencia: existencia.into(), minimo: minimo.into() }
}

fn receta(renglon: u32, folio: &str, unidad: &str, clave: &str, rec: &str, sur: &str) -> Receta {
    Receta { renglon, folio: folio.into(), fecha: "01/12/2026".into(), unidad: unidad.into(), nivel: String::new(), clave: clave.into(), recetadas: rec.into(), surtidas: sur.into() }
}

const NORTE: &str = "Centro de Salud Ejemplo Norte";
const HG: &str = "Hospital General Ejemplo Centro";
const PARA: &str = "010.000.0104.00";
const METF: &str = "010.000.5165.00";

/// Un pedido limpio de base: varias unidades y cantidades parecidas para que la mediana sea estable.
fn base_pedidos() -> Vec<Pedido> {
    (0..10).map(|k| pedido(k + 2, &format!("OS-{k}"), "28/11/2026", NORTE, PARA, "100")).collect()
}

fn revisar_pedidos(extra: Pedido) -> Revision {
    let mut p = base_pedidos();
    p.push(extra);
    let libro = Libro { pedidos: p, hojas: vec![Hoja::Pedidos], ..Default::default() };
    reglas::revisar(&libro, &Catalogo::ejemplo(), hoy())
}

fn reglas_de(rev: &Revision) -> Vec<Regla> {
    rev.hallazgos.iter().map(|h| h.regla).collect()
}

#[test]
fn pedido_limpio_no_marca_nada() {
    let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", HG, METF, "90"));
    assert!(rev.hallazgos.is_empty(), "{:?}", rev.hallazgos);
    assert_eq!(rev.pedidos.len(), 11);
    assert_eq!(rev.renglones_con_error, 0);
}

#[test]
fn clave_con_formato_invalido() {
    for mala in ["010000010400", "010-000-0104-00", "O10.000.0104.00", "010.000.104.00", "", "10000010400"] {
        let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", NORTE, mala, "90"));
        assert_eq!(reglas_de(&rev), vec![Regla::ClaveFormato], "{mala}");
        assert_eq!(rev.pedidos.len(), 10, "el renglón con error no entra al cálculo");
    }
    // La sugerencia acomoda los dígitos y dice qué insumo es; también cuando Excel quitó el cero.
    let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", NORTE, "010000010400", "90"));
    assert!(rev.hallazgos[0].como.contains("«010.000.0104.00» (Paracetamol"), "{}", rev.hallazgos[0].como);
    let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", NORTE, "10000010400", "90"));
    assert!(rev.hallazgos[0].como.contains("010.000.0104.00"));
    // Caso negativo: forma correcta.
    assert!(reglas::clave_valida("010.000.0104.00"));
    assert!(!reglas::clave_valida("010.000.0104.0"));
    assert!(!reglas::clave_valida("010.000.0104.00 "));
}

#[test]
fn clave_que_no_esta_en_el_catalogo() {
    let mut p = pedido(12, "OS-99", "01/12/2026", NORTE, "010.000.0140.00", "90");
    p.descripcion = "Paracetamol tableta 500 mg".into();
    let rev = revisar_pedidos(p);
    assert_eq!(reglas_de(&rev), vec![Regla::ClaveDesconocida]);
    assert!(rev.hallazgos[0].como.contains("010.000.0104.00"), "sugiere por la descripción");
    // Sin descripción parecida: pide confirmarla.
    let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", NORTE, "010.000.9999.00", "90"));
    assert!(rev.hallazgos[0].como.contains("Confírmala"));
    // Negativo: clave del catálogo.
    assert!(revisar_pedidos(pedido(12, "OS-99", "01/12/2026", NORTE, METF, "90")).hallazgos.is_empty());
}

#[test]
fn unidad_no_dada_de_alta() {
    let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", "C.S. Ejemplo Norte", PARA, "90"));
    assert_eq!(reglas_de(&rev), vec![Regla::UnidadNoAlta]);
    assert!(rev.hallazgos[0].como.contains("«Centro de Salud Ejemplo Norte»"));
    let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", "Clínica Particular Los Pinos", PARA, "90"));
    assert_eq!(reglas_de(&rev), vec![Regla::UnidadNoAlta]);
    assert!(rev.hallazgos[0].como.contains("dala de alta"));
    let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", "", PARA, "90"));
    assert_eq!(reglas_de(&rev), vec![Regla::UnidadNoAlta]);
    // Negativo: espacios de más no cuentan como error.
    assert!(revisar_pedidos(pedido(12, "OS-99", "01/12/2026", "  Hospital General Ejemplo Centro ", PARA, "90")).hallazgos.is_empty());
}

#[test]
fn pedido_duplicado_mismo_folio_y_clave() {
    let rev = revisar_pedidos(pedido(12, "os-3", "01/12/2026", NORTE, PARA, "90"));
    assert_eq!(reglas_de(&rev), vec![Regla::Duplicado], "mismo folio (sin importar mayúsculas) y clave");
    assert!(rev.hallazgos[0].que.contains("renglón 5"), "{}", rev.hallazgos[0].que);
    // Negativos: mismo folio con otra clave, u otro folio con la misma clave.
    assert!(revisar_pedidos(pedido(12, "OS-3", "01/12/2026", NORTE, METF, "90")).hallazgos.is_empty());
    assert!(revisar_pedidos(pedido(12, "OS-77", "01/12/2026", NORTE, PARA, "90")).hallazgos.is_empty());
}

#[test]
fn cantidad_cero_negativa_o_absurda() {
    for (mala, pista) in [("0", "cero"), ("-5", "negativa"), ("doce", "entero"), ("2.5", "entero"), ("", "Falta")] {
        let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", NORTE, PARA, mala));
        assert_eq!(reglas_de(&rev), vec![Regla::Cantidad], "{mala}");
        assert!(rev.hallazgos[0].que.contains(pista), "{}", rev.hallazgos[0].que);
    }
    let rev = revisar_pedidos(pedido(12, "OS-99", "01/12/2026", NORTE, PARA, "10000"));
    assert_eq!(reglas_de(&rev), vec![Regla::Cantidad]);
    assert!(rev.hallazgos[0].como.contains("sobran 2 ceros"), "{}", rev.hallazgos[0].como);
    // Negativos: el triple de lo normal es un pedido grande, no un error; «1,200» y «12.0» se leen bien.
    assert!(revisar_pedidos(pedido(12, "OS-99", "01/12/2026", NORTE, PARA, "300")).hallazgos.is_empty());
    assert_eq!(reglas::leer_piezas("1,200"), Ok(1200));
    assert_eq!(reglas::leer_piezas("12.0"), Ok(12));
}

#[test]
fn fecha_imposible() {
    for (mala, pista) in [("31/02/2026", "no existe"), ("2026-13-05", "no existe"), ("15/11/2062", "todavía no llega"), ("ayer", "No se entiende"), ("", "no trae fecha"), ("01/01/1926", "antigua")] {
        let rev = revisar_pedidos(pedido(12, "OS-99", mala, NORTE, PARA, "90"));
        assert_eq!(reglas_de(&rev), vec![Regla::Fecha], "{mala}");
        assert!(rev.hallazgos[0].que.contains(pista), "{mala}: {}", rev.hallazgos[0].que);
    }
    // Negativos: hoy mismo y en otro formato.
    assert!(revisar_pedidos(pedido(12, "OS-99", "02/12/2026", NORTE, PARA, "90")).hallazgos.is_empty());
    assert!(revisar_pedidos(pedido(12, "OS-99", "2026-11-30", NORTE, PARA, "90")).hallazgos.is_empty());
}

#[test]
fn caducidad_vencida_capturada_como_existencia() {
    let libro = Libro {
        inventario: vec![
            lote(2, PARA, "A1", "30/11/2026", "240", "50"),
            lote(3, PARA, "A2", "30/11/2026", "0", "50"),
            lote(4, PARA, "A3", "02/12/2026", "100", "50"),
            lote(5, PARA, "A4", "31/02/2027", "100", "50"),
            lote(6, PARA, "A5", "01/06/2028", "-3", "50"),
        ],
        hojas: vec![Hoja::Inventario],
        ..Default::default()
    };
    let rev = reglas::revisar(&libro, &Catalogo::ejemplo(), hoy());
    let por: Vec<(u32, Regla)> = rev.hallazgos.iter().map(|h| (h.renglon, h.regla)).collect();
    assert_eq!(por, vec![(2, Regla::CaducidadVencida), (5, Regla::Fecha), (6, Regla::Cantidad)]);
    assert!(rev.hallazgos[0].que.contains("240 piezas"));
    // Negativos: caducado con 0 piezas, y lote que caduca hoy (aún se puede surtir).
    assert_eq!(rev.lotes.iter().map(|l| l.lote.as_str()).collect::<Vec<_>>(), vec!["A2", "A3"]);
}

#[test]
fn recetas_cantidades_y_reglas_compartidas() {
    let libro = Libro {
        recetas: vec![
            receta(2, "R-1", NORTE, PARA, "2", "2"),
            receta(3, "R-2", NORTE, PARA, "2", "5"),
            receta(4, "R-3", NORTE, PARA, "0", "0"),
            receta(5, "R-4", NORTE, PARA, "2", "-1"),
            receta(6, "R-5", "C.S. Ejemplo Sur", PARA, "2", "2"),
            receta(7, "R-6", NORTE, "010000010400", "2", "2"),
        ],
        hojas: vec![Hoja::Recetas],
        ..Default::default()
    };
    let rev = reglas::revisar(&libro, &Catalogo::ejemplo(), hoy());
    let por: Vec<(u32, Regla)> = rev.hallazgos.iter().map(|h| (h.renglon, h.regla)).collect();
    assert_eq!(por, vec![(3, Regla::Cantidad), (4, Regla::Cantidad), (5, Regla::Cantidad), (6, Regla::UnidadNoAlta), (7, Regla::ClaveFormato)]);
    assert_eq!(rev.recetas.len(), 1);
    assert_eq!(rev.recetas[0].nivel, 1, "el nivel sale del catálogo si no viene");
    let campos: Vec<&str> = rev.hallazgos.iter().map(|h| h.campo).collect();
    assert_eq!(campos, vec!["Piezas surtidas", "Piezas recetadas", "Piezas surtidas", "Unidad médica", "Clave"]);
}

#[test]
fn abasto_semaforo_pendiente_y_sugerido() {
    let libro = Libro {
        pedidos: vec![
            pedido(2, "OS-1", "01/12/2026", NORTE, PARA, "100"),
            pedido(3, "OS-1", "01/12/2026", NORTE, METF, "100"),
            pedido(4, "OS-1", "01/12/2026", NORTE, "010.000.2501.00", "100"),
        ],
        inventario: vec![
            // Paracetamol: 60 útiles + 500 caducadas (no cuentan) → rojo.
            lote(2, PARA, "P1", "01/06/2028", "60", "40"),
            lote(3, PARA, "P2", "01/11/2026", "500", "40"),
            // Metformina: 120 → alcanza pero queda bajo el mínimo de 50 → ámbar.
            lote(4, METF, "M1", "01/06/2028", "120", "50"),
            // Enalapril: 400 → verde.
            lote(5, "010.000.2501.00", "E1", "01/06/2028", "400", "50"),
        ],
        hojas: vec![Hoja::Pedidos, Hoja::Inventario],
        ..Default::default()
    };
    let rev = reglas::revisar(&libro, &Catalogo::ejemplo(), hoy());
    let t = abasto::calcular(&rev, None);
    let para = t.claves.iter().find(|c| c.clave == PARA).unwrap();
    assert_eq!((para.semaforo, para.existencia, para.pendiente, para.sugerido), (Semaforo::Rojo, 60, 40, 80));
    let metf = t.claves.iter().find(|c| c.clave == METF).unwrap();
    assert_eq!((metf.semaforo, metf.pendiente, metf.sugerido), (Semaforo::Ambar, 0, 30));
    let enal = t.claves.iter().find(|c| c.clave == "010.000.2501.00").unwrap();
    assert_eq!((enal.semaforo, enal.sugerido), (Semaforo::Verde, 0));
    assert_eq!(t.claves[0].semaforo, Semaforo::Rojo, "rojos primero");
}

#[test]
fn caducidades_30_90_y_reglas_de_recepcion() {
    let h = hoy();
    let dmy = |f: Fecha| {
        let (a, m, d) = f.ymd();
        format!("{d:02}/{m:02}/{a}")
    };
    let libro = Libro {
        inventario: vec![
            lote(2, PARA, "L30", &dmy(h.mas_dias(30)), "10", "0"),
            lote(3, PARA, "L31", &dmy(h.mas_dias(31)), "10", "0"),
            lote(4, PARA, "L90", &dmy(h.mas_dias(90)), "10", "0"),
            lote(5, PARA, "L8M", &dmy(h.mas_meses(8)), "10", "0"),
            lote(6, PARA, "L11M", &dmy(h.mas_meses(11)), "10", "0"),
            lote(7, PARA, "L13M", &dmy(h.mas_meses(13)), "10", "0"),
            lote(8, PARA, "L0", &dmy(h.mas_dias(10)), "0", "0"),
        ],
        hojas: vec![Hoja::Inventario],
        ..Default::default()
    };
    let rev = reglas::revisar(&libro, &Catalogo::ejemplo(), h);
    let t = abasto::calcular(&rev, None);
    let de = |a: Alerta| t.alertas(a).map(|l| l.lote.as_str()).collect::<Vec<_>>();
    assert_eq!(de(Alerta::Dias30), vec!["L30"]);
    assert_eq!(de(Alerta::Dias90), vec!["L31", "L90"]);
    assert_eq!(de(Alerta::NoSeRecibe), vec!["L8M"]);
    assert_eq!(de(Alerta::Canje), vec!["L11M"]);
    // Negativos: más de 12 meses no alerta, y un lote sin piezas tampoco.
    assert_eq!(t.lotes.len(), 5);
}

#[test]
fn recetas_completas_parciales_negadas_por_folio() {
    let libro = Libro {
        recetas: vec![
            receta(2, "R-1", NORTE, PARA, "2", "2"),
            receta(3, "R-1", NORTE, METF, "1", "1"),
            receta(4, "R-2", NORTE, PARA, "2", "2"),
            receta(5, "R-2", NORTE, METF, "2", "0"),
            receta(6, "R-3", HG, PARA, "3", "0"),
            receta(7, "R-4", HG, PARA, "3", "3"),
        ],
        hojas: vec![Hoja::Recetas],
        ..Default::default()
    };
    let rev = reglas::revisar(&libro, &Catalogo::ejemplo(), hoy());
    let t = abasto::calcular(&rev, None);
    assert_eq!((t.total.completas, t.total.parciales, t.total.negadas), (2, 1, 1));
    assert_eq!(t.total.pct(), 0.5);
    let norte = t.por_unidad.iter().find(|u| u.nombre == NORTE).unwrap();
    assert_eq!((norte.completas, norte.parciales, norte.negadas, norte.nivel), (1, 1, 0, 1));
    assert_eq!(t.por_nivel.len(), 2);
    assert_eq!(t.por_nivel[1].negadas, 1);
    // La clave que más recetas deja incompletas.
    assert_eq!(t.peor_clave.as_ref().map(|p| p.2), Some(1));
}

#[test]
fn semaforo_de_recetas_con_meta_de_referencia() {
    assert_eq!(abasto::semaforo_recetas(0.84), Semaforo::Verde);
    assert_eq!(abasto::semaforo_recetas(0.839), Semaforo::Ambar);
    assert_eq!(abasto::semaforo_recetas(0.757), Semaforo::Ambar);
    assert_eq!(abasto::semaforo_recetas(0.756), Semaforo::Rojo);
}

#[test]
fn periodo_filtra_pedidos_y_recetas() {
    let libro = Libro {
        pedidos: vec![pedido(2, "OS-1", "02/12/2026", NORTE, PARA, "100"), pedido(3, "OS-2", "20/11/2026", NORTE, PARA, "50")],
        hojas: vec![Hoja::Pedidos],
        ..Default::default()
    };
    let rev = reglas::revisar(&libro, &Catalogo::ejemplo(), hoy());
    let ultimo = abasto::ultima_fecha(&rev);
    assert_eq!(ultimo, hoy());
    let dia = abasto::calcular(&rev, Some(Periodo::Dia.rango(ultimo)));
    assert_eq!(dia.claves[0].pedido, 100);
    let mes = abasto::calcular(&rev, Some(Periodo::Mes.rango(ultimo)));
    assert_eq!(mes.claves[0].pedido, 150);
    assert_eq!(abasto::rango_texto(Periodo::Semana.rango(ultimo)), "Del 26 nov al 2 dic 2026");
}

#[test]
fn datos_de_ejemplo_cuentan_la_historia() {
    let libro = generar(hoy(), Tamano::NORMAL);
    let rev = revisar_libro(&libro, true, hoy());
    let t = abasto::calcular(&rev, None);
    // Todas las reglas aparecen al menos una vez.
    for r in Regla::TODAS {
        assert!(rev.de(r).count() > 0, "falta sembrar {r:?}");
    }
    let por_corregir = rev.renglones_con_error;
    assert!((60..200).contains(&por_corregir), "{por_corregir}");
    // Unidades en los tres colores del semáforo de recetas.
    for s in [Semaforo::Rojo, Semaforo::Ambar, Semaforo::Verde] {
        assert!(t.por_unidad.iter().any(|u| u.semaforo() == s), "sin unidades en {s:?}: {:?}", t.por_unidad.iter().map(|u| (u.nombre.clone(), u.pct())).collect::<Vec<_>>());
    }
    for s in [Semaforo::Rojo, Semaforo::Ambar, Semaforo::Verde] {
        assert!(t.cuenta(s) >= 3, "pocas claves en {s:?}");
    }
    for a in Alerta::TODAS {
        assert!(t.alertas(a).count() >= 3, "pocas alertas {a:?}");
    }
    eprintln!(
        "historia: {} renglones, {} hallazgos, {} por corregir; recetas {:.1} %; claves R/A/V {}/{}/{}; unidades {:?}",
        rev.renglones,
        rev.hallazgos.len(),
        por_corregir,
        t.total.pct() * 100.0,
        t.cuenta(Semaforo::Rojo),
        t.cuenta(Semaforo::Ambar),
        t.cuenta(Semaforo::Verde),
        t.por_unidad.iter().map(|u| format!("{} {:.1}", u.nombre, u.pct() * 100.0)).collect::<Vec<_>>()
    );
}

#[test]
fn plantilla_se_lee_de_vuelta_sin_errores() {
    let bytes = escribir::plantilla(hoy()).unwrap();
    let libro = leer::leer_archivo("plantilla.xlsx", &bytes).unwrap();
    assert_eq!(libro.hojas, vec![Hoja::Pedidos, Hoja::Inventario, Hoja::Recetas]);
    assert_eq!((libro.pedidos.len(), libro.inventario.len(), libro.recetas.len()), (2, 2, 2));
    assert_eq!(libro.pedidos[0].renglon, 2);
    let rev = revisar_libro(&libro, false, hoy());
    assert!(rev.hallazgos.is_empty(), "{:?}", rev.hallazgos);
}

#[test]
fn csv_con_punto_y_coma_latin1_y_encabezados_parecidos() {
    // «Unidad Médica» en Latin-1 (como lo guarda Excel en Windows) y separado por punto y coma.
    let mut bytes: Vec<u8> = b"Folio;Fecha;Unidad M".to_vec();
    bytes.push(0xE9);
    bytes.extend_from_slice(b"dica;CLAVE;Descripci");
    bytes.push(0xF3);
    bytes.extend_from_slice(b"n;Cantidad (piezas)\r\nOS-1;28/11/2026;Centro de Salud Ejemplo Norte;010.000.0104.00;\"Paracetamol; 500 mg\";120\r\n\r\nOS-2;29/11/2026;Centro de Salud Ejemplo Sur;010.000.5165.00;Metformina;\"1,200\"\r\n");
    let libro = leer::leer_archivo("pedidos.csv", &bytes).unwrap();
    assert_eq!(libro.hojas, vec![Hoja::Pedidos]);
    assert_eq!(libro.pedidos.len(), 2);
    assert_eq!(libro.pedidos[0].descripcion, "Paracetamol; 500 mg");
    assert_eq!(libro.pedidos[1].renglon, 4, "el renglón vacío cuenta para que el número coincida");
    assert_eq!(reglas::leer_piezas(&libro.pedidos[1].cantidad), Ok(1200));
}

#[test]
fn columnas_que_faltan_se_dicen_por_nombre() {
    let csv = "Folio,Fecha,Clave,Descripción\nOS-1,28/11/2026,010.000.0104.00,Paracetamol\n";
    let e = leer::leer_archivo("pedidos.csv", csv.as_bytes()).unwrap_err();
    match &e {
        ErrorLectura::Columnas { hoja, faltan, .. } => {
            assert_eq!(*hoja, Hoja::Pedidos);
            assert_eq!(faltan, &vec!["Unidad médica", "Cantidad"]);
        }
        otro => panic!("{otro:?}"),
    }
    let (que, como) = e.mensaje();
    assert!(que.contains("Unidad médica, Cantidad"), "{que}");
    assert!(como.contains("Folio, Fecha, Clave, Descripción"), "{como}");
    // Negativos: algo que no es una tabla, un .xls viejo y un PDF.
    assert!(matches!(leer::leer_archivo("notas.csv", b"hola\nmundo\n"), Err(ErrorLectura::SinHojas)));
    assert!(matches!(leer::leer_archivo("viejo.xls", &[0xD0, 0xCF, 0x11, 0xE0, 0, 0]), Err(ErrorLectura::Formato(_))));
    assert!(matches!(leer::leer_archivo("a.pdf", b"%PDF-1.4"), Err(ErrorLectura::Formato(_))));
}

#[test]
fn archivo_propio_deduce_catalogo() {
    // Unidades que no son de ejemplo pero aparecen 3+ veces se toman como dadas de alta; un dedazo raro no.
    let mut p = Vec::new();
    for k in 0..4 {
        p.push(pedido(k + 2, &format!("A{k}"), "28/11/2026", "Hospital Regional Tlacotepec", "010.000.7777.00", "10"));
    }
    p.push(pedido(6, "B1", "28/11/2026", "Hospital Regional Tlacotepc", "010.000.7777.00", "10"));
    let libro = Libro { pedidos: p, inventario: vec![lote(2, "010.000.7777.00", "Z1", "01/01/2029", "500", "10")], hojas: vec![Hoja::Pedidos, Hoja::Inventario], ..Default::default() };
    let rev = revisar_libro(&libro, false, hoy());
    assert_eq!(reglas_de(&rev), vec![Regla::UnidadNoAlta]);
    assert!(rev.hallazgos[0].como.contains("«Hospital Regional Tlacotepec»"));
    assert!(rev.catalogo.deducido);
}

#[test]
fn reporte_se_genera_y_se_puede_leer() {
    let libro = generar(hoy(), Tamano::NORMAL);
    let rev = revisar_libro(&libro, true, hoy());
    for p in [Periodo::Dia, Periodo::Semana, Periodo::Mes] {
        let t = abasto::calcular(&rev, Some(p.rango(abasto::ultima_fecha(&rev))));
        let bytes = escribir::reporte(&rev, &t, p, "Demostración con datos de ejemplo").unwrap();
        assert!(bytes.starts_with(b"PK") && bytes.len() > 5_000);
        let mut x: calamine::Xlsx<_> = calamine::Xlsx::new(std::io::Cursor::new(bytes.clone())).unwrap();
        use calamine::Reader;
        assert_eq!(x.sheet_names(), vec!["Resumen", "Faltantes", "Caducidades", "Recetas por unidad", "Errores de captura"]);
        let errores = x.worksheet_range("Errores de captura").unwrap();
        assert!(errores.height() > 1);
        // Las hojas de detalle son tablas de Excel de verdad (con filtros y estilo).
        x.load_tables().unwrap();
        let mut tablas: Vec<String> = x.table_names().into_iter().cloned().collect();
        tablas.sort();
        assert_eq!(tablas, vec!["TablaCaducidades", "TablaErrores", "TablaFaltantes", "TablaRecetas"]);
        let recetas = x.table_by_name("TablaRecetas").unwrap();
        assert_eq!(recetas.columns()[6], "% completas");
        // Dos gráficas nativas en el resumen (los nombres de las partes del zip van sin comprimir).
        assert!(contiene(&bytes, b"xl/charts/chart1.xml") && contiene(&bytes, b"xl/charts/chart2.xml"));
        // El renglón de totales trae su resultado ya calculado (el visor del celular no recalcula).
        let hoja = x.worksheet_range("Recetas por unidad").unwrap();
        let ultimo = hoja.rows().last().unwrap();
        assert_eq!(ultimo[0], calamine::Data::String("Total".into()));
        use calamine::DataType;
        assert_eq!(ultimo[2].get_float(), Some(t.total.total() as f64), "{p:?}");
    }
}

fn contiene(pajar: &[u8], aguja: &[u8]) -> bool {
    pajar.windows(aguja.len()).any(|w| w == aguja)
}

#[test]
fn plantilla_trae_tablas_validaciones_y_lista_oculta() {
    use calamine::{Reader, SheetVisible};
    let bytes = escribir::plantilla(hoy()).unwrap();
    let mut x: calamine::Xlsx<_> = calamine::Xlsx::new(std::io::Cursor::new(bytes)).unwrap();
    x.load_tables().unwrap();
    let mut tablas: Vec<String> = x.table_names().into_iter().cloned().collect();
    tablas.sort();
    assert_eq!(tablas, vec!["TablaInventario", "TablaPedidos", "TablaRecetas"]);
    let listas = x.sheets_metadata().iter().find(|m| m.name == "Listas").expect("hoja Listas");
    assert_eq!(listas.visible, SheetVisible::Hidden);
    let unidades = x.worksheet_range("Listas").unwrap();
    assert_eq!(unidades.height(), Catalogo::ejemplo().unidades.len() + 1);
}

#[test]
#[ignore]
fn excel_para_revisar() {
    // Genera los Excel para mirarlos (soffice → pdf → png): reporte del mes normal y de 10,000 renglones, y la plantilla.
    let dia = Fecha::desde_ymd(2026, 11, 30).unwrap();
    for (nombre, tam) in [("reporte-mes", Tamano::NORMAL), ("reporte-mes-10k-nativo", Tamano::GRANDE)] {
        let libro = generar(dia, tam);
        let rev = revisar_libro(&libro, true, dia);
        let t = abasto::calcular(&rev, Some(Periodo::Mes.rango(abasto::ultima_fecha(&rev))));
        let t0 = std::time::Instant::now();
        let bytes = escribir::reporte(&rev, &t, Periodo::Mes, "Demostración · datos de ejemplo").unwrap();
        eprintln!("{nombre}: {} ms, {} KB", t0.elapsed().as_millis(), bytes.len() / 1024);
        std::fs::write(format!("medidas/{nombre}.xlsx"), bytes).unwrap();
    }
    std::fs::write("medidas/plantilla.xlsx", escribir::plantilla(dia).unwrap()).unwrap();
}

#[test]
fn diez_mil_renglones_rapido() {
    // Tope real: < 500 ms con CPU ×4 en el navegador. Aquí (nativo, sin optimizar en debug) solo cuidamos que no se dispare.
    let libro = generar(hoy(), Tamano::GRANDE);
    assert!(libro.renglones() >= 10_000);
    let t0 = std::time::Instant::now();
    let rev = revisar_libro(&libro, true, hoy());
    let _ = abasto::calcular(&rev, None);
    let ms = t0.elapsed().as_millis();
    eprintln!("10k renglones: {ms} ms (nativo), {} hallazgos", rev.hallazgos.len());
    assert!(ms < 3_000, "{ms} ms");
}

/// Archivos para probar en el navegador (no corre solo): `cargo test archivos_de_prueba -- --ignored`.
/// Escribe medidas/ejemplo-10k.xlsx (10,000 renglones como los capturaría alguien) y un CSV con columnas que faltan.
#[test]
#[ignore]
fn archivos_de_prueba() {
    use rust_xlsxwriter::Workbook;
    // Un día antes de hoy en cualquier zona horaria, para que nada salga «en el futuro» al probarlo.
    let libro = generar(Fecha::desde_ymd(2026, 11, 30).unwrap(), Tamano::GRANDE);
    let mut wb = Workbook::new();
    let enc = |h| leer::encabezados(h);
    {
        let ws = wb.add_worksheet();
        ws.set_name("Pedidos").unwrap();
        for (j, e) in enc(Hoja::Pedidos).iter().enumerate() {
            ws.write_string(0, j as u16, *e).unwrap();
        }
        for (k, p) in libro.pedidos.iter().enumerate() {
            for (j, v) in [&p.folio, &p.fecha, &p.unidad, &p.clave, &p.descripcion, &p.cantidad].iter().enumerate() {
                ws.write_string(k as u32 + 1, j as u16, v.as_str()).unwrap();
            }
        }
    }
    {
        let ws = wb.add_worksheet();
        ws.set_name("Inventario").unwrap();
        for (j, e) in enc(Hoja::Inventario).iter().enumerate() {
            ws.write_string(0, j as u16, *e).unwrap();
        }
        for (k, l) in libro.inventario.iter().enumerate() {
            for (j, v) in [&l.clave, &l.descripcion, &l.lote, &l.caducidad, &l.existencia, &l.minimo].iter().enumerate() {
                ws.write_string(k as u32 + 1, j as u16, v.as_str()).unwrap();
            }
        }
    }
    {
        let ws = wb.add_worksheet();
        ws.set_name("Recetas").unwrap();
        for (j, e) in enc(Hoja::Recetas).iter().enumerate() {
            ws.write_string(0, j as u16, *e).unwrap();
        }
        for (k, r) in libro.recetas.iter().enumerate() {
            for (j, v) in [&r.folio, &r.fecha, &r.unidad, &r.nivel, &r.clave, &r.recetadas, &r.surtidas].iter().enumerate() {
                ws.write_string(k as u32 + 1, j as u16, v.as_str()).unwrap();
            }
        }
    }
    std::fs::create_dir_all("medidas").unwrap();
    let bytes = wb.save_to_buffer().unwrap();
    // Se lee de vuelta igual que en el navegador.
    let leido = leer::leer_archivo("ejemplo-10k.xlsx", &bytes).unwrap();
    assert_eq!(leido.renglones(), libro.renglones());
    std::fs::write("medidas/ejemplo-10k.xlsx", bytes).unwrap();
    std::fs::write("medidas/columnas-mal.csv", "Folio,Fecha,Clave,Descripción\nOS-1,28/11/2026,010.000.0104.00,Paracetamol\n").unwrap();
}
