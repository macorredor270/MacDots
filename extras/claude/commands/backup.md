---
description: Dated backup of the Claude Code configuration
allowed-tools: Bash(tar *), Bash(mkdir *), Bash(du *), Bash(date *)
disable-model-invocation: true
---
Create a dated `tar.gz` in `~/Backups/claude` with `settings.json`, `CLAUDE.md`, `agents`, `commands`, `skills`, `themes`, `hooks`, and `scripts` from `~/.claude`. Do not include `.credentials.json`, `projects`, `history`, `file-history`, or sessions. Report the file and its size in one line.
