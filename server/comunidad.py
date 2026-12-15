#!/usr/bin/env python3
"""Servidor de la comunidad de MacDots: perfiles, conectados, chat, directos y archivos.

Deja un registro en DATOS/comunidad.log (con rotación): peticiones, rechazos, registros,
mensajes, ediciones, archivos, borrados, denuncias, bloqueos, moderación, conexiones y
errores. Los directos van cifrados: solo se anotan sus metadatos, nunca su contenido.
Las direcciones se anotan con hash (8 caracteres), nunca en claro. Variables:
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
import logging
import logging.handlers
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

from informes import Informes

MIB = 1024 * 1024

log = logging.getLogger("comunidad")
log.addHandler(logging.NullHandler())  # sin configurar (pruebas), no escribe nada


def anotar(evento: str, nivel: int = logging.INFO, **campos: object) -> None:
    """Una línea por suceso: «evento clave=valor …». Los textos van entre comillas y en una sola línea."""
    if not log.isEnabledFor(nivel):
        return
    partes = " ".join(f"{k}={json.dumps(v, ensure_ascii=False)}" for k, v in campos.items() if v is not None)
    log.log(nivel, "%s %s", evento, partes)


def configurar_log(carpeta: Path) -> None:
    """comunidad.log (20 MB × 11 archivos) y la salida del contenedor, con hora UTC."""
    formato = logging.Formatter("%(asctime)s.%(msecs)03dZ %(levelname)-7s %(message)s", "%Y-%m-%dT%H:%M:%S")
    formato.converter = time.gmtime
    archivo = logging.handlers.RotatingFileHandler(
        carpeta / "comunidad.log", maxBytes=20 * MIB, backupCount=10, encoding="utf-8")
    for h in (archivo, logging.StreamHandler()):
        h.setFormatter(formato)
        log.addHandler(h)
    log.setLevel(logging.INFO)
    log.propagate = False


# Clientes más viejos ven «actualiza MacDots» (el chat sigue funcionando).
CLIENTE_MINIMO = os.environ.get("CLIENTE_MINIMO", "1.0")


@dataclass
class Limites:
    archivo: int = 90 * MIB  # Cloudflare corta las peticiones de más de 100 MB
    diario: int = 1024 * MIB  # subido por persona en 24 h
    diario_direccion: int = 3072 * MIB
    total: int = 10 * 1024 * MIB  # solo archivos: los mensajes no cuentan
    caducidad: int = 30 * 86400
    novato: int = 60  # una cuenta nueva no sube archivos ni escribe directos
    rafaga: int = 8  # mensajes seguidos…
    cada: float = 2.0  # …y después uno cada tantos segundos
    bits: int = 20  # dificultad de la prueba al registrarse
    registros_dia: int = 5
    texto: int = 2000
    cifrado: int = 8000
    mensajes: int = 500_000
    denuncias: int = 3
    edicion: int = 7200  # como en WhatsApp: se puede editar hasta dos horas después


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
        # Un corte de luz no debe dejar la base a medias.
        self.db.execute("PRAGMA synchronous=FULL")
        self.db.executescript(ESQUEMA)
        # Bases creadas antes de poder editar: se añade la columna una vez.
        if "editado" not in {c["name"] for c in self.db.execute("PRAGMA table_info(mensajes)")}:
            self.db.execute("ALTER TABLE mensajes ADD COLUMN editado REAL DEFAULT 0")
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
        self.informes = Informes(self.db, reloj)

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
            anotar("registro", uid=uid, origen=donde[:8])
        self.editar(uid, datos)
        return self.perfil(uid)

    def editar(self, uid: str, datos: dict) -> None:
        cambios = self._cambios(datos)
        if cambios:
            columnas = ", ".join(f"{k}=?" for k in cambios)
            self.db.execute(f"UPDATE usuarios SET {columnas} WHERE uid=?", (*cambios.values(), uid))
            anotar("perfil", uid=uid, apodo=cambios.get("apodo"), frase=cambios.get("frase"),
                   clave_age=True if "publica" in cambios else None)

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
                "texto": fila["texto"], "cifrado": fila["cifrado"], "archivo": archivo,
                "editado": int(fila["editado"] or 0)}

    def _nuevo(self, uid: str, para: str | None, texto: str = "", cifrado: str = "",
               archivo: str | None = None) -> dict:
        n = self.db.execute(
            "INSERT INTO mensajes(t, de, para, texto, cifrado, archivo) VALUES(?,?,?,?,?,?)",
            (self.reloj(), uid, para, texto, cifrado, archivo)).lastrowid
        self.db.execute("DELETE FROM mensajes WHERE n <= ?", (n - self.lim.mensajes,))
        m = self.mensaje(self.db.execute("SELECT * FROM mensajes WHERE n=?", (n,)).fetchone())
        self.difundir("mensaje", {"mensaje": m, "autor": self.perfil(uid)}, m)
        if not archivo:  # los archivos los anota guardar_archivo
            if para:
                anotar("directo", n=n, de=uid, para=para, bytes_cifrados=len(cifrado))
            else:
                anotar("mensaje", n=n, uid=uid, apodo=self._apodo(uid), texto=texto)
        return m

    def _apodo(self, uid: str) -> str | None:
        u = self.usuario(uid)
        return u["apodo"] if u else None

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

    def editar_mensaje(self, u: sqlite3.Row, n: object, datos: dict) -> dict:
        """Cambia el texto de un mensaje propio. Los archivos no se editan."""
        fila = self.db.execute("SELECT * FROM mensajes WHERE n=?", (n,)).fetchone() if isinstance(n, int) else None
        if not fila or fila["de"] != u["uid"]:
            raise Rechazo(404, "no existe ese mensaje")
        if fila["archivo"]:
            raise Rechazo(400, "los archivos no se pueden editar")
        if self.reloj() - fila["t"] > self.lim.edicion:
            raise Rechazo(403, "ya no se puede editar")
        self.frenar("ed" + u["uid"], 10, 3)
        texto, cifrado = "", ""
        if fila["para"]:
            cifrado = datos.get("cifrado")
            if not (isinstance(cifrado, str) and cifrado.startswith(CABECERA_AGE)
                    and len(cifrado) <= self.lim.cifrado):
                raise Rechazo(400, "un directo debe ir cifrado")
        else:
            texto = limpiar(datos.get("texto"), self.lim.texto)
            if not texto:
                raise Rechazo(400, "mensaje vacío")
            if texto == fila["texto"]:
                # Sin cambios no hay «editado»: se devuelve tal cual, sin avisar a nadie.
                anotar("edicion-sin-cambios", n=n, uid=u["uid"])
                return self.mensaje(fila)
        self.db.execute("UPDATE mensajes SET texto=?, cifrado=?, editado=? WHERE n=?",
                        (texto, cifrado, self.reloj(), n))
        m = self.mensaje(self.db.execute("SELECT * FROM mensajes WHERE n=?", (n,)).fetchone())
        self.difundir("editado", {"mensaje": m}, m)
        if fila["para"]:
            anotar("edicion", n=n, uid=u["uid"], directo=True, bytes_cifrados=len(cifrado))
        else:
            anotar("edicion", n=n, uid=u["uid"], antes=fila["texto"], despues=texto)
        return m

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
            raise Rechazo(413, f"el archivo supera los {self.lim.archivo // MIB} MB")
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
        m = self._nuevo(u["uid"], para, cifrado=cifrado, archivo=ident)
        anotar("archivo", n=m["n"], id=ident, uid=u["uid"], para=para, bytes=len(cuerpo), imagen=bool(imagen),
               nombre=None if para else nombre_de_archivo(nombre))
        return m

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

    def borrar_mensajes(self, filas: list[sqlite3.Row], motivo: str = "") -> None:
        for f in filas:
            anotar("borrado", n=f["n"], de=f["de"], motivo=motivo or None, archivo=f["archivo"],
                   texto=None if f["para"] else f["texto"])
            if f["archivo"]:
                self.borrar_archivo(f["archivo"])
            self.db.execute("DELETE FROM mensajes WHERE n=?", (f["n"],))
            self.db.execute("DELETE FROM denuncias WHERE n=?", (f["n"],))
        if filas:
            self.difundir("borrado", {"n": [f["n"] for f in filas]})

    def caducar(self) -> None:
        limite = self.reloj() - self.lim.caducidad
        self.borrar_mensajes(self.db.execute("SELECT * FROM mensajes WHERE t < ?", (limite,)).fetchall(), "caducidad")
        for a in self.db.execute("SELECT id FROM archivos WHERE t < ?", (limite,)).fetchall():
            self.borrar_archivo(a["id"])
        self.db.execute("DELETE FROM subidas WHERE t < ?", (self.reloj() - 86400,))
        for u in self.db.execute("SELECT uid FROM usuarios WHERE visto < ?",
                                 (self.reloj() - 3 * self.lim.caducidad,)).fetchall():
            (self.carpeta / "avatares" / u["uid"]).unlink(missing_ok=True)
            self.db.execute("DELETE FROM usuarios WHERE uid=?", (u["uid"],))
            anotar("usuario-caducado", uid=u["uid"])

    def bloquear(self, uid: str, otro: object, si: bool) -> None:
        if not isinstance(otro, str) or otro == uid or not self.usuario(otro):
            raise Rechazo(404, "no existe esa persona")
        if si:
            self.db.execute("INSERT OR IGNORE INTO bloqueos VALUES(?,?)", (uid, otro))
        else:
            self.db.execute("DELETE FROM bloqueos WHERE uid=? AND otro=?", (uid, otro))
        anotar("bloqueo" if si else "desbloqueo", uid=uid, otro=otro)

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
        anotar("denuncia", n=n, uid=u["uid"], autor=fila["de"], total=total)
        if total >= self.lim.denuncias:
            self.borrar_mensajes([fila], "denuncias")

    def escribiendo(self, u: sqlite3.Row, para: object) -> None:
        """«Está escribiendo…»: solo avisa a quien corresponde y no se guarda nada."""
        self.frenar("t" + u["uid"], 6, 1.5)
        destino = para if isinstance(para, str) and para else None
        if destino and not self.usuario(destino):
            raise Rechazo(404, "no existe esa persona")
        self.difundir("escribiendo", {"uid": u["uid"], "para": destino}, {"de": u["uid"], "para": destino})

    # ── avisos y copias ─────────────────────────────────────────────
    def aviso(self) -> str:
        """Aviso para todos (mantenimiento, cortes…), en /datos/aviso.txt."""
        try:
            return (self.carpeta / "aviso.txt").read_text(encoding="utf-8").strip()[:300]
        except OSError:
            return ""

    def poner_aviso(self, texto: object) -> str:
        texto = limpiar(texto, 300) if isinstance(texto, str) else ""
        ruta = self.carpeta / "aviso.txt"
        if texto:
            ruta.write_text(texto + "\n", encoding="utf-8")
        else:
            ruta.unlink(missing_ok=True)
        anotar("aviso", texto=texto)
        self.difundir("aviso", {"aviso": texto})
        return texto

    def estado_publico(self) -> dict:
        return {"ok": True, "aviso": self.aviso(), "cliente_minimo": CLIENTE_MINIMO}

    def copia_diaria(self, conservar: int = 7) -> Path | None:
        """Copia coherente de la base una vez al día; se guardan las últimas `conservar`."""
        carpeta = self.carpeta / "copias"
        carpeta.mkdir(exist_ok=True)
        hoy = time.strftime("%Y%m%d", time.gmtime(self.reloj()))
        destino = carpeta / f"comunidad-{hoy}.db"
        if destino.exists():
            return None
        parcial = destino.with_suffix(".parcial")
        copia = sqlite3.connect(parcial)
        try:
            self.db.backup(copia)
        finally:
            copia.close()
        parcial.replace(destino)
        for vieja in sorted(carpeta.glob("comunidad-*.db"))[:-conservar]:
            vieja.unlink(missing_ok=True)
        anotar("copia", archivo=destino.name, bytes=destino.stat().st_size)
        return destino

    def estadisticas(self) -> None:
        """Una línea con el estado general (cada hora y al arrancar)."""
        uno = lambda sql: self.db.execute(sql).fetchone()[0]  # noqa: E731
        db = self.carpeta / "comunidad.db"
        r = self.informes.resumen()
        anotar("estado", usuarios=uno("SELECT COUNT(*) FROM usuarios"), conectados=len(self.flujos),
               pico=self.pico(), equipos=r["equipos_version_actual"], version=r["version_actual"],
               mensajes=uno("SELECT COUNT(*) FROM mensajes"), archivos=uno("SELECT COUNT(*) FROM archivos"),
               bytes_archivos=self.ocupado(), bytes_db=db.stat().st_size if db.exists() else 0,
               vetos=uno("SELECT COUNT(*) FROM vetos"))

    def pico(self) -> int:
        fila = self.db.execute("SELECT v FROM meta WHERE k='pico'").fetchone()
        return int(fila["v"]) if fila else 0

    def apuntar_pico(self) -> None:
        """Máximo de personas conectadas a la vez (se pone a cero con `moderar.py resumen reiniciar`)."""
        if len(self.flujos) > self.pico():
            self.db.execute("INSERT OR REPLACE INTO meta VALUES('pico', ?)", (str(len(self.flujos)),))
            self.db.execute("INSERT OR REPLACE INTO meta VALUES('pico_t', ?)", (str(self.reloj()),))

    def moderar(self, accion: str, n: object, texto: object = None) -> dict:
        inf = self.informes
        if accion == "resumen":
            if texto == "reiniciar":
                self.db.execute("DELETE FROM meta WHERE k IN ('pico', 'pico_t')")
                anotar("pico reiniciado")
            fila = self.db.execute("SELECT v FROM meta WHERE k='pico_t'").fetchone()
            return {**inf.resumen(), "conectados": len(self.flujos), "pico": self.pico(),
                    "pico_cuando": time.strftime("%Y-%m-%d %H:%M", time.localtime(float(fila["v"]))) if fila else "",
                    "usuarios": self.db.execute("SELECT COUNT(*) c FROM usuarios").fetchone()["c"]}
        if accion == "fallos":
            return {"fallos": inf.lista_fallos()}
        if accion == "pendientes":
            # Lo pide el avisador (el único con salida a internet y token de GitHub).
            nuevos = []
            for f in inf.para_github():
                if not inf.cupo_de_hoy() or len(nuevos) >= 5:
                    break
                titulo, cuerpo = inf.texto_issue(f)
                nuevos.append({"firma": f["firma"], "titulo": titulo, "cuerpo": cuerpo})
            comentar = [{"firma": f["firma"], "issue": f["issue"], "veces": u, "equipos": inf.equipos(f["firma"]),
                         "version": f["version"]} for f, u in inf.para_comentar()]
            return {"nuevos": nuevos, "comentar": comentar}
        if accion == "issue" and isinstance(n, str) and isinstance(texto, str) \
                and texto.startswith("https://github.com/"):
            inf.anotar_issue(n, texto)
            anotar("incidencia", firma=n, url=texto)
            return {"ok": True}
        if accion == "comentado" and isinstance(n, str) and isinstance(texto, int):
            inf.anotar_aviso(n, texto)
            return {"ok": True}
        if accion == "aviso":
            return {"aviso": self.poner_aviso(texto)}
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
        anotar("moderacion", accion=accion, n=n)
        if accion == "borrar":
            self.borrar_mensajes([fila], "moderación")
        elif accion == "vetar":
            uid = fila["de"]
            u = self.usuario(uid)
            for clave in (uid, u["origen"] if u else uid):
                self.db.execute("INSERT OR IGNORE INTO vetos VALUES(?)", (clave,))
            anotar("veto", uid=uid, origen=u["origen"] if u else None, apodo=u["apodo"] if u else None)
            self.borrar_mensajes(self.db.execute("SELECT * FROM mensajes WHERE de=?", (uid,)).fetchall(), "veto")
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
        anotar("conexion", uid=uid, apodo=self._apodo(uid), origen=donde[:8],
               abiertas=len(self.flujos[uid]), conectados=len(self.flujos))
        if nuevo:
            self.presencia()
            self.apuntar_pico()
        return cola

    def desconectar(self, uid: str, cola: asyncio.Queue) -> None:
        self.origenes.pop(cola, None)
        colas = self.flujos.get(uid, [])
        if cola in colas:
            colas.remove(cola)
        anotar("desconexion", uid=uid, abiertas=len(colas), conectados=len(self.flujos) - (0 if colas else 1))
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
                "conectados": list(self.flujos), "mensajes": mensajes, "bloqueados": sorted(ocultos),
                "aviso": self.aviso(), "cliente_minimo": CLIENTE_MINIMO}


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
            cuadrada = ImageOps.fit(ImageOps.exif_transpose(img).convert("RGBA"), (256, 256), Image.Resampling.LANCZOS)
            salida = io.BytesIO()
            cuadrada.save(salida, "PNG")
            return salida.getvalue()
    except Exception:
        raise Rechazo(400, "no es una imagen válida") from None


# ── web ────────────────────────────────────────────────────────────
CLAVE = web.AppKey("comunidad", Comunidad)
RECHAZO = web.RequestKey("rechazo", tuple)


def crear_app(comunidad: Comunidad, admin: str = "", tras_cloudflare: bool = False,
              latido: float = 10.0) -> web.Application:
    lim = comunidad.lim
    subiendo = asyncio.Semaphore(2)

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
        # Un solo búfer: con trozos sueltos y un b"".join() el pico sería el doble.
        cuerpo = bytearray()
        async for trozo in r.content.iter_chunked(262144):
            if len(cuerpo) + len(trozo) > maximo:
                raise Rechazo(413, "demasiado grande")
            cuerpo += trozo
        return cuerpo

    @web.middleware
    async def registro_http(request: web.Request, handler):
        """Una línea por petición (menos /salud, que el contenedor consulta cada minuto, y /escribiendo, que se repite al teclear)."""
        inicio = time.monotonic()
        estado, fallo = 500, None
        try:
            respuesta = await handler(request)
            estado = respuesta.status
            return respuesta
        except web.HTTPException as e:
            estado = e.status
            raise
        except Exception as e:
            fallo = e
            raise
        finally:
            if request.path not in ("/salud", "/escribiendo"):
                try:
                    uid = comunidad.uid_de(clave(request))
                except Rechazo:
                    uid = None
                campos = dict(metodo=request.method, ruta=request.path, estado=estado, ms=round((time.monotonic() - inicio) * 1000),
                              uid=uid, origen=comunidad.huella("ip" + origen(request))[:8], bytes=request.content_length)
                if RECHAZO in request:
                    campos["motivo"], campos["espera"] = request[RECHAZO]
                if fallo is not None:
                    log.error("http %s", json.dumps(campos, ensure_ascii=False), exc_info=fallo)
                else:
                    anotar("http", logging.WARNING if estado >= 400 else logging.INFO, **campos)

    @web.middleware
    async def errores(request: web.Request, handler):
        try:
            return await handler(request)
        except Rechazo as x:
            request[RECHAZO] = (x.motivo, x.espera or None)
            cabeceras = {"Retry-After": str(x.espera)} if x.espera else {}
            return web.json_response({"error": x.motivo, "espera": x.espera}, status=x.codigo, headers=cabeceras)

    async def salud(_r):
        return web.json_response({"ok": True})

    async def estado(_r):
        return web.json_response(comunidad.estado_publico())

    def equipo(r: web.Request, datos: dict) -> str:
        # Identificador anónimo del equipo (ya resumido en el cliente); si falta, la dirección.
        propio = datos.get("equipo")
        base = propio if isinstance(propio, str) and HEX64.fullmatch(propio) else "ip" + origen(r)
        return comunidad.huella("eq" + base)[:32]

    async def fallos(r):
        comunidad.frenar("f" + comunidad.huella("ip" + origen(r)), 10, 360)
        datos = await cuerpo_json(r)
        try:
            return web.json_response(comunidad.informes.fallo(equipo(r, datos), datos))
        except ValueError as e:
            raise Rechazo(400, str(e)) from None

    async def compat_enviar(r):
        comunidad.frenar("c" + comunidad.huella("ip" + origen(r)), 3, 600)
        datos = await cuerpo_json(r)
        try:
            return web.json_response(comunidad.informes.compat(equipo(r, datos), datos))
        except ValueError as e:
            raise Rechazo(400, str(e)) from None

    async def compat_ver(r):
        comunidad.frenar("v" + comunidad.huella("ip" + origen(r)), 20, 3)
        return web.json_response({"equipos": comunidad.informes.lista_compat(r.query.get("modelo", ""))})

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
        anotar("avatar", uid=u["uid"], bytes=len(png))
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

    async def escribiendo(r):
        u = quien(r)
        comunidad.escribiendo(u, (await cuerpo_json(r)).get("para"))
        return web.json_response({"ok": True})

    async def editar_mensaje(r):
        u = quien(r)
        try:
            n = int(r.match_info["n"])
        except ValueError:
            raise Rechazo(404, "no existe ese mensaje") from None
        return web.json_response({"mensaje": comunidad.editar_mensaje(u, n, await cuerpo_json(r))})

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
        return web.json_response(comunidad.moderar(str(datos.get("accion")), datos.get("n"), datos.get("texto")))

    async def limpieza(app):
        async def bucle():
            while True:
                comunidad.caducar()
                comunidad.estadisticas()
                try:
                    comunidad.copia_diaria()
                except (OSError, sqlite3.Error) as e:
                    anotar("copia", nivel=logging.ERROR, error=str(e))
                await asyncio.sleep(3600)

        tarea = asyncio.create_task(bucle())
        yield
        tarea.cancel()
        with contextlib.suppress(asyncio.CancelledError):
            await tarea

    async def cerrar_flujos(_app):
        anotar("parada", conectados=len(comunidad.flujos))
        for colas in list(comunidad.flujos.values()):
            for cola in colas:
                cola.put_nowait(None)

    app = web.Application(middlewares=[registro_http, errores], client_max_size=lim.archivo + EXTRA_CIFRADO + 1024)
    app[CLAVE] = comunidad
    app.cleanup_ctx.append(limpieza)
    app.on_shutdown.append(cerrar_flujos)
    app.add_routes([
        web.get("/salud", salud), web.get("/estado", estado), web.get("/reto", reto), web.post("/registro", registro),
        web.put("/perfil", perfil), web.put("/avatar", subir_avatar), web.get("/avatar/{uid}", ver_avatar),
        web.get("/eventos", eventos), web.post("/mensajes", mensajes),
        web.put("/mensajes/{n}", editar_mensaje), web.post("/escribiendo", escribiendo), web.post("/archivos", subir),
        web.get("/archivos/{id}", bajar), web.get("/miniaturas/{id}", miniatura),
        web.post("/denuncias", denuncias), web.post("/bloqueos", bloqueos), web.post("/admin", moderacion),
        web.post("/fallos", fallos), web.post("/compat", compat_enviar), web.get("/compat", compat_ver),
    ])
    return app


def main() -> None:
    carpeta = Path(os.environ.get("DATOS", "datos"))
    carpeta.mkdir(parents=True, exist_ok=True)
    configurar_log(carpeta)
    comunidad = Comunidad(carpeta)
    anotar("arranque", puerto=os.environ.get("PUERTO", "8787"), cloudflare=os.environ.get("TRAS_CLOUDFLARE") == "1",
           moderacion=bool(os.environ.get("ADMIN_TOKEN")), archivo_mb=comunidad.lim.archivo // MIB,
           diario_mb=comunidad.lim.diario // MIB, texto=comunidad.lim.texto, edicion_s=comunidad.lim.edicion)
    app = crear_app(comunidad, os.environ.get("ADMIN_TOKEN", ""),
                    os.environ.get("TRAS_CLOUDFLARE") == "1")
    web.run_app(app, port=int(os.environ.get("PUERTO", "8787")), access_log=None, print=None)


if __name__ == "__main__":
    main()
