"""Avisador: lleva a GitHub los fallos que se repiten.

Es el único proceso con el token de GitHub y con salida a internet; el servidor
de comunidad sigue en su red cerrada. Cada 5 minutos pide los fallos pendientes
por la API de administración, abre la incidencia y le devuelve el enlace.

Variables: ADMIN_TOKEN, GITHUB_TOKEN (fino: solo «Issues: write» en el repositorio),
GITHUB_REPO (por defecto macorredor270/MacDots), COMUNIDAD (http://comunidad:8787)."""

import json
import os
import sys
import time
import urllib.error
import urllib.request

COMUNIDAD = os.environ.get("COMUNIDAD", "http://comunidad:8787").rstrip("/")
REPO = os.environ.get("GITHUB_REPO", "macorredor270/MacDots")
ADMIN = os.environ.get("ADMIN_TOKEN", "")
TOKEN = os.environ.get("GITHUB_TOKEN", "")
API = os.environ.get("GITHUB_API", "https://api.github.com").rstrip("/")
CADA = int(os.environ.get("CADA", "300"))


def pedir(url: str, datos: dict, token: str, extra: dict | None = None) -> dict:
    cabeceras = {"Content-Type": "application/json", "Authorization": f"Bearer {token}",
                 "User-Agent": "macdots-avisador", **(extra or {})}
    req = urllib.request.Request(url, json.dumps(datos).encode(), cabeceras)
    with urllib.request.urlopen(req, timeout=20) as r:
        return json.load(r)


def admin(accion: str, n: object = None, texto: object = None) -> dict:
    return pedir(f"{COMUNIDAD}/admin", {"accion": accion, "n": n, "texto": texto}, ADMIN)


def github(ruta: str, datos: dict) -> dict:
    return pedir(f"{API}/repos/{REPO}{ruta}", datos, TOKEN,
                 {"Accept": "application/vnd.github+json", "X-GitHub-Api-Version": "2022-11-28"})


def ronda() -> None:
    p = admin("pendientes")
    for f in p["nuevos"]:
        issue = github("/issues", {"title": f["titulo"], "body": f["cuerpo"]})
        admin("issue", f["firma"], issue["html_url"])
        print(f"incidencia {issue['html_url']} ({f['firma']})", flush=True)
    for c in p["comentar"]:
        numero = c["issue"].rstrip("/").rsplit("/", 1)[-1]
        github(f"/issues/{numero}/comments", {
            "body": f"Visto {c['veces']} veces en {c['equipos']} equipos (última versión: {c['version']})."})
        admin("comentado", c["firma"], c["veces"])


def main() -> None:
    if not ADMIN or not TOKEN:
        sys.exit("faltan ADMIN_TOKEN o GITHUB_TOKEN: no hago nada")
    while True:
        try:
            ronda()
        except (urllib.error.URLError, OSError, KeyError, ValueError) as e:
            print(f"ronda fallida: {e}", flush=True)
        time.sleep(CADA)


if __name__ == "__main__":
    main()
