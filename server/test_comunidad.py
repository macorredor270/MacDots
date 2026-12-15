import asyncio
import base64
import hashlib
import io
import json
import tempfile
import unittest
from pathlib import Path

from aiohttp.test_utils import TestClient, TestServer
from PIL import Image

from comunidad import CABECERA_AGE, Comunidad, Limites, crear_app, nombre_de_archivo

K = {n: hashlib.sha256(n.encode()).hexdigest() for n in ("ana", "beto", "carla", "dani")}


class Reloj:
    def __init__(self):
        self.t = 1_000_000.0

    def __call__(self):
        return self.t


def resolver(reto, bits):
    n = 0
    while int.from_bytes(hashlib.sha256(f"{reto}:{n}".encode()).digest(), "big") >> (256 - bits):
        n += 1
    return str(n)


class Base(unittest.IsolatedAsyncioTestCase):
    limites = dict(bits=8, registros_dia=10)

    async def asyncSetUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.reloj = Reloj()
        self.c = Comunidad(Path(self.dir.name), Limites(**self.limites), self.reloj)
        self.web = TestClient(TestServer(crear_app(self.c, admin="secreto", latido=0.05)))
        await self.web.start_server()

    async def asyncTearDown(self):
        await self.web.close()
        self.c.db.close()
        self.dir.cleanup()

    async def pedir(self, metodo, ruta, quien=None, **kw):
        if quien:
            kw.setdefault("headers", {})["Authorization"] = f"Bearer {K.get(quien, quien)}"
        async with self.web.request(metodo, ruta, **kw) as r:
            tipo = r.content_type
            return r.status, (await r.json() if tipo == "application/json" else await r.read()), r.headers

    async def alta(self, nombre, veterano=True):
        _, reto, _ = await self.pedir("GET", "/reto")
        codigo, datos, _ = await self.pedir("POST", "/registro", nombre, json={
            "apodo": nombre, "reto": reto["reto"], "solucion": resolver(reto["reto"], reto["bits"])})
        self.assertEqual(codigo, 200, datos)
        if veterano:
            self.c.db.execute("UPDATE usuarios SET creado=creado-9999 WHERE uid=?", (datos["yo"]["uid"],))
        return datos["yo"]["uid"]

    async def decir(self, quien, texto, **extra):
        return await self.pedir("POST", "/mensajes", quien, json={"texto": texto, **extra})

    async def subir(self, quien, cuerpo, nombre="a.bin", para="", cifrado=None):
        cabeceras = {}
        if cifrado:
            cabeceras["X-Nombre-Cifrado"] = base64.b64encode(cifrado.encode()).decode()
        return await self.pedir("POST", f"/archivos?nombre={nombre}&para={para}", quien,
                                data=cuerpo, headers=cabeceras)

    def avanzar(self, segundos=10):
        self.reloj.t += segundos


class Cuentas(Base):
    async def test_registro_pide_la_prueba_y_no_se_reutiliza(self):
        codigo, _, _ = await self.pedir("POST", "/registro", "ana", json={"apodo": "ana"})
        self.assertEqual(codigo, 400)
        _, reto, _ = await self.pedir("GET", "/reto")
        cuerpo = {"apodo": "a", "reto": reto["reto"], "solucion": resolver(reto["reto"], 8)}
        self.assertEqual((await self.pedir("POST", "/registro", "ana", json=cuerpo))[0], 200)
        self.assertEqual((await self.pedir("POST", "/registro", "beto", json=cuerpo))[0], 400)

    async def test_el_registro_guarda_el_perfil_o_no_crea_nada(self):
        _, reto, _ = await self.pedir("GET", "/reto")
        cuerpo = {"apodo": "trinity", "frase": "hola", "publica": "age1" + "q" * 58,
                  "reto": reto["reto"], "solucion": resolver(reto["reto"], 8)}
        codigo, datos, _ = await self.pedir("POST", "/registro", "ana", json={**cuerpo, "publica": "mala"})
        self.assertEqual(codigo, 400)
        self.assertEqual(self.c.db.execute("SELECT COUNT(*) FROM usuarios").fetchone()[0], 0)
        codigo, datos, _ = await self.pedir("POST", "/registro", "ana", json=cuerpo)
        self.assertEqual((codigo, datos["yo"]["apodo"], datos["yo"]["frase"], datos["yo"]["publica"][:4]),
                         (200, "trinity", "hola", "age1"))

    async def test_sin_registrar_no_se_entra(self):
        self.assertEqual((await self.decir("ana", "hola"))[0], 401)

    async def test_perfil_saneado_y_marca_unica(self):
        uid = await self.alta("ana")
        _, datos, _ = await self.pedir("PUT", "/perfil", "ana", json={"apodo": "mi‮ke\n", "frase": "x" * 200})
        self.assertEqual((datos["yo"]["apodo"], datos["yo"]["marca"], len(datos["yo"]["frase"])), ("mike", uid[:4], 80))
        codigo, _, _ = await self.pedir("PUT", "/perfil", "ana", json={"publica": "no-es-una-clave"})
        self.assertEqual(codigo, 400)


class Ritmo(Base):
    async def test_ocho_seguidos_y_luego_uno_cada_dos_segundos(self):
        await self.alta("ana")
        for i in range(8):
            self.assertEqual((await self.decir("ana", f"m{i}"))[0], 200)
        codigo, datos, cabeceras = await self.decir("ana", "m8")
        self.assertEqual((codigo, datos["espera"], cabeceras["Retry-After"]), (429, 2, "2"))
        self.avanzar(2)
        self.assertEqual((await self.decir("ana", "m8"))[0], 200)
        self.assertEqual((await self.decir("ana", "m9"))[0], 429)

    async def test_no_repite_el_mismo_texto(self):
        await self.alta("ana")
        self.assertEqual((await self.decir("ana", "Compra ya"))[0], 200)
        self.avanzar(20)
        self.assertEqual((await self.decir("ana", "compra   YA"))[0], 429)
        self.avanzar(61)
        self.assertEqual((await self.decir("ana", "compra ya"))[0], 200)


class CuentaNueva(Base):
    limites = dict(bits=8)

    async def test_un_minuto_y_dice_cuanto_falta(self):
        await self.alta("ana", veterano=False)
        codigo, datos, _ = await self.subir("ana", b"x")
        self.assertEqual((codigo, datos["espera"]), (403, 60))
        self.avanzar(45)
        codigo, datos, _ = await self.subir("ana", b"x")
        self.assertEqual((codigo, datos["espera"]), (403, 15))
        self.assertEqual(self.c.saludo(self.c.uid_de(K["ana"]))["espera"], 15)
        # El canal general no espera.
        self.assertEqual((await self.decir("ana", "hola"))[0], 200)
        self.avanzar(15)
        self.assertEqual((await self.subir("ana", b"x"))[0], 200)
        self.assertEqual(self.c.saludo(self.c.uid_de(K["ana"]))["espera"], 0)


class Edicion(Base):
    async def test_editar_un_mensaje_propio_lo_cambia_y_avisa(self):
        await self.alta("ana")
        await self.alta("beto")
        _, datos, _ = await self.decir("ana", "hola mundo")
        n = datos["mensaje"]["n"]
        cola = self.c.conectar(self.c.uid_de(K["beto"]), "1.2.3.4")
        while not cola.empty():
            cola.get_nowait()
        codigo, datos, _ = await self.pedir("PUT", f"/mensajes/{n}", "ana", json={"texto": "hola   a todos"})
        self.assertEqual(codigo, 200)
        self.assertEqual((datos["mensaje"]["texto"], bool(datos["mensaje"]["editado"])), ("hola a todos", True))
        evento, cuerpo = cola.get_nowait()
        self.assertEqual((evento, cuerpo["mensaje"]["texto"]), ("editado", "hola a todos"))
        saludo = self.c.saludo(self.c.uid_de(K["beto"]))
        self.assertEqual([m["texto"] for m in saludo["mensajes"] if m["n"] == n], ["hola a todos"])

    async def test_no_se_edita_lo_ajeno_ni_vacio_ni_con_el_plazo_vencido(self):
        await self.alta("ana")
        await self.alta("beto")
        n = (await self.decir("ana", "uno"))[1]["mensaje"]["n"]
        self.assertEqual((await self.pedir("PUT", f"/mensajes/{n}", "beto", json={"texto": "x"}))[0], 404)
        self.assertEqual((await self.pedir("PUT", f"/mensajes/{n}", "ana", json={"texto": "   "}))[0], 400)
        self.assertEqual((await self.pedir("PUT", "/mensajes/abc", "ana", json={"texto": "x"}))[0], 404)
        self.avanzar(7200 - 20)  # aún dentro de las dos horas
        self.assertEqual((await self.pedir("PUT", f"/mensajes/{n}", "ana", json={"texto": "a tiempo"}))[0], 200)
        self.avanzar(30)
        self.assertEqual((await self.pedir("PUT", f"/mensajes/{n}", "ana", json={"texto": "tarde"}))[0], 403)

    async def test_si_el_texto_no_cambia_no_sale_editado(self):
        await self.alta("ana")
        n = (await self.decir("ana", "igual"))[1]["mensaje"]["n"]
        _, datos, _ = await self.pedir("PUT", f"/mensajes/{n}", "ana", json={"texto": "  igual "})
        self.assertEqual(datos["mensaje"]["editado"], 0)
        _, datos, _ = await self.pedir("PUT", f"/mensajes/{n}", "ana", json={"texto": "distinto"})
        self.assertTrue(datos["mensaje"]["editado"])

    async def test_un_archivo_no_se_edita(self):
        await self.alta("ana")
        _, datos, _ = await self.subir("ana", b"x")
        n = datos["mensaje"]["n"]
        self.avanzar()
        self.assertEqual((await self.pedir("PUT", f"/mensajes/{n}", "ana", json={"texto": "x"}))[0], 400)


class Escribiendo(Base):
    def _colas(self, *quienes):
        colas = [self.c.conectar(self.c.uid_de(K[q]), "9.9.9.9") for q in quienes]
        for cola in colas:  # fuera los avisos de «conectados»: solo importa lo de escribir
            while not cola.empty():
                cola.get_nowait()
        return colas

    async def test_en_el_general_lo_ven_todos_y_en_un_directo_solo_el_otro(self):
        ana = await self.alta("ana")
        beto = await self.alta("beto")
        await self.alta("carla")
        b, c = self._colas("beto", "carla")
        self.assertEqual((await self.pedir("POST", "/escribiendo", "ana", json={}))[0], 200)
        self.assertEqual(b.get_nowait(), ("escribiendo", {"uid": ana, "para": None}))
        self.assertEqual(c.get_nowait()[0], "escribiendo")
        self.assertEqual((await self.pedir("POST", "/escribiendo", "ana", json={"para": beto}))[0], 200)
        self.assertEqual(b.get_nowait()[1]["para"], beto)
        self.assertTrue(c.empty())

    async def test_un_bloqueado_no_se_entera_y_el_ritmo_tiene_tope(self):
        ana = await self.alta("ana")
        beto = await self.alta("beto")
        await self.pedir("POST", "/bloqueos", "beto", json={"uid": ana, "bloquear": True})
        (b,) = self._colas("beto")
        await self.pedir("POST", "/escribiendo", "ana", json={})
        self.assertTrue(b.empty())
        codigos = [(await self.pedir("POST", "/escribiendo", "ana", json={}))[0] for _ in range(10)]
        self.assertIn(429, codigos)
        self.assertEqual((await self.pedir("POST", "/escribiendo", "beto", json={"para": "0" * 16}))[0], 404)


class Registro(Base):
    """El .log: qué se anota y, sobre todo, qué no."""

    async def test_anota_mensajes_ediciones_rechazos_y_peticiones(self):
        with self.assertLogs("comunidad", "INFO") as capturado:
            await self.alta("ana")
            n = (await self.decir("ana", "texto publico 123"))[1]["mensaje"]["n"]
            await self.pedir("PUT", f"/mensajes/{n}", "ana", json={"texto": "texto corregido"})
            await self.pedir("PUT", "/mensajes/999", "ana", json={"texto": "x"})
            await self.pedir("GET", "/salud")
        todo = "\n".join(capturado.output)
        self.assertIn('registro uid=', todo)
        self.assertIn(f'mensaje n={n} ', todo)
        self.assertIn('texto="texto publico 123"', todo)
        self.assertIn('edicion n=%d' % n, todo)
        self.assertIn('antes="texto publico 123" despues="texto corregido"', todo)
        self.assertIn('estado=404', todo)
        self.assertIn('motivo="no existe ese mensaje"', todo)
        self.assertNotIn("ruta=\"/salud\"", todo)  # el latido del contenedor no hace ruido

    async def test_un_directo_no_deja_su_contenido_ni_la_direccion_en_claro(self):
        ana = await self.alta("ana")
        beto = await self.alta("beto")
        secreto = CABECERA_AGE + "\nSECRETO-NO-DEBE-SALIR\n-----END AGE ENCRYPTED FILE-----"
        with self.assertLogs("comunidad", "INFO") as capturado:
            codigo, _, _ = await self.decir("ana", "", para=beto, cifrado=secreto)
            self.assertEqual(codigo, 200)
        todo = "\n".join(capturado.output)
        self.assertIn("directo n=", todo)
        self.assertNotIn("SECRETO-NO-DEBE-SALIR", todo)
        self.assertNotIn("127.0.0.1", todo)
        self.assertIn(ana, todo)


class ArchivosGrandes(Base):
    """Con los límites de verdad (no los diminutos de arriba): entran 80 MB, 91 MB no."""
    limites = dict(bits=8)

    async def test_ochenta_megas_entran_y_noventa_y_uno_no(self):
        await self.alta("ana")
        codigo, datos, _ = await self.subir("ana", b"x" * (91 * 1024 * 1024))
        self.assertEqual(codigo, 413)
        self.assertIn("90 MB", datos["error"])
        self.avanzar()
        self.assertEqual((await self.subir("ana", b"x" * (80 * 1024 * 1024)))[0], 200)

    async def test_mensaje_largo_de_2000_caracteres(self):
        await self.alta("ana")
        codigo, datos, _ = await self.decir("ana", "a" * 2500)
        self.assertEqual(codigo, 200)
        self.assertEqual(len(datos["mensaje"]["texto"]), 2000)


class Archivos(Base):
    limites = dict(bits=8, archivo=1000, diario=2500, total=3000, novato=600)

    async def test_tamano_cuota_y_disco_lleno_sin_callar_el_chat(self):
        await self.alta("ana")
        await self.alta("beto")
        self.assertEqual((await self.subir("ana", b"x" * 1001))[0], 413)
        for _ in range(2):
            self.avanzar()
            self.assertEqual((await self.subir("ana", b"x" * 1000))[0], 200)
        self.avanzar()
        self.assertEqual((await self.subir("ana", b"x" * 600))[0], 429)  # cuota diaria
        self.assertEqual((await self.subir("beto", b"x" * 1000))[0], 200)
        self.avanzar()
        self.assertEqual((await self.subir("beto", b"x" * 100))[0], 507)  # lleno
        self.assertEqual((await self.decir("beto", "sigo hablando"))[0], 200)

    async def test_los_mensajes_no_ocupan_sitio(self):
        await self.alta("ana")
        await self.decir("ana", "a" * 500)
        self.assertEqual(self.c.ocupado(), 0)

    async def test_cuenta_nueva_no_sube(self):
        await self.alta("ana", veterano=False)
        self.assertEqual((await self.subir("ana", b"x"))[0], 403)

    async def test_se_entrega_como_descarga_y_el_nombre_no_escapa(self):
        await self.alta("ana")
        codigo, datos, _ = await self.subir("ana", b"#!/bin/sh\n", nombre="..%2F..%2Fetc%2Fpasswd")
        self.assertEqual((codigo, datos["mensaje"]["archivo"]["nombre"]), (200, "passwd"))
        codigo, cuerpo, cab = await self.pedir("GET", f"/archivos/{datos['mensaje']['archivo']['id']}", "ana")
        self.assertEqual((codigo, cuerpo), (200, b"#!/bin/sh\n"))
        self.assertTrue(cab["Content-Disposition"].startswith("attachment"))
        self.assertEqual(cab["Content-Type"], "application/octet-stream")
        self.assertEqual(nombre_de_archivo("../../.bashrc"), "bashrc")

    async def test_caduca_a_los_30_dias(self):
        await self.alta("ana")
        _, datos, _ = await self.subir("ana", b"viejo")
        fichero = Path(self.dir.name, "archivos", datos["mensaje"]["archivo"]["id"])
        self.avanzar(29 * 86400)
        self.c.caducar()
        self.assertTrue(fichero.exists())
        self.avanzar(2 * 86400)
        self.c.caducar()
        self.assertFalse(fichero.exists())
        self.assertEqual(self.c.db.execute("SELECT COUNT(*) FROM mensajes").fetchone()[0], 0)


class Imagenes(Base):
    async def test_quita_metadatos_y_da_miniatura(self):
        await self.alta("ana")
        original = io.BytesIO()
        exif = Image.Exif()
        exif[0x010F] = "CamaraSecreta"
        Image.new("RGB", (900, 600), "red").save(original, "JPEG", exif=exif)
        self.assertIn(b"CamaraSecreta", original.getvalue())
        _, datos, _ = await self.subir("ana", original.getvalue(), nombre="f.jpg")
        archivo = datos["mensaje"]["archivo"]
        self.assertTrue(archivo["imagen"])
        _, limpio, _ = await self.pedir("GET", f"/archivos/{archivo['id']}", "ana")
        self.assertNotIn(b"CamaraSecreta", limpio)
        _, mini, _ = await self.pedir("GET", f"/miniaturas/{archivo['id']}", "ana")
        self.assertLessEqual(max(Image.open(io.BytesIO(mini)).size), 360)

    async def test_avatar_cuadrado_y_rechaza_lo_que_no_es_imagen(self):
        uid = await self.alta("ana")
        self.assertEqual((await self.pedir("PUT", "/avatar", "ana", data=b"basura"))[0], 400)
        png = io.BytesIO()
        Image.new("RGB", (500, 200), "blue").save(png, "PNG")
        _, datos, _ = await self.pedir("PUT", "/avatar", "ana", data=png.getvalue())
        self.assertEqual(datos["yo"]["avatar"], 1)
        _, cuerpo, _ = await self.pedir("GET", f"/avatar/{uid}", "ana")
        self.assertEqual(Image.open(io.BytesIO(cuerpo)).size, (256, 256))


class Directos(Base):
    cifrado = CABECERA_AGE + "\nabc\n-----END AGE ENCRYPTED FILE-----\n"

    async def test_solo_cifrados_y_solo_para_sus_dos_personas(self):
        ana = await self.alta("ana")
        beto = await self.alta("beto")
        await self.alta("carla")
        self.assertEqual((await self.decir("ana", "en claro", para=beto))[0], 400)
        codigo, datos, _ = await self.decir("ana", "", para=beto, cifrado=self.cifrado)
        self.assertEqual((codigo, datos["mensaje"]["texto"]), (200, ""))
        self.assertEqual([m["de"] for m in self.c.saludo(beto)["mensajes"]], [ana])
        self.assertEqual(self.c.saludo(self.c.uid_de(K["carla"]))["mensajes"], [])
        self.avanzar()
        self.assertEqual((await self.subir("ana", b"x", nombre="secreto.pdf", para=beto))[0], 400)
        _, datos, _ = await self.subir("ana", b"cifrado", nombre="secreto.pdf", para=beto, cifrado=self.cifrado)
        self.assertNotIn("secreto", json.dumps(datos))
        ruta = f"/archivos/{datos['mensaje']['archivo']['id']}"
        self.assertEqual((await self.pedir("GET", ruta, "carla"))[0], 404)
        self.assertEqual((await self.pedir("GET", ruta, "beto"))[0], 200)

    async def test_bloquear(self):
        await self.alta("ana")
        beto = await self.alta("beto")
        await self.pedir("POST", "/bloqueos", "beto", json={"uid": self.c.uid_de(K["ana"]), "bloquear": True})
        self.assertEqual((await self.decir("ana", "", para=beto, cifrado=self.cifrado))[0], 403)
        await self.decir("ana", "en general")
        self.assertEqual(self.c.saludo(beto)["mensajes"], [])


class Moderacion(Base):
    async def test_tres_denuncias_ocultan(self):
        for n in K:
            await self.alta(n)
        _, datos, _ = await self.decir("ana", "spam")
        for n in ("beto", "carla"):
            await self.pedir("POST", "/denuncias", n, json={"n": datos["mensaje"]["n"]})
        self.assertEqual(self.c.db.execute("SELECT COUNT(*) FROM mensajes").fetchone()[0], 1)
        await self.pedir("POST", "/denuncias", "dani", json={"n": datos["mensaje"]["n"]})
        self.assertEqual(self.c.db.execute("SELECT COUNT(*) FROM mensajes").fetchone()[0], 0)

    async def test_vetar_pide_clave_y_no_deja_volver(self):
        await self.alta("ana")
        _, datos, _ = await self.decir("ana", "troll")
        orden = {"accion": "vetar", "n": datos["mensaje"]["n"]}
        self.assertEqual((await self.pedir("POST", "/admin", "mala", json=orden))[0], 401)
        self.assertEqual((await self.pedir("POST", "/admin", "secreto", json=orden))[0], 200)
        self.assertEqual((await self.decir("ana", "otra"))[0], 403)


class AvisosYCopias(Base):
    async def test_estado_publico_y_aviso(self):
        codigo, datos, _ = await self.pedir("GET", "/estado")
        self.assertEqual(codigo, 200)
        self.assertEqual(datos["aviso"], "")
        self.assertIn("cliente_minimo", datos)
        orden = {"accion": "aviso", "texto": "Mantenimiento\na las 18:00"}
        self.assertEqual((await self.pedir("POST", "/admin", "mala", json=orden))[0], 401)
        codigo, datos, _ = await self.pedir("POST", "/admin", "secreto", json=orden)
        self.assertEqual(datos["aviso"], "Mantenimiento a las 18:00")
        self.assertEqual((await self.pedir("GET", "/estado"))[1]["aviso"], "Mantenimiento a las 18:00")
        uid = await self.alta("ana")
        self.assertEqual(self.c.saludo(uid)["aviso"], "Mantenimiento a las 18:00")
        await self.pedir("POST", "/admin", "secreto", json={"accion": "aviso"})
        self.assertEqual((await self.pedir("GET", "/estado"))[1]["aviso"], "")

    async def test_copia_diaria_una_vez_y_rota(self):
        await self.alta("ana")
        await self.decir("ana", "hola")
        # La tarea de cada hora ya hace la de hoy al arrancar: se rehace con el mensaje dentro.
        copias = Path(self.dir.name) / "copias"
        for vieja in copias.glob("*.db"):
            vieja.unlink()
        primera = self.c.copia_diaria()
        self.assertIsNotNone(primera)
        self.assertIsNone(self.c.copia_diaria(), "solo una al día")
        import sqlite3
        with sqlite3.connect(primera) as db:
            self.assertEqual(db.execute("SELECT COUNT(*) FROM mensajes").fetchone()[0], 1)
        for _ in range(9):
            self.avanzar(86400)
            self.c.copia_diaria(conservar=7)
        self.assertEqual(len(list((Path(self.dir.name) / "copias").glob("comunidad-*.db"))), 7)


class TiempoReal(Base):
    async def leer(self, resp, evento):
        nombre = ""
        while True:
            linea = (await asyncio.wait_for(resp.content.readline(), 3)).decode().rstrip("\n")
            if linea.startswith("event: "):
                nombre = linea[7:]
            elif linea.startswith("data: ") and nombre == evento:
                return json.loads(linea[6:])

    async def test_saludo_presencia_y_mensajes(self):
        ana = await self.alta("ana")
        beto = await self.alta("beto")
        a = await self.web.get("/eventos", headers={"Authorization": f"Bearer {K['ana']}"})
        self.assertEqual((await self.leer(a, "hola"))["conectados"], [ana])
        b = await self.web.get("/eventos", headers={"Authorization": f"Bearer {K['beto']}"})
        while {u["uid"] for u in (await self.leer(a, "conectados"))["usuarios"]} != {ana, beto}:
            pass
        await self.decir("beto", "hola ana")
        self.assertEqual((await self.leer(a, "mensaje"))["mensaje"]["texto"], "hola ana")
        b.close()
        while [u["uid"] for u in (await self.leer(a, "conectados"))["usuarios"]] != [ana]:
            pass
        a.close()


class Informes(Base):
    PILA = "f@file:///home/pepe/.cache/macdots/shell:120:5\n@file:///home/pepe/x.js:4:2"

    def fallo(self, equipo, **extra):
        return {"origen": "shell", "version": "1.0.0", "mensaje": "TypeError: x is null en /home/pepe/a",
                "pila": self.PILA, "equipo": hashlib.sha256(equipo.encode()).hexdigest(),
                "sistema": {"distro": "CachyOS", "gpu": "AMD"}, **extra}

    async def admin(self, accion, n=None, texto=None):
        return await self.pedir("POST", "/admin", "secreto", json={"accion": accion, "n": n, "texto": texto})

    async def test_limpia_datos_privados_y_agrupa(self):
        raro = "TypeError: x is null en /home/pepe/a pepe@correo.es 192.168.1.20 token=abc"
        codigo, datos, _ = await self.pedir("POST", "/fallos", json=self.fallo("uno", mensaje=raro))
        self.assertEqual(codigo, 200, datos)
        fila = self.c.db.execute("SELECT * FROM fallos").fetchone()
        for privado in ("pepe", "correo.es", "192.168", "abc"):
            self.assertNotIn(privado, fila["mensaje"] + fila["pila"])
        # Otra versión y otra línea: el mismo fallo.
        await self.pedir("POST", "/fallos", json=self.fallo("uno", version="1.0.1", mensaje=raro,
                         pila=self.PILA.replace(":120:5", ":130:9")))
        self.assertEqual(self.c.db.execute("SELECT COUNT(*), MAX(veces) FROM fallos").fetchone()[:], (1, 2))

    async def test_rechaza_basura(self):
        codigo, _, _ = await self.pedir("POST", "/fallos", json={"origen": "otro", "mensaje": "x"})
        self.assertEqual(codigo, 400)
        codigo, _, _ = await self.pedir("POST", "/fallos", json={"origen": "shell", "mensaje": ""})
        self.assertEqual(codigo, 400)

    async def test_github_solo_si_se_repite_y_con_cupo(self):
        await self.pedir("POST", "/fallos", json=self.fallo("uno"))
        _, p, _ = await self.admin("pendientes")
        self.assertEqual(p["nuevos"], [])
        await self.pedir("POST", "/fallos", json=self.fallo("dos"))
        _, p, _ = await self.admin("pendientes")
        self.assertEqual(len(p["nuevos"]), 1)
        self.assertIn("2 equipos", p["nuevos"][0]["cuerpo"])
        self.assertNotIn("pepe", p["nuevos"][0]["cuerpo"])
        firma = p["nuevos"][0]["firma"]
        codigo, _, _ = await self.admin("issue", firma, "https://github.com/x/y/issues/7")
        self.assertEqual(codigo, 200)
        _, p, _ = await self.admin("pendientes")
        self.assertEqual(p["nuevos"], [])
        # Sin clave de administración no se ve nada.
        codigo, _, _ = await self.pedir("POST", "/admin", "otra", json={"accion": "pendientes"})
        self.assertEqual(codigo, 401)
        # Cupo diario: como mucho `maximo_dia` incidencias nuevas.
        self.c.informes.maximo_dia = 1
        for n in range(3):
            for e in ("a", "b"):
                self.c.frenar = lambda *a: None
                await self.pedir("POST", "/fallos", json=self.fallo(e, mensaje=f"Error distinto {'x' * n}"))
        _, p, _ = await self.admin("pendientes")
        self.assertEqual(p["nuevos"], [])

    async def test_resumen_cuenta_cada_version_de_cero(self):
        # El mismo equipo dos veces en la misma versión cuenta una.
        for equipo in ("a", "b", "a"):
            self.c.informes.compat(equipo, {"resultado": "ok", "version": "1.0.0", "modelo": "X"})
        _, r, _ = await self.admin("resumen")
        self.assertEqual((r["version_actual"], r["equipos_version_actual"]), ("1.0.0", 2))
        # Sale la 1.0.10: su cuenta empieza de cero y la 1.0.0 queda en el historial.
        self.c.informes.compat("a", {"resultado": "ok", "version": "1.0.10", "modelo": "X"})
        r = self.c.informes.resumen()
        self.assertEqual((r["version_actual"], r["equipos_version_actual"], r["equipos_total"]), ("1.0.10", 1, 2))
        self.assertEqual(r["por_version"]["1.0.0"], 2)
        self.c.conectar(self.c.uid_de(K["ana"]), "1.2.3.4")
        _, r, _ = await self.admin("resumen")
        self.assertEqual((r["conectados"], r["pico"]), (1, 1))
        _, r, _ = await self.admin("resumen", texto="reiniciar")
        self.assertEqual(r["pico"], 0)

    async def test_compat_agrupa_por_modelo(self):
        base = {"modelo": "ThinkPad T14", "cpu": "AMD Ryzen 7", "gpu": "AMD Radeon", "distro": "Arch Linux",
                "arranque": "grub", "version": "1.0.0"}
        await self.pedir("POST", "/compat", json={**base, "resultado": "ok", "equipo": "a" * 64})
        await self.pedir("POST", "/compat", json={**base, "resultado": "fallos", "fases": ["paquetes"],
                                                  "equipo": "b" * 64})
        # El mismo equipo y versión otra vez: reemplaza, no suma.
        await self.pedir("POST", "/compat", json={**base, "resultado": "ok", "equipo": "a" * 64})
        codigo, datos, _ = await self.pedir("GET", "/compat?modelo=ThinkPad%20T14")
        self.assertEqual(codigo, 200)
        e = datos["equipos"][0]
        self.assertEqual((e["instalaciones"], e["sin_fallos"], e["fases_con_fallos"]), (2, 1, ["paquetes"]))
        codigo, _, _ = await self.pedir("POST", "/compat", json={**base, "resultado": "ok"})
        self.assertEqual(codigo, 429)  # tres envíos cada 10 minutos por dirección
        self.c.frenar = lambda *a: None
        codigo, _, _ = await self.pedir("POST", "/compat", json={**base, "resultado": "quizá"})
        self.assertEqual(codigo, 400)


if __name__ == "__main__":
    unittest.main()
