#!/bin/sh
# Reads the journal of the server, which is inside the container.
#   ./ver-log.sh              last 200 lines
#   ./ver-log.sh -f           live
#   ./ver-log.sh 1000         last 1000 lines
#   ./ver-log.sh buscar TEXTO the whole history, also the rotated files
#   ./ver-log.sh descargar    copies it to ./comunidad-log/
c=macdots-comunidad
case "${1:-}" in
  -f) exec docker exec "$c" tail -n 50 -f /datos/comunidad.log ;;
  buscar) shift; exec docker exec "$c" sh -c 'cat $(ls -r /datos/comunidad.log.* 2>/dev/null) /datos/comunidad.log' | grep -i -- "$*" ;;
  descargar) mkdir -p comunidad-log && docker exec "$c" sh -c 'cd /datos && tar c comunidad.log*' | tar x -C comunidad-log && ls -la comunidad-log ;;
  ''|[0-9]*) exec docker exec "$c" tail -n "${1:-200}" /datos/comunidad.log ;;
  *) echo "uso: $0 [-f | N | buscar TEXTO | descargar]" >&2; exit 2 ;;
esac
