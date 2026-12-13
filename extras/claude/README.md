# Claude Code · MAC configuration

This folder holds a Claude Code configuration with no personal data: no
credentials, history, projects, server names, or private paths. The installer
links it into `~/.claude`.

The configuration does not force a language. Global rules, agents, and skills
reply in the language of the user's request.

## Contents

| Path | Purpose |
|---|---|
| `settings.json` | Global settings. Uses `$HOME` for hooks and the status line. |
| `CLAUDE.md` | Global rules for replies, work, and limits. |
| `agents/` | Agents: explorer, mechanic, verifier, system, researcher, coder, debugger, and reviewer. |
| `commands/` | Commands `/backup`, `/status`, `/deploy`, and `/cleanup`. |
| `skills/` | Arch, SSH, Minecraft, Unity, reverse engineering, web, coding, assets, and debugging skills. |
| `hooks/` | Dangerous-command guard, skill router, notification, and session-start panel. |
| `scripts/statusline.py` | Two-line status bar. |
| `themes/mac.json` | Blue `custom:mac` theme. |

## Installation

The MAC installer links `settings.json`, `CLAUDE.md`, and the `agents`,
`commands`, `skills`, `themes`, `hooks`, and `scripts` folders into `~/.claude`.
It moves any existing file to a dated backup first.

It does not touch:

- `~/.claude/.credentials.json`
- `~/.claude.json`
- `~/.claude/projects/`, `history`, `file-history`, sessions, or caches

## Safety

- `permissions.defaultMode` is `default`, not `bypassPermissions`. Claude asks
  before tools that are not explicitly allowed.
- `remoteControlAtStartup` and agent notifications are off.
- The `guard.py` hook blocks destructive recursive removals and writes to real
  disks, but it is not a sandbox.
- Hooks use `python3` and `$HOME/.claude`; they need no absolute paths.
- Third-party skills keep their licenses (`caveman`, `systematic-debugging`,
  `verification-before-completion`).
