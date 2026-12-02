#!/bin/sh
# Gancho post_build de Trunk: pone en la CSP de index.html el hash sha256 de cada <script> en línea
# que inyecta Trunk (sin esto el navegador no lo ejecuta y la app no arranca).
set -e
python3 - "$TRUNK_STAGING_DIR/index.html" <<'PY'
import base64, hashlib, re, sys
ruta = sys.argv[1]; html = open(ruta, encoding="utf-8").read()
hashes = ["'sha256-%s'" % base64.b64encode(hashlib.sha256(m.encode()).digest()).decode()
          for m in re.findall(r"<script(?![^>]*\bsrc=)[^>]*>(.*?)</script>", html, re.S)]
html = html.replace("__HASH_SCRIPT__", " ".join(hashes))
open(ruta, "w", encoding="utf-8").write(html)
PY
