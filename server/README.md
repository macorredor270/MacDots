# Servidor de comunidad de MacDots

Perfiles, conectados en tiempo real, chat general, mensajes directos cifrados y archivos.

| Límite | Valor |
|---|---|
| Archivo | 90 MB |
| Subidas por persona | 1 GB al día |
| Espacio de archivos | 10 GB (los mensajes no cuentan; lleno, se sigue escribiendo) |
| Caducidad | 30 días |
| Mensaje | 2000 caracteres |
| Ritmo | 8 mensajes seguidos y después uno cada 2 s |

## Montarlo

```sh
cp -r server ~/macdots-comunidad && cd ~/macdots-comunidad
umask 077
printf 'ADMIN_TOKEN=%s\n' "$(python3 -c 'import secrets;print(secrets.token_urlsafe(32))')" > .env
```

**Solo en casa:** añade `ESCUCHA=LA_IP_DE_TU_SERVIDOR` a `.env` y ejecuta
`docker compose -f compose.yaml -f compose.lan.yaml up -d --build`.

**En internet:** crea un túnel en Cloudflare (Zero Trust → Networks → Tunnels) con un nombre público que apunte a
`http://comunidad:8787`, añade a `.env` `TUNNEL_TOKEN=…` y `TRAS_CLOUDFLARE=1`, y ejecuta
`docker compose --profile publico up -d --build`.

**Sin panel**, desde la línea de órdenes: `cloudflared tunnel login`, `tunnel create` y `tunnel route dns`; guarda en `tunel/`
la credencial (`cred.json`) y un `config.yml` cuyo `ingress` apunte a `http://comunidad:8787` (y responda 404 a `^/admin`), y añade
`-f compose.yaml -f compose.dominio.yaml` a la orden anterior.

Después, cada equipo usa la dirección de `config/comunidad.url` o la suya en `~/.config/macdots/comunidad.url`.

## Registro (log)

El servidor escribe `/datos/comunidad.log` dentro del contenedor (hora UTC, 20 MB por archivo y 11 archivos
como máximo) y lo repite en `docker logs`. Una línea por suceso, con claves `clave=valor`:

| Evento | Qué anota |
|---|---|
| `arranque`, `parada`, `estado` | configuración al empezar; cada hora: usuarios, conectados, mensajes, archivos, bytes |
| `http` | cada petición: método, ruta, estado, milisegundos, uid, origen (hash de 8 caracteres), bytes y el motivo si se rechazó |
| `registro`, `perfil`, `avatar` | altas, cambios de apodo o frase, fotos |
| `mensaje`, `edicion`, `borrado` | texto del canal general (con el antes y el después de cada edición) y el motivo de cada borrado |
| `directo` | solo metadatos (quién, a quién, tamaño). **El contenido va cifrado y nunca se anota** |
| `archivo` | quién, tamaño, tipo y nombre (los nombres de los directos van cifrados y no se anotan) |
| `denuncia`, `bloqueo`, `moderacion`, `veto` | todo lo de seguridad |
| `conexion`, `desconexion` | quién entra y sale del tiempo real |

Las direcciones nunca salen en claro: solo un hash de 8 caracteres, el mismo con el que el servidor ya las vetaba.
Los fallos inesperados llevan el traceback completo (nivel `ERROR`).

```sh
./ver-log.sh                 # últimas 200 líneas
./ver-log.sh -f              # en vivo
./ver-log.sh buscar edicion  # en todo el historial
./ver-log.sh descargar       # copia el log a ./comunidad-log/
```

## Avisos y caídas

Si el servidor deja de responder (corte de luz, sin internet en casa), los clientes lo detectan y muestran
«El servicio de comunidad no está disponible» con los canales de soporte (Instagram y TikTok @macorredor.dev,
issues de GitHub). Para dar más detalle aunque el servidor esté apagado, edita `estado.json` en la raíz del
repositorio (se puede hacer desde la web de GitHub en el móvil):

```json
{ "aviso": "Corte de luz en el servidor. Vuelve en cuanto se restablezca.", "nivel": "caida" }
```

`nivel`: `info` (aviso normal), `aviso` o `caida`. Vacío, no se muestra nada. Los clientes lo leen al perder la
conexión y cada hora.

Con el servidor encendido, el aviso se pone al momento para todos:

```sh
docker exec macdots-comunidad python3 moderar.py aviso "Mantenimiento a las 18:00"
docker exec macdots-comunidad python3 moderar.py aviso        # lo quita
```

`GET /estado` devuelve el aviso y la versión mínima del cliente (`CLIENTE_MINIMO`, por defecto 1.2): los clientes
más viejos ven «Hay una versión nueva de MacDots».

## Copias de la base

Cada día se hace una copia coherente de `comunidad.db` en `/datos/copias/comunidad-AAAAMMDD.db` y se guardan las
siete últimas. La base usa `synchronous=FULL` para aguantar cortes de luz. Para recuperar una:

```sh
docker compose stop comunidad
docker run --rm -v macdots-comunidad_datos:/datos alpine cp /datos/copias/comunidad-AAAAMMDD.db /datos/comunidad.db
docker compose start comunidad
```

## Moderar

```sh
docker exec macdots-comunidad python3 moderar.py listar
docker exec macdots-comunidad python3 moderar.py borrar 12
docker exec macdots-comunidad python3 moderar.py vetar 12
docker exec macdots-comunidad python3 moderar.py estado
```

Quien aloja un chat público responde de lo que se publica en él: revisa las denuncias.

**Cuidado con `vetar`:** bloquea la cuenta y también la dirección IP desde la que se registró, así que deja fuera a
cualquiera que comparta esa conexión (tu propia casa incluida, si la cuenta era tuya). Para un mensaje suelto usa `borrar`.

## Pruebas

```sh
python3 -m venv /tmp/env && /tmp/env/bin/pip install -r requirements.txt
/tmp/env/bin/python -m unittest test_comunidad
```
