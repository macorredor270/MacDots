"""Informes de fallos y lista de compatibilidad de MacDots.

Los equipos mandan errores ya limpios de datos personales; aquí se limpian otra
vez (no se confía en el cliente), se agrupan por firma y, cuando un fallo se
repite, se abre una incidencia en GitHub con el token del servidor. El token
nunca sale del servidor.

La compatibilidad es una fila por equipo y versión: modelo, CPU, GPU, distro y
cómo terminó la instalación. Es pública agrupada por modelo.
"""

from __future__ import annotations

import hashlib
import json
import re
import sqlite3
import time
import unicodedata

ESQUEMA = """
CREATE TABLE IF NOT EXISTS fallos(firma TEXT PRIMARY KEY, origen TEXT, version TEXT,
  mensaje TEXT, pila TEXT, sistema TEXT, veces INTEGER, primero REAL, ultimo REAL,
  issue TEXT DEFAULT '', avisado INTEGER DEFAULT 0);
CREATE TABLE IF NOT EXISTS fallos_equipos(firma TEXT, equipo TEXT, PRIMARY KEY(firma, equipo));
CREATE TABLE IF NOT EXISTS compat(equipo TEXT, version TEXT, modelo TEXT, cpu TEXT, gpu TEXT,
  distro TEXT, arranque TEXT, resultado TEXT, fases TEXT, t REAL, PRIMARY KEY(equipo, version));
CREATE TABLE IF NOT EXISTS incidencias_dia(dia TEXT PRIMARY KEY, n INTEGER);
"""

ORIGENES = {"shell", "instalador", "mac", "actualizador"}
RESULTADOS = {"ok", "avisos", "fallos"}
VERSION = re.compile(r"v?\d{1,3}(\.\d{1,3}){0,3}")

# Lo que no debe llegar a GitHub aunque el cliente se equivoque.
_PRIVADO = [
    (re.compile(r"/home/[^/\s:]+"), "~"),
    (re.compile(r"/run/user/\d+"), "/run/user/N"),
    (re.compile(r"/var/home/[^/\s:]+"), "~"),
    (re.compile(r"[\w.+-]+@[\w-]+\.[\w.-]+"), "<correo>"),
    (re.compile(r"\b(?:\d{1,3}\.){3}\d{1,3}\b"), "<ip>"),
    (re.compile(r"\b(?:[0-9a-fA-F]{1,4}:){4,7}[0-9a-fA-F]{1,4}\b"), "<ip>"),
    (re.compile(r"\b(?:[0-9a-fA-F]{2}:){5}[0-9a-fA-F]{2}\b"), "<mac>"),
    (re.compile(r"\b[0-9a-fA-F]{32,}\b"), "<clave>"),
    (re.compile(r"(?i)(token|clave|password|contraseña|secret|bearer)[=: ]+\S+"), r"\1=<oculto>"),
    (re.compile(r"(?i)ssid[=: ]+\S+"), "ssid=<oculto>"),
]


def privado_fuera(texto: str) -> str:
    for patron, cambio in _PRIVADO:
        texto = patron.sub(cambio, texto)
    return texto


def linea(texto: object, maximo: int) -> str:
    if not isinstance(texto, str):
        return ""
    texto = "".join(" " if c.isspace() else c for c in texto)
    texto = "".join(c for c in texto if unicodedata.category(c)[0] != "C")
    return privado_fuera(" ".join(texto.split()))[:maximo]


def bloque(texto: object, maximo: int, lineas: int = 40) -> str:
    """Varias líneas (una pila), sin controles ni datos privados."""
    if not isinstance(texto, str):
        return ""
    limpias = []
    for fila in texto.splitlines()[:lineas]:
        fila = "".join(c for c in fila if unicodedata.category(c)[0] != "C" or c == "\t")
        limpias.append(privado_fuera(fila.rstrip())[:300])
    return "\n".join(limpias)[:maximo]


def firma_de(origen: str, mensaje: str, pila: str) -> str:
    """Mismo fallo en otra versión o línea → misma firma: sin números ni rutas."""
    marcos = [re.sub(r"[:@].*", "", f.strip()) for f in pila.splitlines() if f.strip()][:4]
    base = re.sub(r"\d+", "N", mensaje) + "|" + "|".join(marcos)
    return hashlib.sha256(f"{origen}|{base}".encode()).hexdigest()[:24]


class Informes:
    def __init__(self, db: sqlite3.Connection, reloj=time.time, maximo_dia: int = 10):
        self.db = db
        self.reloj = reloj
        self.maximo_dia = maximo_dia
        self.db.executescript(ESQUEMA)

    # ── fallos ──────────────────────────────────────────────────────
    def fallo(self, equipo: str, datos: dict) -> dict:
        origen = linea(datos.get("origen"), 20)
        if origen not in ORIGENES:
            raise ValueError("origen no válido")
        mensaje = linea(datos.get("mensaje"), 300)
        if not mensaje:
            raise ValueError("falta el mensaje")
        version = linea(datos.get("version"), 20)
        if not VERSION.fullmatch(version):
            version = "?"
        pila = bloque(datos.get("pila"), 4000)
        sistema = datos.get("sistema") if isinstance(datos.get("sistema"), dict) else {}
        sistema = {k: linea(sistema.get(k), 80) for k in ("distro", "kernel", "hyprland", "gpu") if sistema.get(k)}
        firma = firma_de(origen, mensaje, pila)
        ahora = self.reloj()
        fila = self.db.execute("SELECT * FROM fallos WHERE firma=?", (firma,)).fetchone()
        if fila:
            self.db.execute(
                "UPDATE fallos SET veces=veces+1, ultimo=?, version=? WHERE firma=?", (ahora, version, firma))
        else:
            self.db.execute(
                "INSERT INTO fallos(firma, origen, version, mensaje, pila, sistema, veces, primero, ultimo)"
                " VALUES(?,?,?,?,?,?,1,?,?)",
                (firma, origen, version, mensaje, pila, json.dumps(sistema, ensure_ascii=False), ahora, ahora))
        self.db.execute("INSERT OR IGNORE INTO fallos_equipos VALUES(?,?)", (firma, equipo))
        return {"ok": True, "firma": firma}

    def equipos(self, firma: str) -> int:
        return self.db.execute("SELECT COUNT(*) FROM fallos_equipos WHERE firma=?", (firma,)).fetchone()[0]

    def para_github(self) -> list[sqlite3.Row]:
        """Fallos sin incidencia que ya se repitieron: en 2 equipos o 3 veces."""
        filas = self.db.execute("SELECT * FROM fallos WHERE issue='' ORDER BY ultimo DESC LIMIT 50").fetchall()
        return [f for f in filas if f["veces"] >= 3 or self.equipos(f["firma"]) >= 2]

    def para_comentar(self) -> list[tuple[sqlite3.Row, int]]:
        """Incidencias abiertas que cruzaron 10, 50, 250… apariciones desde el último aviso."""
        salida = []
        for f in self.db.execute("SELECT * FROM fallos WHERE issue!=''"):
            umbral = next((u for u in (10, 50, 250, 1000) if f["veces"] >= u > f["avisado"]), 0)
            if umbral:
                salida.append((f, umbral))
        return salida

    def cupo_de_hoy(self) -> bool:
        """Como mucho `maximo_dia` incidencias nuevas al día: nadie puede llenar GitHub."""
        dia = time.strftime("%Y-%m-%d", time.gmtime(self.reloj()))
        fila = self.db.execute("SELECT n FROM incidencias_dia WHERE dia=?", (dia,)).fetchone()
        return (fila["n"] if fila else 0) < self.maximo_dia

    def anotar_issue(self, firma: str, url: str) -> None:
        dia = time.strftime("%Y-%m-%d", time.gmtime(self.reloj()))
        self.db.execute("UPDATE fallos SET issue=?, avisado=veces WHERE firma=?", (url, firma))
        self.db.execute(
            "INSERT INTO incidencias_dia VALUES(?,1) ON CONFLICT(dia) DO UPDATE SET n=n+1", (dia,))

    def anotar_aviso(self, firma: str, veces: int) -> None:
        self.db.execute("UPDATE fallos SET avisado=? WHERE firma=?", (veces, firma))

    def texto_issue(self, f: sqlite3.Row) -> tuple[str, str]:
        sistema = json.loads(f["sistema"] or "{}")
        titulo = f"[fallo automático] {f['origen']}: {f['mensaje']}"[:200]
        cuerpo = "\n".join([
            "Informe automático y anónimo enviado por MacDots.",
            "",
            f"- **Componente:** {f['origen']}",
            f"- **Versión:** {f['version']}",
            f"- **Veces:** {f['veces']} en {self.equipos(f['firma'])} equipos",
            *[f"- **{k.capitalize()}:** {v}" for k, v in sistema.items()],
            f"- **Firma:** `{f['firma']}`",
            "",
            "```",
            f["mensaje"],
            f["pila"] or "(sin pila)",
            "```",
        ])
        return titulo, cuerpo

    def lista_fallos(self, n: int = 20) -> list[dict]:
        filas = self.db.execute("SELECT * FROM fallos ORDER BY veces DESC LIMIT ?", (n,)).fetchall()
        return [{"firma": f["firma"], "origen": f["origen"], "mensaje": f["mensaje"], "veces": f["veces"],
                 "equipos": self.equipos(f["firma"]), "version": f["version"], "issue": f["issue"]} for f in filas]

    # ── compatibilidad ──────────────────────────────────────────────
    def compat(self, equipo: str, datos: dict) -> dict:
        resultado = linea(datos.get("resultado"), 10)
        if resultado not in RESULTADOS:
            raise ValueError("resultado no válido")
        modelo = linea(datos.get("modelo"), 80) or "Desconocido"
        version = linea(datos.get("version"), 20)
        if not VERSION.fullmatch(version):
            version = "?"
        fases = datos.get("fases") if isinstance(datos.get("fases"), list) else []
        fases = sorted({linea(f, 30) for f in fases[:20] if linea(f, 30)})
        self.db.execute(
            "INSERT OR REPLACE INTO compat VALUES(?,?,?,?,?,?,?,?,?,?)",
            (equipo, version, modelo, linea(datos.get("cpu"), 80), linea(datos.get("gpu"), 120),
             linea(datos.get("distro"), 40), linea(datos.get("arranque"), 20), resultado,
             json.dumps(fases, ensure_ascii=False), self.reloj()))
        return {"ok": True}

    def resumen(self) -> dict:
        """Equipos con MacDots: cada uno cuenta una vez por versión, así cada versión empieza de cero."""
        filas = self.db.execute("SELECT version, COUNT(*) n FROM compat GROUP BY version").fetchall()
        por_version = {f["version"]: f["n"] for f in filas}

        def clave(v: str) -> tuple:
            return tuple(int(x) for x in re.findall(r"\d+", v)) or (-1,)

        actual = max(por_version, key=clave) if por_version else ""
        uno = lambda sql, *a: self.db.execute(sql, a).fetchone()[0]  # noqa: E731
        return {
            "version_actual": actual,
            "equipos_version_actual": por_version.get(actual, 0),
            "equipos_total": uno("SELECT COUNT(DISTINCT equipo) FROM compat"),
            "por_version": dict(sorted(por_version.items(), key=lambda kv: clave(kv[0]), reverse=True)),
            "modelos": uno("SELECT COUNT(DISTINCT modelo) FROM compat"),
            "ultimas_24h": uno("SELECT COUNT(*) FROM compat WHERE t > ?", self.reloj() - 86400),
            "fallos": uno("SELECT COUNT(*) FROM fallos"),
            "fallos_con_incidencia": uno("SELECT COUNT(*) FROM fallos WHERE issue != ''"),
        }

    def lista_compat(self, modelo: str = "", n: int = 300) -> list[dict]:
        donde, args = ("WHERE modelo=?", (linea(modelo, 80),)) if modelo else ("", ())
        filas = self.db.execute(f"SELECT * FROM compat {donde} ORDER BY t DESC LIMIT 5000", args).fetchall()
        grupos: dict[str, dict] = {}
        for f in filas:
            g = grupos.setdefault(f["modelo"], {
                "modelo": f["modelo"], "instalaciones": 0, "sin_fallos": 0, "gpus": set(), "distros": set(),
                "fases": {}, "ultima_version": f["version"], "ultima": f["t"]})
            g["instalaciones"] += 1
            g["sin_fallos"] += f["resultado"] != "fallos"
            if f["gpu"]:
                g["gpus"].add(f["gpu"])
            if f["distro"]:
                g["distros"].add(f["distro"])
            for fase in json.loads(f["fases"] or "[]"):
                g["fases"][fase] = g["fases"].get(fase, 0) + 1
        salida = []
        for g in sorted(grupos.values(), key=lambda g: -g["instalaciones"])[:n]:
            comunes = sorted(g.pop("fases").items(), key=lambda kv: -kv[1])[:3]
            salida.append({**g, "gpus": sorted(g["gpus"])[:4], "distros": sorted(g["distros"])[:4],
                           "fases_con_fallos": [k for k, _ in comunes]})
        return salida
