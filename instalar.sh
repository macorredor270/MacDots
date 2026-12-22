#!/usr/bin/env sh
# The updater and the links of 1.x call it by this name.
exec "$(dirname -- "$(readlink -f -- "$0")")/install.sh" "$@"
