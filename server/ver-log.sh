#!/bin/sh
# Lee el registro del servidor de la comunidad (está dentro del contenedor, en /datos).
#   ./ver-log.sh              últimas 200 líneas
#   ./ver-log.sh -f           seguir en vivo
#   ./ver-log.sh 1000         últimas 1000 líneas
#   ./ver-log.sh buscar TEXTO todo el historial (también los archivos rotados) que contenga TEXTO
#   ./ver-log.sh descargar    copia todo a ./comunidad-log/ en esta carpeta
c=macdots-comunidad
case "${1:-}" in
  -f) exec docker exec "$c" tail -n 50 -f /datos/comunidad.log ;;
  buscar) shift; exec docker exec "$c" sh -c 'cat $(ls -r /datos/comunidad.log.* 2>/dev/null) /datos/comunidad.log' | grep -i -- "$*" ;;
  descargar) mkdir -p comunidad-log && docker cp "$c:/datos/." comunidad-log/ && rm -f comunidad-log/comunidad.db* && ls -la comunidad-log | grep log ;;
  ''|[0-9]*) exec docker exec "$c" tail -n "${1:-200}" /datos/comunidad.log ;;
  *) echo "uso: $0 [-f | N | buscar TEXTO | descargar]" >&2; exit 2 ;;
esac
