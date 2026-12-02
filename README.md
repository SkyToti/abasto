# Abasto

Revisa en segundos los pedidos, el inventario y las recetas de un distribuidor de medicamentos y material de
curación: qué está mal capturado, qué falta surtir, qué lote está por caducar y cuántas recetas se surten
completas por unidad médica. Con un toque arma el reporte en Excel del día, la semana o el mes.

**Pruébalo:** https://skytoti.github.io/abasto/ (celular o PC). Trae datos de ejemplo; también acepta tu propio
Excel o CSV con la plantilla que se descarga ahí mismo.

- **Nada sale del aparato:** el archivo se lee y se revisa en el navegador; no hay servidor ni base de datos.
- **Rápido en un celular:** revisa 10,000 renglones en ~60 ms y arma el reporte en ~40 ms (medido con el
  procesador de la PC frenado ×4 para parecerse a un celular medio). La página pesa menos de 0.5 MB.
- Reglas de captura: claves con formato del Compendio Nacional, claves fuera de catálogo, unidades no dadas de
  alta, pedidos duplicados, cantidades imposibles, fechas imposibles y lotes caducados contados como existencia.
- Indicadores: pendiente por surtir con semáforo, caducidades (30 y 90 días, recepción con menos de 9 o 12
  meses de vida) y porcentaje de recetas surtidas completas contra una meta de referencia de 84 %.

Hecho en Rust compilado para el navegador (Leptos, calamine, rust_xlsxwriter), con 33 pruebas automáticas del
motor. Los datos de ejemplo son ficticios: unidades médicas inventadas y un catálogo de ejemplo.

Código público para leer y evaluar, **no software libre**: todos los derechos reservados ([LICENSE](LICENSE)).
Diego Javier Benítez Castellanos · [skytoti.github.io](https://skytoti.github.io)
