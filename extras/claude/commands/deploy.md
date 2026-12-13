---
description: Deploy over SSH with backup and verification (host, local path, remote path)
argument-hint: <host> <local-path> <remote-path>
disable-model-invocation: true
---
Deploy `$ARGUMENTS` (host, local path, remote path) as follows: check reachability, make a dated remote backup, run `rsync -avz --itemize-changes` (use `-n` first when `--delete` is present), verify the service or port, and leave the exact rollback command. If an argument is missing, ask in one line. Final report: at most 6 lines.
