// Mide Abasto en Chrome sin ventana, como un celular medio (CPU ×4, red «Fast 4G»), y toma capturas.
// Uso: node herramientas/medir.mjs [carpeta_capturas]   (con `npx serve@14 dist -l 3320 -s` corriendo)
// Variables: URL (por omisión http://127.0.0.1:3320/), PLAYWRIGHT (ruta del paquete playwright).
import { createRequire } from "node:module";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT || "/home/skytoti/Proyectos/portafolio/node_modules/playwright");
const URL = process.env.URL || "http://127.0.0.1:3320/";
const CAPTURAS = process.argv[2] || "capturas";
const RAIZ = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
fs.mkdirSync(CAPTURAS, { recursive: true });

// Preajuste «Fast 4G» de Chrome DevTools: 9 Mbps de bajada, 1.5 de subida, 60 ms (con sus factores de ajuste).
const FAST_4G = { offline: false, downloadThroughput: (9e6 / 8) * 0.9, uploadThroughput: (1.5e6 / 8) * 0.9, latency: 60 * 2.75 };
const mediana = (v) => { const s = [...v].sort((a, b) => a - b); return s[Math.floor(s.length / 2)]; };
const msDe = (t) => { const m = /([\d,]+)\sms|menos de 1\sms/.exec(t || ""); return m ? (m[1] ? Number(m[1].replace(/,/g, "")) : 0.5) : NaN; };

const navegador = await chromium.launch();
const res = {};

// ---------------- 1. Medidas con CPU ×4 y red Fast 4G ----------------
{
  const ctx = await navegador.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true, acceptDownloads: true });
  // Guarda la memoria del WebAssembly para medir si crece.
  await ctx.addInitScript(() => {
    for (const f of ["instantiate", "instantiateStreaming"]) {
      const orig = WebAssembly[f];
      WebAssembly[f] = async (...a) => { const r = await orig.apply(WebAssembly, a); const m = (r.instance || r).exports?.memory; if (m) globalThis.__memoria = m; return r; };
    }
  });
  const page = await ctx.newPage();
  const cdp = await ctx.newCDPSession(page);
  await cdp.send("Network.enable");
  await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
  await cdp.send("Network.emulateNetworkConditions", FAST_4G);
  await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
  let bytes = 0; const peticiones = []; let despues = [];
  let listo = false;
  cdp.on("Network.requestWillBeSent", (e) => { peticiones.push(e.request.url); if (listo) despues.push(e.request.url); });
  cdp.on("Network.loadingFinished", (e) => { bytes += e.encodedDataLength; });

  await page.goto(URL, { waitUntil: "commit" });
  await page.waitForSelector(".kpi strong.tiempo", { timeout: 60000 });
  const util = await page.evaluate(() => performance.now());
  const fcp = await page.evaluate(() => performance.getEntriesByName("first-contentful-paint")[0]?.startTime ?? null);
  await page.waitForLoadState("load");
  await page.waitForTimeout(500);
  listo = true;
  res.carga = { primer_contenido_util_ms: Math.round(util), primer_pintado_ms: fcp && Math.round(fcp), transferido_kb: +(bytes / 1024).toFixed(1), peticiones: peticiones.length };
  res.revision_ejemplo_ms_cpu4 = msDe(await page.locator(".kpi strong.tiempo").textContent());

  // Archivo grande de ejemplo (10,000 renglones): tiempo de revisión que mide la app.
  const grandes = [];
  for (let i = 0; i < 5; i++) {
    await page.getByRole("button", { name: /Probar con 10,000/ }).click();
    await page.waitForFunction(() => /10,0\d\d/.test(document.querySelector(".kpis")?.textContent || ""), null, { timeout: 60000 });
    grandes.push(msDe(await page.locator(".kpi strong.tiempo").textContent()));
    await page.getByRole("button", { name: /Volver a los datos/ }).click();
    await page.waitForFunction(() => !/10,0\d\d/.test(document.querySelector(".kpis")?.textContent || "") && !document.querySelector(".encabezado .barra-espera"));
  }
  res.revisar_10k_ms_cpu4 = { mediana: mediana(grandes), corridas: grandes };

  // Tu Excel de 10,000 renglones: de elegir el archivo a ver el resultado (leer + revisar + pintar).
  const xlsx = path.join(RAIZ, "medidas/ejemplo-10k.xlsx");
  const propios = []; const propiosRevision = [];
  for (let i = 0; i < 3; i++) {
    const t0 = await page.evaluate(() => performance.now());
    await page.locator('input[type="file"]').setInputFiles(xlsx);
    await page.waitForFunction(() => /ejemplo-10k\.xlsx/.test(document.querySelector(".fuente-nombre")?.textContent || "") && !document.querySelector(".encabezado .barra-espera"), null, { timeout: 60000 });
    const t1 = await page.evaluate(() => performance.now());
    propios.push(Math.round(t1 - t0));
    propiosRevision.push(msDe(await page.locator(".kpi strong.tiempo").textContent()));
    await page.getByRole("button", { name: /Volver a los datos/ }).click();
    await page.waitForFunction(() => !/ejemplo-10k/.test(document.querySelector(".fuente-nombre")?.textContent || ""));
  }
  res.tu_excel_10k = { de_elegir_a_ver_ms_mediana: mediana(propios), corridas: propios, revision_ms: propiosRevision };

  // Reporte del mes con el archivo grande cargado.
  await page.getByRole("button", { name: /Probar con 10,000/ }).click();
  await page.waitForFunction(() => /10,0\d\d/.test(document.querySelector(".kpis")?.textContent || ""));
  await page.getByRole("tab", { name: "Reporte" }).click();
  await page.getByRole("radio", { name: "Mes" }).click();
  const reportes = [];
  for (let i = 0; i < 5; i++) {
    const [descarga] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: /Descargar reporte/ }).click()]);
    await page.waitForSelector(".listo");
    reportes.push(msDe(await page.locator(".listo .sub").textContent()));
    if (i === 0) {
      const destino = path.join(RAIZ, "medidas/reporte-mes-10k.xlsx");
      await descarga.saveAs(destino);
      res.reporte_kb = +(fs.statSync(destino).size / 1024).toFixed(1);
      res.reporte_es_xlsx = fs.readFileSync(destino).subarray(0, 2).toString() === "PK";
    }
  }
  res.reporte_10k_ms_cpu4 = { mediana: mediana(reportes), corridas: reportes };

  // Memoria: 20 idas y vueltas entre ejemplo y archivo grande no deben hacer crecer la memoria.
  await page.getByRole("tab", { name: "Revisar captura" }).click();
  await cdp.send("Emulation.setCPUThrottlingRate", { rate: 1 });
  const heap = async () => { await cdp.send("HeapProfiler.collectGarbage"); const h = await cdp.send("Runtime.getHeapUsage"); const w = await page.evaluate(() => performance.memory?.usedJSHeapSize ?? 0); return { js: h.usedSize, w }; };
  await cdp.send("HeapProfiler.enable");
  const vueltas = async (n) => {
    for (let i = 0; i < n; i++) {
      await page.getByRole("button", { name: /Volver a los datos/ }).click();
      await page.waitForFunction(() => !/10,0\d\d/.test(document.querySelector(".kpis")?.textContent || "") && !document.querySelector(".encabezado .barra-espera"));
      await page.getByRole("button", { name: /Probar con 10,000/ }).click();
      await page.waitForFunction(() => /10,0\d\d/.test(document.querySelector(".kpis")?.textContent || "") && !document.querySelector(".encabezado .barra-espera"));
    }
  };
  await vueltas(3);
  const wasmMem = () => page.evaluate(() => { const m = globalThis.__memoria; return m ? m.buffer.byteLength : null; });
  const a = await heap(); const wa = await wasmMem();
  await vueltas(20);
  const b = await heap(); const wb = await wasmMem();
  res.memoria_20_vueltas = { js_antes_mb: +(a.js / 1048576).toFixed(2), js_despues_mb: +(b.js / 1048576).toFixed(2), wasm_antes_mb: wa && +(wa / 1048576).toFixed(1), wasm_despues_mb: wb && +(wb / 1048576).toFixed(1) };

  res.red_despues_de_cargar = despues;
  await ctx.close();
}

// ---------------- 2. Capturas y revisión de desbordes y tamaños de toque ----------------
async function revisarPantalla(page, nombre) {
  const r = await page.evaluate(() => {
    const ancho = document.documentElement.clientWidth;
    const desborda = document.documentElement.scrollWidth > ancho;
    const fuera = [...document.querySelectorAll("main *, header *, footer *")].filter((e) => { const b = e.getBoundingClientRect(); return b.width > 0 && (b.right > ancho + 1 || b.left < -1); }).slice(0, 5).map((e) => e.className || e.tagName);
    const chicos = [...document.querySelectorAll("button, a, label.boton, summary, [role=tab], [role=radio]")].filter((e) => { const b = e.getBoundingClientRect(); return b.width > 0 && b.height > 0 && (b.height < 44 || b.width < 44); }).slice(0, 8).map((e) => `${e.tagName}.${e.className}:${Math.round(e.getBoundingClientRect().width)}x${Math.round(e.getBoundingClientRect().height)}`);
    return { desborda, fuera, chicos: matchMedia("(pointer: coarse)").matches ? chicos : [] };
  });
  return { [nombre]: r };
}

const revision = {};
for (const [w, h, movil] of [[390, 844, true], [1280, 800, false]]) {
  for (const tema of ["light", "dark"]) {
    if (tema === "dark" && !movil) continue;
    const ctx = await navegador.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: movil ? 2 : 1, isMobile: movil, hasTouch: movil, colorScheme: tema, acceptDownloads: true });
    const page = await ctx.newPage();
    const pre = tema === "dark" ? `${w}-oscuro` : `${w}`;
    if (tema === "light") {
      // Arranque: se pinta antes de que llegue el WebAssembly.
      await page.route(/\.wasm$/, async (ruta) => { await new Promise((r) => setTimeout(r, 1500)); try { await ruta.continue(); } catch {} });
      await page.goto(URL, { waitUntil: "commit" });
      await page.waitForSelector("#arranque");
      await page.screenshot({ path: `${CAPTURAS}/${pre}-0-arranque.png` });
      await page.unroute(/\.wasm$/);
    }
    await page.goto(URL);
    await page.waitForSelector(".kpi strong.tiempo");
    await page.waitForTimeout(300);
    if (tema === "light") {
      await page.screenshot({ path: `${CAPTURAS}/${pre}-1-revisar.png` });
      await page.locator("details.tipo summary").first().click();
      await page.locator("details.tipo summary").nth(1).click();
      await page.waitForTimeout(250);
      await page.screenshot({ path: `${CAPTURAS}/${pre}-1-revisar-completa.png`, fullPage: true });
      Object.assign(revision, await revisarPantalla(page, `${pre}-revisar`));
    }
    await page.getByRole("tab", { name: "Abasto" }).click();
    await page.waitForTimeout(300);
    await page.screenshot({ path: `${CAPTURAS}/${pre}-2-abasto.png` });
    await page.screenshot({ path: `${CAPTURAS}/${pre}-2-abasto-completa.png`, fullPage: true });
    Object.assign(revision, await revisarPantalla(page, `${pre}-abasto`));
    if (tema === "light") {
      await page.getByRole("tab", { name: "Reporte" }).click();
      await page.waitForTimeout(250);
      await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: /Descargar reporte/ }).click()]);
      await page.waitForSelector(".listo");
      await page.screenshot({ path: `${CAPTURAS}/${pre}-3-reporte.png`, fullPage: !movil });
      Object.assign(revision, await revisarPantalla(page, `${pre}-reporte`));
      // Error: un CSV con columnas que faltan.
      await page.getByRole("tab", { name: "Revisar captura" }).click();
      await page.locator('input[type="file"]').setInputFiles(path.join(RAIZ, "medidas/columnas-mal.csv"));
      await page.waitForSelector(".aviso-error");
      await page.waitForTimeout(200);
      await page.screenshot({ path: `${CAPTURAS}/${pre}-4-error-columnas.png` });
      Object.assign(revision, await revisarPantalla(page, `${pre}-error`));
      // Archivo propio cargado (10,000 renglones).
      await page.locator('input[type="file"]').setInputFiles(path.join(RAIZ, "medidas/ejemplo-10k.xlsx"));
      await page.waitForFunction(() => /ejemplo-10k/.test(document.querySelector(".fuente-nombre")?.textContent || "") && !document.querySelector(".encabezado .barra-espera"));
      await page.waitForTimeout(200);
      await page.screenshot({ path: `${CAPTURAS}/${pre}-5-tu-excel-10k.png` });
    }
    await ctx.close();
  }
}
res.revision_visual = revision;

await navegador.close();
fs.writeFileSync(path.join(RAIZ, "medidas/medidas.json"), JSON.stringify(res, null, 2));
console.log(JSON.stringify(res, null, 2));
