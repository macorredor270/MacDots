"""Moderación desde el propio servidor:
docker exec macdots-comunidad python3 moderar.py listar|estado|borrar N|vetar N|aviso [TEXTO]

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
else:
    print(json.dumps(datos, indent=2))
