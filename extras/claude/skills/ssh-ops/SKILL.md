---
name: ssh-ops
description: Operate over SSH on the hosts in ~/.ssh/config: inspect, deploy with a backup, verify, and roll back.
---
# SSH

Hosts come from `~/.ssh/config`. Do not put IPs, users, or server paths in this
skill or in project documents.

**Read-only by default.** Any change on a server needs the user to ask for it.

## Change flow
1. Reachability: `ssh -o ConnectTimeout=5 HOST true`. If it fails, report it; do not retry in a loop.
2. Inspect: `ssh HOST 'uname -n; uptime; df -h / | tail -1'`.
3. Backup: `ssh HOST 'cp -a PATH PATH.bak-$(date +%Y%m%d-%H%M)'` or `tar czf`.
4. Apply: `rsync -avz --itemize-changes SOURCE HOST:DEST` (run with `-n` first if it deletes or is large).
5. Verify: `systemctl is-active` or `docker ps`, logs, and a real check (curl or port).
6. Leave the exact rollback command.

## Rules
- Remote commands must be non-interactive; root with `sudo -n`.
- Never use `--delete` without a prior `-n`.
- Use single quotes so the local shell does not expand remote variables.
