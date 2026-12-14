#!/usr/bin/env python3
"""Servidor de la comunidad de MacDots: perfiles, conectados, chat, directos y archivos.

No registra direcciones ni peticiones. Variables:
  PUERTO (8787), DATOS (carpeta), ADMIN_TOKEN (vacío = sin moderación remota),
  TRAS_CLOUDFLARE=1 para tomar la dirección del cliente de CF-Connecting-IP.
"""

from __future__ import annotations

import asyncio
import base64
import contextlib
import hashlib
import hmac
import io
import json
import math
import os
import re
import secrets
import sqlite3
import time
import unicodedata
from dataclasses import dataclass
from pathlib import Path
from urllib.parse import quote

from aiohttp import web
from PIL import Image, ImageOps

MIB = 1024 * 1024


@dataclass
class Limites:
    archivo: int = 10 * MIB
    diario: int = 50 * MIB  # subido por persona en 24 h
    diario_direccion: int = 150 * MIB
    total: int = 10 * 1024 * MIB  # solo archivos: los mensajes no cuentan
    caducidad: int = 30 * 86400
    novato: int = 60  # una cuenta nueva no sube archivos ni escribe directos
    rafaga: int = 3  # mensajes seguidos…
    cada: float = 5.0  # …y después uno cada tantos segundos
    bits: int = 20  # dificultad de la prueba al registrarse
    registros_dia: int = 5
    texto: int = 500
    cifrado: int = 8000
    mensajes: int = 500_000
    denuncias: int = 3


HEX64 = re.compile(r"[0-9a-f]{64}")
AGE = re.compile(r"age1[0-9a-z]{58}")
CABECERA_AGE = "-----BEGIN AGE ENCRYPTED FILE-----"
EXTRA_CIFRADO = 64 * 1024
Image.MAX_IMAGE_PIXELS = 25_000_000

ESQUEMA = """
CREATE TABLE IF NOT EXISTS meta(k TEXT PRIMARY KEY, v TEXT);
CREATE TABLE IF NOT EXISTS usuarios(uid TEXT PRIMARY KEY, apodo TEXT, frase TEXT DEFAULT '',
  publica TEXT DEFAULT '', avatar INTEGER DEFAULT 0, creado REAL, visto REAL, origen TEXT);
CREATE TABLE IF NOT EXISTS mensajes(n INTEGER PRIMARY KEY AUTOINCREMENT, t REAL, de TEXT,
  para TEXT, texto TEXT DEFAULT '', cifrado TEXT DEFAULT '', archivo TEXT);
CREATE TABLE IF NOT EXISTS archivos(id TEXT PRIMARY KEY, de TEXT, para TEXT, nombre TEXT,
  bytes INTEGER, imagen INTEGER DEFAULT 0, t REAL);
CREATE TABLE IF NOT EXISTS subidas(uid TEXT, origen TEXT, bytes INTEGER, t REAL);
CREATE TABLE IF NOT EXISTS vetos(clave TEXT PRIMARY KEY);
CREATE TABLE IF NOT EXISTS bloqueos(uid TEXT, otro TEXT, PRIMARY KEY(uid, otro));
CREATE TABLE IF NOT EXISTS denuncias(n INTEGER, uid TEXT, PRIMARY KEY(n, uid));
"""


def limpiar(texto: object, maximo: int) -> str:
    """Una línea sin caracteres de control ni de cambio de dirección."""
    if not isinstance(texto, str):
        return ""
    texto = "".join(" " if c.isspace() else c for c in texto)
    texto = "".join(c for c in texto if unicodedata.category(c)[0] != "C")
    return " ".join(texto.split())[:maximo]


def nombre_de_archivo(nombre: object) -> str:
    limpio = limpiar(nombre, 200).replace("\\", "/").rsplit("/", 1)[-1].lstrip(". ")
    return limpio[-120:] or "archivo"


class Rechazo(Exception):
    def __init__(self, codigo: int, motivo: str, espera: int = 0):
        super().__init__(motivo)
        self.codigo, self.motivo, self.espera = codigo, motivo, espera


class Comunidad:
    def __init__(self, datos: Path, limites: Limites | None = None, reloj=time.time):
        self.lim = limites or Limites()
        self.reloj = reloj
        self.carpeta = Path(datos)
        (self.carpeta / "archivos").mkdir(parents=True, exist_ok=True)
        (self.carpeta / "avatares").mkdir(parents=True, exist_ok=True)
        self.db = sqlite3.connect(self.carpeta / "comunidad.db", isolation_level=None)
        self.db.row_factory = sqlite3.Row
        self.db.execute("PRAGMA journal_mode=WAL")
        self.db.executescript(ESQUEMA)
        sal = self.db.execute("SELECT v FROM meta WHERE k='sal'").fetchone()
        if not sal:
            self.db.execute("INSERT INTO meta VALUES('sal', ?)", (secrets.token_hex(32),))
            sal = self.db.execute("SELECT v FROM meta WHERE k='sal'").fetchone()
        self.sal = sal["v"].encode()
        self.cubos: dict[str, tuple[float, float]] = {}
        self.recientes: dict[str, tuple[str, float]] = {}
        self.retos_usados: dict[str, float] = {}
        self.registros: dict[str, list[float]] = {}
        # uid -> colas de sus conexiones abiertas
        self.flujos: dict[str, list[asyncio.Queue]] = {}
        self.origenes: dict[asyncio.Queue, str] = {}

    # ── identidad ──────────────────────────────────────────────────
    def huella(self, valor: str) -> str:
        return hmac.new(self.sal, valor.encode(), hashlib.sha256).hexdigest()

    def uid_de(self, clave: str) -> str:
        if not HEX64.fullmatch(clave):
            raise Rechazo(401, "clave no válida")
        return self.huella("u" + clave)[:16]

    def vetado(self, *claves: str) -> bool:
        marcas = ",".join("?" * len(claves))
        return bool(self.db.execute(f"SELECT 1 FROM vetos WHERE clave IN ({marcas})", claves).fetchone())

    def usuario(self, uid: str) -> sqlite3.Row | None:
        return self.db.execute("SELECT * FROM usuarios WHERE uid=?", (uid,)).fetchone()

    def exigir(self, clave: str, origen: str) -> sqlite3.Row:
        u = self.usuario(self.uid_de(clave))
        if not u:
            raise Rechazo(401, "sin registrar")
        if self.vetado(u["uid"], self.huella("ip" + origen)):
            raise Rechazo(403, "vetado")
        self.db.execute("UPDATE usuarios SET visto=? WHERE uid=?", (self.reloj(), u["uid"]))
        return u

    def reto(self) -> dict:
        base = f"{int(self.reloj()) + 300}.{secrets.token_hex(8)}"
        return {"reto": f"{base}.{self.huella('r' + base)[:32]}", "bits": self.lim.bits}

    def _comprobar_reto(self, reto: object, solucion: object) -> None:
        if not isinstance(reto, str) or not isinstance(solucion, str) or len(solucion) > 32:
            raise Rechazo(400, "falta la prueba")
        base, _, firma = reto.rpartition(".")
        if not hmac.compare_digest(firma.encode(), self.huella("r" + base)[:32].encode()):
            raise Rechazo(400, "prueba no válida")
        caduca = int(base.split(".")[0])
        ahora = self.reloj()
        self.retos_usados = {k: v for k, v in self.retos_usados.items() if v > ahora}
        if caduca < ahora or reto in self.retos_usados:
            raise Rechazo(400, "prueba caducada")
        resumen = int.from_bytes(hashlib.sha256(f"{reto}:{solucion}".encode()).digest(), "big")
        if resumen >> (256 - self.lim.bits):
            raise Rechazo(400, "prueba sin resolver")
        self.retos_usados[reto] = caduca

    def registrar(self, clave: str, datos: dict, origen: str) -> dict:
        uid, donde = self.uid_de(clave), self.huella("ip" + origen)
        if self.vetado(uid, donde):
            raise Rechazo(403, "vetado")
        self._cambios(datos)  # antes de crear nada: ni cuentas a medias
        if not self.usuario(uid):
            self._comprobar_reto(datos.get("reto"), datos.get("solucion"))
            hoy = [t for t in self.registros.get(donde, []) if t > self.reloj() - 86400]
            if len(hoy) >= self.lim.registros_dia:
                raise Rechazo(429, "demasiados registros", 3600)
            self.registros[donde] = [*hoy, self.reloj()]
            self.db.execute(
                "INSERT INTO usuarios(uid, apodo, creado, visto, origen) VALUES(?,?,?,?,?)",
                (uid, "anon", self.reloj(), self.reloj(), donde))
        self.editar(uid, datos)
        return self.perfil(uid)

    def editar(self, uid: str, datos: dict) -> None:
        cambios = self._cambios(datos)
        if cambios:
            columnas = ", ".join(f"{k}=?" for k in cambios)
            self.db.execute(f"UPDATE usuarios SET {columnas} WHERE uid=?", (*cambios.values(), uid))

    def _cambios(self, datos: dict) -> dict:
        cambios = {}
        if "apodo" in datos:
            cambios["apodo"] = limpiar(datos["apodo"], 16) or "anon"
        if "frase" in datos:
            cambios["frase"] = limpiar(datos["frase"], 80)
        if "publica" in datos:
            publica = datos["publica"]
            if publica != "" and not (isinstance(publica, str) and AGE.fullmatch(publica)):
                raise Rechazo(400, "clave pública no válida")
            cambios["publica"] = publica
        return cambios

    def perfil(self, uid: str) -> dict:
        u = self.usuario(uid)
        if not u:
            return {"uid": uid, "apodo": "anon", "marca": uid[:4], "frase": "", "publica": "", "avatar": 0}
        return {"uid": uid, "apodo": u["apodo"], "marca": uid[:4], "frase": u["frase"],
                "publica": u["publica"], "avatar": u["avatar"]}

    def es_novato(self, u: sqlite3.Row) -> bool:
        return self.reloj() - u["creado"] < self.lim.novato

    def le_falta(self, u: sqlite3.Row) -> int:
        """Segundos que le quedan a una cuenta nueva; 0 si ya puede todo."""
        return max(0, math.ceil(self.lim.novato - (self.reloj() - u["creado"])))

    # ── ritmo ──────────────────────────────────────────────────────
    def frenar(self, clave: str, rafaga: float, cada: float) -> None:
        """Cubo de fichas: `rafaga` seguidas y después una cada `cada` segundos."""
        ahora = self.reloj()
        fichas, antes = self.cubos.get(clave, (rafaga, ahora))
        fichas = min(rafaga, fichas + (ahora - antes) / cada)
        if fichas < 1:
            raise Rechazo(429, "espera un poco", max(1, round((1 - fichas) * cada + 0.49)))
        self.cubos[clave] = (fichas - 1, ahora)
        if len(self.cubos) > 20000:
            self.cubos = {k: v for k, v in self.cubos.items() if ahora - v[1] < 600}

    def _ritmo_mensaje(self, uid: str, origen: str) -> None:
        self.frenar("d" + self.huella("ip" + origen), 30, 1)
        self.frenar("m" + uid, self.lim.rafaga, self.lim.cada)

    # ── mensajes ───────────────────────────────────────────────────
    def _destino(self, u: sqlite3.Row, para: object) -> str | None:
        if para in (None, ""):
            return None
        if self.es_novato(u):
            raise Rechazo(403, "cuenta nueva: los directos se activan enseguida", self.le_falta(u))
        otro = self.usuario(para) if isinstance(para, str) else None
        if not otro or otro["uid"] == u["uid"]:
            raise Rechazo(404, "no existe esa persona")
        if self.db.execute("SELECT 1 FROM bloqueos WHERE uid=? AND otro=?", (otro["uid"], u["uid"])).fetchone():
            raise Rechazo(403, "no puedes escribir a esta persona")
        return otro["uid"]

    def mensaje(self, fila: sqlite3.Row) -> dict:
        archivo = None
        if fila["archivo"]:
            a = self.db.execute("SELECT * FROM archivos WHERE id=?", (fila["archivo"],)).fetchone()
            if a:
                archivo = {"id": a["id"], "nombre": a["nombre"], "bytes": a["bytes"], "imagen": bool(a["imagen"])}
        return {"n": fila["n"], "t": int(fila["t"]), "de": fila["de"], "para": fila["para"],
                "texto": fila["texto"], "cifrado": fila["cifrado"], "archivo": archivo}

    def _nuevo(self, uid: str, para: str | None, texto: str = "", cifrado: str = "",
               archivo: str | None = None) -> dict:
        n = self.db.execute(
            "INSERT INTO mensajes(t, de, para, texto, cifrado, archivo) VALUES(?,?,?,?,?,?)",
            (self.reloj(), uid, para, texto, cifrado, archivo)).lastrowid
        self.db.execute("DELETE FROM mensajes WHERE n <= ?", (n - self.lim.mensajes,))
        m = self.mensaje(self.db.execute("SELECT * FROM mensajes WHERE n=?", (n,)).fetchone())
        self.difundir("mensaje", {"mensaje": m, "autor": self.perfil(uid)}, m)
        return m

    def escribir(self, u: sqlite3.Row, datos: dict, origen: str) -> dict:
        para = self._destino(u, datos.get("para"))
        texto, cifrado = "", ""
        if para:
            # Los directos llegan cifrados: el servidor no puede leerlos.
            cifrado = datos.get("cifrado")
            if not (isinstance(cifrado, str) and cifrado.startswith(CABECERA_AGE)
                    and len(cifrado) <= self.lim.cifrado):
                raise Rechazo(400, "un directo debe ir cifrado")
        else:
            texto = limpiar(datos.get("texto"), self.lim.texto)
            if not texto:
                raise Rechazo(400, "mensaje vacío")
            previo = self.recientes.get(u["uid"])
            if previo and previo[0] == texto.casefold() and self.reloj() - previo[1] < 60:
                raise Rechazo(429, "ese mensaje ya lo has enviado", 30)
        self._ritmo_mensaje(u["uid"], origen)
        if texto:
            self.recientes[u["uid"]] = (texto.casefold(), self.reloj())
        return self._nuevo(u["uid"], para, texto, cifrado)

    # ── archivos ───────────────────────────────────────────────────
    def ocupado(self) -> int:
        return self.db.execute("SELECT COALESCE(SUM(bytes), 0) s FROM archivos").fetchone()["s"]

    def subido_hoy(self, columna: str, valor: str) -> int:
        return self.db.execute(
            f"SELECT COALESCE(SUM(bytes), 0) s FROM subidas WHERE {columna}=? AND t > ?",
            (valor, self.reloj() - 86400)).fetchone()["s"]

    def admitir(self, u: sqlite3.Row, para: object, largo: int, origen: str) -> str | None:
        """Comprobaciones antes de leer el archivo, para no recibirlo en balde."""
        if self.es_novato(u):
            raise Rechazo(403, "cuenta nueva: los archivos se activan enseguida", self.le_falta(u))
        destino = self._destino(u, para)
        maximo = self.lim.archivo + (EXTRA_CIFRADO if destino else 0)
        if largo > maximo:
            raise Rechazo(413, "el archivo supera los 10 MB")
        if self.subido_hoy("uid", u["uid"]) + largo > self.lim.diario:
            raise Rechazo(429, "has llegado a tu límite de hoy", 3600)
        if self.subido_hoy("origen", self.huella("ip" + origen)) + largo > self.lim.diario_direccion:
            raise Rechazo(429, "demasiadas subidas desde tu red", 3600)
        if self.ocupado() + largo > self.lim.total:
            raise Rechazo(507, "el espacio de archivos está lleno")
        return destino

    def guardar_archivo(self, u: sqlite3.Row, para: str | None, nombre: str, cuerpo: bytes,
                        imagen: bool, origen: str, cifrado: str = "") -> dict:
        # Se vuelve a mirar con el tamaño real: pudo haber otra subida en medio.
        self.admitir(u, para, len(cuerpo), origen)
        self._ritmo_mensaje(u["uid"], origen)
        ident = secrets.token_hex(16)
        (self.carpeta / "archivos" / ident).write_bytes(cuerpo)
        self.db.execute("INSERT INTO archivos VALUES(?,?,?,?,?,?,?)",
                        (ident, u["uid"], para, nombre_de_archivo(nombre), len(cuerpo),
                         int(imagen), self.reloj()))
        self.db.execute("INSERT INTO subidas VALUES(?,?,?,?)",
                        (u["uid"], self.huella("ip" + origen), len(cuerpo), self.reloj()))
        return self._nuevo(u["uid"], para, cifrado=cifrado, archivo=ident)

    def archivo_para(self, uid: str, ident: str) -> sqlite3.Row:
        a = self.db.execute("SELECT * FROM archivos WHERE id=?", (ident,)).fetchone()
        if not a or (a["para"] and uid not in (a["de"], a["para"])):
            raise Rechazo(404, "no existe")
        return a

    # ── borrar, bloquear, moderar ──────────────────────────────────
    def borrar_archivo(self, ident: str) -> None:
        self.db.execute("DELETE FROM archivos WHERE id=?", (ident,))
        for f in (self.carpeta / "archivos" / ident, self.carpeta / "archivos" / f"{ident}.mini"):
            f.unlink(missing_ok=True)

    def borrar_mensajes(self, filas: list[sqlite3.Row]) -> None:
        for f in filas:
            if f["archivo"]:
                self.borrar_archivo(f["archivo"])
            self.db.execute("DELETE FROM mensajes WHERE n=?", (f["n"],))
            self.db.execute("DELETE FROM denuncias WHERE n=?", (f["n"],))
        if filas:
            self.difundir("borrado", {"n": [f["n"] for f in filas]})

    def caducar(self) -> None:
        limite = self.reloj() - self.lim.caducidad
        self.borrar_mensajes(self.db.execute("SELECT * FROM mensajes WHERE t < ?", (limite,)).fetchall())
        for a in self.db.execute("SELECT id FROM archivos WHERE t < ?", (limite,)).fetchall():
            self.borrar_archivo(a["id"])
        self.db.execute("DELETE FROM subidas WHERE t < ?", (self.reloj() - 86400,))
        for u in self.db.execute("SELECT uid FROM usuarios WHERE visto < ?",
                                 (self.reloj() - 3 * self.lim.caducidad,)).fetchall():
            (self.carpeta / "avatares" / u["uid"]).unlink(missing_ok=True)
            self.db.execute("DELETE FROM usuarios WHERE uid=?", (u["uid"],))

    def bloquear(self, uid: str, otro: object, si: bool) -> None:
        if not isinstance(otro, str) or otro == uid or not self.usuario(otro):
            raise Rechazo(404, "no existe esa persona")
        if si:
            self.db.execute("INSERT OR IGNORE INTO bloqueos VALUES(?,?)", (uid, otro))
        else:
            self.db.execute("DELETE FROM bloqueos WHERE uid=? AND otro=?", (uid, otro))

    def bloqueados(self, uid: str) -> list[str]:
        return [f["otro"] for f in self.db.execute("SELECT otro FROM bloqueos WHERE uid=?", (uid,))]

    def denunciar(self, u: sqlite3.Row, n: object) -> None:
        fila = self.db.execute("SELECT * FROM mensajes WHERE n=?", (n,)).fetchone()
        if not fila or fila["para"] not in (None, u["uid"]) or fila["de"] == u["uid"]:
            raise Rechazo(404, "no existe ese mensaje")
        # Las cuentas nuevas no suman: si no, bastaría crear tres para censurar.
        if self.es_novato(u):
            raise Rechazo(403, "cuenta nueva")
        self.db.execute("INSERT OR IGNORE INTO denuncias VALUES(?,?)", (n, u["uid"]))
        total = self.db.execute("SELECT COUNT(*) c FROM denuncias WHERE n=?", (n,)).fetchone()["c"]
        if total >= self.lim.denuncias:
            self.borrar_mensajes([fila])

    def moderar(self, accion: str, n: object) -> dict:
        if accion == "estado":
            return {"archivos": self.ocupado(), "tope": self.lim.total,
                    "usuarios": self.db.execute("SELECT COUNT(*) c FROM usuarios").fetchone()["c"],
                    "conectados": len(self.flujos)}
        if accion == "listar":
            filas = self.db.execute("SELECT * FROM mensajes WHERE para IS NULL ORDER BY n DESC LIMIT 50").fetchall()
            return {"mensajes": [
                {**self.mensaje(f), "apodo": self.perfil(f["de"])["apodo"],
                 "denuncias": self.db.execute("SELECT COUNT(*) c FROM denuncias WHERE n=?", (f["n"],)).fetchone()["c"]}
                for f in reversed(filas)]}
        fila = self.db.execute("SELECT * FROM mensajes WHERE n=?", (n,)).fetchone()
        if not fila:
            raise Rechazo(404, "no existe ese mensaje")
        if accion == "borrar":
            self.borrar_mensajes([fila])
        elif accion == "vetar":
            uid = fila["de"]
            u = self.usuario(uid)
            for clave in (uid, u["origen"] if u else uid):
                self.db.execute("INSERT OR IGNORE INTO vetos VALUES(?)", (clave,))
            self.borrar_mensajes(self.db.execute("SELECT * FROM mensajes WHERE de=?", (uid,)).fetchall())
            for cola in self.flujos.get(uid, []):
                cola.put_nowait(None)
        else:
            raise Rechazo(400, "acción desconocida")
        return {"ok": True}

    # ── tiempo real ────────────────────────────────────────────────
    def difundir(self, evento: str, datos: dict, mensaje: dict | None = None) -> None:
        for uid, colas in list(self.flujos.items()):
            if mensaje:
                if mensaje["para"] and uid not in (mensaje["de"], mensaje["para"]):
                    continue
                if mensaje["de"] in self.bloqueados(uid):
                    continue
            for cola in colas:
                # Quien no lee se desconecta en vez de acumular memoria.
                if cola.qsize() >= 200:
                    cola.put_nowait(None)
                else:
                    cola.put_nowait((evento, datos))

    def presencia(self) -> None:
        self.difundir("conectados", {"usuarios": [self.perfil(u) for u in self.flujos]})

    def conectar(self, uid: str, origen: str) -> asyncio.Queue:
        donde = self.huella("ip" + origen)
        if (len(self.flujos.get(uid, [])) >= 3 or len(self.origenes) >= 1000
                or sum(1 for o in self.origenes.values() if o == donde) >= 20):
            raise Rechazo(429, "demasiadas conexiones", 30)
        cola: asyncio.Queue = asyncio.Queue()
        nuevo = uid not in self.flujos
        self.flujos.setdefault(uid, []).append(cola)
        self.origenes[cola] = donde
        if nuevo:
            self.presencia()
        return cola

    def desconectar(self, uid: str, cola: asyncio.Queue) -> None:
        self.origenes.pop(cola, None)
        colas = self.flujos.get(uid, [])
        if cola in colas:
            colas.remove(cola)
        if not colas and self.flujos.pop(uid, None) is not None:
            self.presencia()

    def saludo(self, uid: str) -> dict:
        ocultos = set(self.bloqueados(uid))
        filas = self.db.execute(
            "SELECT * FROM (SELECT * FROM mensajes WHERE para IS NULL ORDER BY n DESC LIMIT 100) "
            "UNION SELECT * FROM (SELECT * FROM mensajes WHERE para=? OR (de=? AND para IS NOT NULL) "
            "ORDER BY n DESC LIMIT 200) ORDER BY n", (uid, uid)).fetchall()
        mensajes = [self.mensaje(f) for f in filas if f["de"] not in ocultos]
        conocidos = {m["de"] for m in mensajes} | {m["para"] for m in mensajes if m["para"]}
        conocidos |= set(self.flujos) | ocultos
        return {"espera": self.le_falta(self.usuario(uid)), "yo": self.perfil(uid), "usuarios": [self.perfil(u) for u in conocidos],
                "conectados": list(self.flujos), "mensajes": mensajes, "bloqueados": sorted(ocultos)}


# ── imágenes ───────────────────────────────────────────────────────
def rehacer_imagen(cuerpo: bytes) -> tuple[bytes, bytes] | None:
    """Vuelve a escribir la imagen (sin metadatos como el GPS) y su miniatura."""
    try:
        with Image.open(io.BytesIO(cuerpo)) as img:
            formato = img.format
            if formato not in ("JPEG", "PNG", "WEBP", "GIF"):
                return None
            img.load()
            derecha = ImageOps.exif_transpose(img)
            limpio = cuerpo
            if formato != "GIF":
                salida = io.BytesIO()
                copia = derecha.convert("RGB") if formato == "JPEG" else derecha.copy()
                copia.info.clear()
                copia.save(salida, formato, quality=90)
                limpio = salida.getvalue()
            derecha.thumbnail((360, 360))
            mini = io.BytesIO()
            derecha.convert("RGBA").save(mini, "PNG")
            return limpio, mini.getvalue()
    except Exception:  # una imagen rota o enorme es un archivo cualquiera
        return None


def hacer_avatar(cuerpo: bytes) -> bytes:
    try:
        with Image.open(io.BytesIO(cuerpo)) as img:
            if img.format not in ("JPEG", "PNG", "WEBP", "GIF"):
                raise ValueError(img.format)
            cuadrada = ImageOps.fit(ImageOps.exif_transpose(img).convert("RGBA"), (128, 128))
            salida = io.BytesIO()
            cuadrada.save(salida, "PNG")
            return salida.getvalue()
    except Exception:
        raise Rechazo(400, "no es una imagen válida") from None


# ── web ────────────────────────────────────────────────────────────
CLAVE = web.AppKey("comunidad", Comunidad)


def crear_app(comunidad: Comunidad, admin: str = "", tras_cloudflare: bool = False,
              latido: float = 10.0) -> web.Application:
    lim = comunidad.lim
    subiendo = asyncio.Semaphore(4)

    def origen(r: web.Request) -> str:
        cf = r.headers.get("CF-Connecting-IP") if tras_cloudflare else None
        return cf or r.remote or "?"

    def clave(r: web.Request) -> str:
        return r.headers.get("Authorization", "").removeprefix("Bearer ")

    def quien(r: web.Request) -> sqlite3.Row:
        return comunidad.exigir(clave(r), origen(r))

    async def cuerpo_json(r: web.Request) -> dict:
        if r.content_type != "application/json" or (r.content_length or 0) > 16384:
            raise Rechazo(400, "petición no válida")
        try:
            datos = json.loads(await r.content.read(16385))
            assert isinstance(datos, dict)
        except (ValueError, AssertionError, RecursionError):
            raise Rechazo(400, "JSON no válido") from None
        return datos

    async def cuerpo_binario(r: web.Request, maximo: int) -> bytes:
        trozos, total = [], 0
        async for trozo in r.content.iter_chunked(65536):
            total += len(trozo)
            if total > maximo:
                raise Rechazo(413, "demasiado grande")
            trozos.append(trozo)
        return b"".join(trozos)

    @web.middleware
    async def errores(request: web.Request, handler):
        try:
            return await handler(request)
        except Rechazo as x:
            cabeceras = {"Retry-After": str(x.espera)} if x.espera else {}
            return web.json_response({"error": x.motivo, "espera": x.espera}, status=x.codigo, headers=cabeceras)

    async def salud(_r):
        return web.json_response({"ok": True})

    async def reto(r):
        comunidad.frenar("r" + comunidad.huella("ip" + origen(r)), 10, 6)
        return web.json_response(comunidad.reto())

    async def registro(r):
        datos = await cuerpo_json(r)
        return web.json_response({"yo": comunidad.registrar(clave(r), datos, origen(r))})

    async def perfil(r):
        u = quien(r)
        datos = await cuerpo_json(r)
        comunidad.frenar("p" + u["uid"], 5, 10)
        comunidad.editar(u["uid"], datos)
        nuevo = comunidad.perfil(u["uid"])
        comunidad.difundir("perfil", {"usuario": nuevo})
        return web.json_response({"yo": nuevo})

    async def subir_avatar(r):
        u = quien(r)
        comunidad.frenar("a" + u["uid"], 3, 60)
        png = await asyncio.to_thread(hacer_avatar, await cuerpo_binario(r, 2 * MIB))
        (comunidad.carpeta / "avatares" / u["uid"]).write_bytes(png)
        comunidad.db.execute("UPDATE usuarios SET avatar=avatar+1 WHERE uid=?", (u["uid"],))
        nuevo = comunidad.perfil(u["uid"])
        comunidad.difundir("perfil", {"usuario": nuevo})
        return web.json_response({"yo": nuevo})

    async def ver_avatar(r):
        quien(r)
        uid = r.match_info["uid"]
        fichero = comunidad.carpeta / "avatares" / uid
        if not re.fullmatch(r"[0-9a-f]{16}", uid) or not fichero.is_file():
            raise Rechazo(404, "no existe")
        return web.Response(body=fichero.read_bytes(), content_type="image/png")

    async def mensajes(r):
        u = quien(r)
        m = comunidad.escribir(u, await cuerpo_json(r), origen(r))
        return web.json_response({"mensaje": m})

    async def subir(r):
        u = quien(r)
        largo = r.content_length
        if not largo:
            raise Rechazo(411, "falta el tamaño")
        para = comunidad.admitir(u, r.query.get("para"), largo, origen(r))
        nombre, cifrado = r.query.get("nombre", ""), ""
        if para:
            # En un directo el nombre llega cifrado: aquí no se sabe qué es.
            try:
                cifrado = base64.b64decode(r.headers.get("X-Nombre-Cifrado", ""), validate=True).decode()
            except (ValueError, UnicodeDecodeError):
                cifrado = ""
            if not (cifrado.startswith(CABECERA_AGE) and len(cifrado) <= lim.cifrado):
                raise Rechazo(400, "el nombre debe ir cifrado")
            nombre = "cifrado"
        async with subiendo:
            cuerpo = await cuerpo_binario(r, lim.archivo + (EXTRA_CIFRADO if para else 0))
            imagen = None if para else await asyncio.to_thread(rehacer_imagen, cuerpo)
            if imagen:
                cuerpo = imagen[0]
            m = comunidad.guardar_archivo(u, para, nombre, cuerpo, imagen is not None,
                                          origen(r), cifrado)
        if imagen:
            (comunidad.carpeta / "archivos" / f"{m['archivo']['id']}.mini").write_bytes(imagen[1])
        return web.json_response({"mensaje": m})

    async def bajar(r):
        a = comunidad.archivo_para(quien(r)["uid"], r.match_info["id"])
        # Siempre como descarga y sin tipo adivinable: nada se abre ni se ejecuta solo.
        return web.FileResponse(comunidad.carpeta / "archivos" / a["id"], headers={
            "Content-Type": "application/octet-stream",
            "Content-Disposition": f"attachment; filename*=UTF-8''{quote(a['nombre'])}",
            "X-Content-Type-Options": "nosniff",
        })

    async def miniatura(r):
        a = comunidad.archivo_para(quien(r)["uid"], r.match_info["id"])
        fichero = comunidad.carpeta / "archivos" / f"{a['id']}.mini"
        if not a["imagen"] or not fichero.is_file():
            raise Rechazo(404, "sin miniatura")
        return web.Response(body=fichero.read_bytes(), content_type="image/png")

    async def denuncias(r):
        u = quien(r)
        datos = await cuerpo_json(r)
        comunidad.frenar("x" + u["uid"], 5, 60)
        comunidad.denunciar(u, datos.get("n"))
        return web.json_response({"ok": True})

    async def bloqueos(r):
        u = quien(r)
        datos = await cuerpo_json(r)
        comunidad.frenar("b" + u["uid"], 10, 6)
        comunidad.bloquear(u["uid"], datos.get("uid"), bool(datos.get("bloquear")))
        return web.json_response({"bloqueados": comunidad.bloqueados(u["uid"])})

    async def eventos(r):
        u = quien(r)
        comunidad.frenar("e" + u["uid"], 10, 6)
        cola = comunidad.conectar(u["uid"], origen(r))
        resp = web.StreamResponse(headers={
            "Content-Type": "text/event-stream", "Cache-Control": "no-store", "X-Accel-Buffering": "no"})
        try:
            await resp.prepare(r)

            async def enviar(evento, datos):
                await resp.write(f"event: {evento}\ndata: {json.dumps(datos, ensure_ascii=False)}\n\n".encode())

            await enviar("hola", comunidad.saludo(u["uid"]))
            while True:
                try:
                    algo = await asyncio.wait_for(cola.get(), latido)
                except TimeoutError:
                    await resp.write(b":\n\n")
                    continue
                if algo is None:
                    break
                await enviar(*algo)
        except (ConnectionError, RuntimeError):
            pass
        finally:
            comunidad.desconectar(u["uid"], cola)
        return resp

    async def moderacion(r):
        if not admin or not hmac.compare_digest(clave(r).encode(), admin.encode()):
            raise Rechazo(401, "sin permiso")
        datos = await cuerpo_json(r)
        return web.json_response(comunidad.moderar(str(datos.get("accion")), datos.get("n")))

    async def limpieza(app):
        async def bucle():
            while True:
                comunidad.caducar()
                await asyncio.sleep(3600)

        tarea = asyncio.create_task(bucle())
        yield
        tarea.cancel()
        with contextlib.suppress(asyncio.CancelledError):
            await tarea

    async def cerrar_flujos(_app):
        for colas in list(comunidad.flujos.values()):
            for cola in colas:
                cola.put_nowait(None)

    app = web.Application(middlewares=[errores], client_max_size=lim.archivo + EXTRA_CIFRADO + 1024)
    app[CLAVE] = comunidad
    app.cleanup_ctx.append(limpieza)
    app.on_shutdown.append(cerrar_flujos)
    app.add_routes([
        web.get("/salud", salud), web.get("/reto", reto), web.post("/registro", registro),
        web.put("/perfil", perfil), web.put("/avatar", subir_avatar), web.get("/avatar/{uid}", ver_avatar),
        web.get("/eventos", eventos), web.post("/mensajes", mensajes), web.post("/archivos", subir),
        web.get("/archivos/{id}", bajar), web.get("/miniaturas/{id}", miniatura),
        web.post("/denuncias", denuncias), web.post("/bloqueos", bloqueos), web.post("/admin", moderacion),
    ])
    return app


def main() -> None:
    comunidad = Comunidad(Path(os.environ.get("DATOS", "datos")))
    app = crear_app(comunidad, os.environ.get("ADMIN_TOKEN", ""),
                    os.environ.get("TRAS_CLOUDFLARE") == "1")
    web.run_app(app, port=int(os.environ.get("PUERTO", "8787")), access_log=None, print=None)


if __name__ == "__main__":
    main()
