#!/usr/bin/env sh
# The interface and the aliases of 1.x call it by this name.
exec "$(dirname -- "$(readlink -f -- "$0")")/update.sh" "$@"
