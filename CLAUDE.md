# Abasto — demostración para una distribuidora de medicamentos y material de curación

Proyecto de Diego para una vacante (auxiliar/analista de pedidos e inventarios en una distribuidora de
insumos para la salud que surte a unidades médicas de 1.º y 2.º nivel). Lo verá mañana gente NO técnica
(reclutamiento y su jefe), casi seguro en el CELULAR desde un enlace o video de WhatsApp.
Manda `~/Proyectos/FILOSOFIA.md` (léela). Lo que investigamos de la empresa: `investigacion/empresa.md`.

## La frase
«El encargado abre el enlace desde WhatsApp en su celular, ve con datos de ejemplo —o con su propio
Excel— qué está mal capturado, qué falta surtir, qué está por caducar y cuántas recetas se surten
completas, y descarga el reporte en Excel con un toque.»

## Reglas duras
- **NUNCA el nombre, logo ni colores de la empresa.** Dice «Demostración con datos de ejemplo». Nada que
  parezca su sistema.
- **Todo corre en el aparato:** cero peticiones de red después de cargar. Ningún dato sale del celular
  (son datos de hospitales: es un argumento de venta, se dice en pantalla en una línea).
- Datos de ejemplo FICTICIOS y marcados: unidades médicas inventadas («Centro de Salud Ejemplo …»),
  insumos comunes con claves con el formato del Compendio Nacional de Insumos para la Salud
  (`GGG.GGG.EEEE.VV`, p. ej. 010.000.0104.00 Paracetamol 500 mg).
- Español de México, natural, en palabras de un almacenista (no de programador). Errores que dicen qué
  pasó y qué hacer.
- Licencia: todos los derechos reservados (copiar el estilo de `~/Proyectos/crm-dental-publico/LICENSE`).

## Stack
Rust → WebAssembly con Leptos (CSR) y `trunk`, como `~/Proyectos/punto-de-venta/app` (mismo rustc 1.100
de Fedora, sin rustup; mirar su Cargo.toml y su CLAUDE.md para trampas ya pagadas). Leer Excel con
`calamine`, escribir el reporte con `rust_xlsxwriter` (feature wasm), CSV también. El motor (reglas) en un
módulo sin Leptos, probado con `cargo test`.

## Topes (se miden y se escriben aquí con su número, antes/después)
- Descarga total ≤ 1.5 MB transferidos (gzip/brotli); primer contenido útil < 1.5 s en un celular medio
  (Chrome con CPU ×4 y red «Fast 4G»).
- Revisar 10,000 renglones < 500 ms con CPU ×4; generar el Excel del reporte < 1 s.
- Toque ≥ 44 px, contraste AA, 390 px de ancho sin desbordes; también 1280 (PC) bien compuesto.
- Reacción al toque en el siguiente cuadro; animaciones 120–240 ms, un solo reloj.

## Voz visual
Paleta de Diego: noche azul `#0B1220`, hueso `#EDE6D6`, un acento ámbar `#F5B455`; tema claro (hueso)
por defecto porque se verá de día en un celular, oscuro opcional por `prefers-color-scheme`. Tokens en
CSS, nunca colores a mano. Una familia de letra (Inter del sistema o similar ligera).
