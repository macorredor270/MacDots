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
    async def test_tres_seguidos_y_luego_uno_cada_cinco_segundos(self):
        await self.alta("ana")
        for i in range(3):
            self.assertEqual((await self.decir("ana", f"m{i}"))[0], 200)
        codigo, datos, cabeceras = await self.decir("ana", "m3")
        self.assertEqual((codigo, datos["espera"], cabeceras["Retry-After"]), (429, 5, "5"))
        self.avanzar(5)
        self.assertEqual((await self.decir("ana", "m3"))[0], 200)
        self.assertEqual((await self.decir("ana", "m4"))[0], 429)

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
        self.assertEqual(Image.open(io.BytesIO(cuerpo)).size, (128, 128))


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


if __name__ == "__main__":
    unittest.main()
