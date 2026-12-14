# Servidor de comunidad de MacDots

Perfiles, conectados en tiempo real, chat general, mensajes directos cifrados y archivos.

| Límite | Valor |
|---|---|
| Archivo | 10 MB |
| Subidas por persona | 50 MB al día |
| Espacio de archivos | 10 GB (los mensajes no cuentan; lleno, se sigue escribiendo) |
| Caducidad | 30 días |
| Ritmo | 3 mensajes seguidos y después uno cada 5 s |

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
