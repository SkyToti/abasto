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
**Desde el 2026-12-01 manda el cuadro B** (`cuadros/b-corporativo.html`, titular-frase de `a-ejecutivo.html`):
fondo #F3F5F8, paneles blancos con borde 1 px y radio 8 SIN sombra, barra azul marino de 56 px, ámbar solo en la
marca y el indicador de pestaña, botón primario azul marino, rojo/ámbar/verde solo con significado, chips de radio 4,
tablas (en celular, renglones compactos), claves en monoespaciada del sistema. Inter auto-alojada en
`public/fuentes/` (latín, 400/500/600, 65 KB, licencia OFL al lado).

## Mapa (2026-12-01)
- **Construir:** `trunk build --release` → `dist/` (rustc 1.100 de Fedora; Trunk 0.21 usa su wasm-bindgen 0.2.130 de
  `~/.cache/trunk`, por eso va fijado `=0.2.130` en Cargo.toml). Gancho `herramientas/csp.sh` pone el hash del script en la CSP.
- **Probar el motor:** `cargo test` (34 pruebas; cada regla con su caso negativo). Archivos para el navegador:
  `cargo test archivos_de_prueba -- --ignored` → `medidas/ejemplo-10k.xlsx` y `medidas/columnas-mal.csv`.
- **Servir y medir:** `npx serve@14 dist -l 3320 -s` y luego `node herramientas/medir.mjs capturas` (Playwright de
  `~/Proyectos/portafolio/node_modules`; el de landing-yacontesto ya no existe). Escribe `medidas/medidas.json`.
- `src/motor/` (sin Leptos): `fecha` · `catalogo` (8 unidades, 40 insumos de EJEMPLO) · `datos` (renglones crudos) ·
  `reglas` (las 7 reglas + catálogo deducido para archivos propios) · `abasto` (semáforo, caducidades, recetas) ·
  `ejemplo` (semilla fija 20261202, fechas alrededor de hoy) · `leer` (xlsx/csv, sinónimos de encabezados) ·
  `escribir` (plantilla con tablas, listas y validaciones; reporte con tablero, 2 gráficas nativas, tablas de Excel con
  totales ya calculados, formato condicional, impresión horizontal con encabezado y pie) · `pruebas`.
- `src/ui/`: `mod.rs` (estado, pestañas, carga de archivos) · `revisar.rs` · `abasto.rs` · `reporte.rs` · `navegador.rs`.
- Reglas de referencia de la investigación: meta de recetas completas ≥ 84 % (verde), crítico ≤ 75.6 % (rojo);
  recepción: < 9 meses de vida no se recibe, < 12 meses carta de canje (INSABI/UNOPS 2021).
- Archivo propio sin catálogo: unidades dadas de alta = las de ejemplo + las que aparecen ≥ 3 veces (si no son dedazo
  de otra); claves = las de ejemplo + las de su inventario. Se dice en pantalla.

## Números medidos (2026-12-01, Chrome sin ventana, 390×844, CPU ×4, red «Fast 4G» 9 Mbps/165 ms)
Antes = primera versión (tarjetas, sin fuente propia) · después = rediseño B con Inter auto-alojada · tercer número = Excel
de nivel (tablero con gráficas, tablas, validaciones; mismo día).
| Qué | Tope | Antes → después | Cómo |
|---|---|---|---|
| Descarga total transferida | ≤ 1.5 MB | 483 → 550 → 588 KB (gzip de `serve`; +65 KB de Inter; el Excel de nivel suma 31 KB al wasm: brotli 402 → 433 KB) | `medir.mjs` `carga.transferido_kb` |
| Peticiones al cargar | — | 4 → 7 (las 3 fuentes, todas del mismo origen) | `carga.peticiones` |
| Primer contenido útil (indicadores pintados) | < 1.5 s | 1,110 → 1,185 → 1,222 ms (primer pintado 396 → 472 → 460 ms) | `carga.primer_contenido_util_ms` |
| Revisar 10,000 renglones (reglas + abasto) | < 500 ms | 62 → 62 → 60 ms mediana de 5 | `revisar_10k_ms_cpu4` |
| Tu Excel de 10,000 renglones: de elegirlo a verlo | — | 400 → 413 → 391 ms mediana de 3 | `tu_excel_10k` |
| Generar el reporte .xlsx del mes con 10,000 renglones | < 1 s | 38 → 37 → 50 ms mediana de 5 (el primero 131 ms); 32 → 46 KB con gráficas y tablas | `reporte_10k_ms_cpu4` |
| Peticiones de red después de cargar | 0 | 0 → 0 | `red_despues_de_cargar` |
| Memoria tras 20 idas y vueltas ejemplo ↔ 10,000 renglones | sin crecer | JS 2.66 → 2.73 → 2.75 MB · wasm 9.3 → 9.3 → 9.4 MB | `memoria_20_vueltas` |
| Desbordes a 390 y 1280; toques < 44 px en celular | 0 | 0 y 0 → 0 y 0 (3 pantallas, error, oscuro) | `revision_visual` |
| Contraste de los pares de tokens (claro y oscuro) | AA ≥ 4.5 | mín. 5.47 → 4.70 (verde sobre su fondo tenue) | cálculo WCAG |
Nota: el gris de B (#718096) daba 4.0 sobre blanco (no pasa AA); se usa #5E6A7E (5.47).
Capturas en `capturas/` (390 y 1280: arranque, revisar, abasto, reporte, error de columnas, tu Excel de 10k, oscuro).
Excel en `capturas/excel/` (LibreOffice → pdf → png a 70 ppp): reporte del mes completo (9 págs.), plantilla (3) y
portada del reporte de 10,000 renglones hecho en el navegador. Regenerar: `cargo test --release excel_para_revisar
-- --ignored` → `medidas/reporte-mes.xlsx`, `reporte-mes-10k-nativo.xlsx`, `plantilla.xlsx`; luego
`soffice --headless --convert-to pdf` y `pdftoppm -png -r 70`.

## Flojo / pendiente
- El servidor de los cuadros ocupa el 3320: para medir se sirve `dist/` en otro puerto y se pasa `URL=…`.
- No probado en un celular real ni dentro del navegador de WhatsApp (la descarga de un blob puede no funcionar
  en el navegador interno de WhatsApp en Android: abrir en Chrome/Safari). Sin `og:image` (falta la URL pública).
- Sin publicar: falta decidir hosting (cualquier estático sirve `dist/`).
- Excel revisado solo en LibreOffice 26.2: ahí NO se ven las rayas alternas ni el borde de totales del estilo de tabla
  «Medium 2» (Excel sí los pinta). Falta abrirlo en Excel real y en el visor de WhatsApp/iPhone. Validaciones,
  tablas y gráficas comprobadas en el XML (`zipfile`) y con calamine en `cargo test`.
