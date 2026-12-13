---
name: minecraft-server
description: Minecraft servers (Paper, proxy, worlds, datapacks, and resource packs) over SSH: console, players, deployment, and backups.
---
# Minecraft servers

Use the `ssh-ops` skill. Read-only by default. Hosts and paths come from
`~/.ssh/config` and the project's private documentation; do not write them here.

## Method
- Discover before assuming: `ssh HOST 'ls; docker ps; systemctl list-units | grep -iE "minecraft|paper"'`.
- Before regenerating a world or changing a service, back up the world and the configuration.
- Resource pack: after changing it, recalculate the SHA-1 and update `resource-pack-sha1` in `server.properties`.
- Check the Java version and heap before changing startup.
- Leave the rollback command.

## Good practice
- One service per server; use `systemd` or Docker, not both at once.
- Tell players before restarts.
- Never publish tokens, IPs, or private paths in the repository.
