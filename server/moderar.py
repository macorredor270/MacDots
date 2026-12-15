"""Moderación desde el propio servidor:
docker exec macdots-comunidad python3 moderar.py listar|estado|resumen [reiniciar]|fallos|borrar N|vetar N|aviso [TEXTO]

`aviso "Mantenimiento a las 18:00"` lo enseña a todos al momento; `aviso` sin texto lo quita."""

import json
import os
import sys
import urllib.error
import urllib.request

accion = sys.argv[1] if len(sys.argv) > 1 else "listar"
orden = {"accion": accion}
if accion in ("borrar", "vetar"):
    if len(sys.argv) < 3 or not sys.argv[2].isdigit():
        sys.exit(f"uso: moderar.py {accion} NÚMERO")
    orden["n"] = int(sys.argv[2])
if accion == "aviso":
    orden["texto"] = " ".join(sys.argv[2:])
if accion == "resumen" and sys.argv[2:3] == ["reiniciar"]:
    orden["texto"] = "reiniciar"
peticion = urllib.request.Request(
    f"http://127.0.0.1:{os.environ.get('PUERTO', '8787')}/admin",
    json.dumps(orden).encode(),
    {"Content-Type": "application/json", "Authorization": f"Bearer {os.environ.get('ADMIN_TOKEN', '')}"},
)
try:
    with urllib.request.urlopen(peticion, timeout=10) as r:
        datos = json.load(r)
except urllib.error.HTTPError as e:
    sys.exit(f"{e.code}: {e.read().decode()}")
if accion == "listar":
    for m in datos["mensajes"]:
        archivo = f"[{m['archivo']['nombre']}] " if m["archivo"] else ""
        aviso = f"  ({m['denuncias']} denuncias)" if m["denuncias"] else ""
        print(f"{m['n']:>6}  {m['apodo']}#{m['de'][:4]}: {archivo}{m['texto']}{aviso}")
elif accion == "resumen":
    print(f"Versión actual {datos['version_actual'] or '-'}: {datos['equipos_version_actual']} equipos"
          f" ({datos['ultimas_24h']} en las últimas 24 h)")
    for v, n in datos["por_version"].items():
        print(f"  {v:<10} {n} equipos")
    print(f"Equipos distintos: {datos['equipos_total']} · modelos: {datos['modelos']}")
    print(f"Conectados ahora: {datos['conectados']} · pico: {datos['pico']} {datos['pico_cuando']}"
          f" · cuentas de chat: {datos['usuarios']}")
    print(f"Fallos: {datos['fallos']} ({datos['fallos_con_incidencia']} con incidencia en GitHub)")
elif accion == "fallos":
    for f in datos["fallos"]:
        print(f"{f['veces']:>5}x {f['equipos']:>3} eq  {f['origen']:<10} {f['version']:<7} {f['mensaje'][:70]}  {f['issue']}")
else:
    print(json.dumps(datos, indent=2))
