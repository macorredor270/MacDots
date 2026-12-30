# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

MacDots 2.0: a Hyprland desktop for Arch Linux. Quickshell (QML) draws, Rust holds all the logic.
It will replace MacDots 1.x (`~/MacDots`) in the same GitHub repository.

- `docs/STRUCTURE.md`: full tree, rules, languages, and the decisions and why.
- `docs/PARITY.md`: every 1.x feature and its state. Update its row when you finish or change one.

## Commands

```bash
cargo xtask check                      # fmt, clippy -D warnings, tests, cargo-deny, i18n, QML
cargo xtask format                     # rustfmt + qmlformat
cargo xtask i18n                       # only the translations
cargo xtask qml                        # only qmlformat, qmllint and the QML tests
cargo test -p macd --test protocol     # one test file
cargo test -p macdots-proto fixtures_match_the_types   # one test
```

CI also runs these, which `xtask check` does not cover:

```bash
shellcheck -S warning *.sh scripts/*.sh scripts/askpass tests/*.sh
sh tests/updater.sh
zsh tests/shell-compat.zsh
```

By hand, inside Hyprland, after touching how things are drawn or animated:

```bash
sh tests/fps.sh                        # every screen moves at its own rate, from 40 to 144 Hz
```

Package names: `macd`, `mac`, `macdots-install`, `macdots-server`, `macdots-proto`, `xtask`.

`./install.sh --simular` is the installer's dry run. Without `--simular` it changes the real system.

## Architecture

- `macd` is the shell's daemon: one JSON request per line on stdin, one JSON event per line on
  stdout. Quickshell starts it and only `quickshell/services/Macd.qml` talks to it.
- `crates/proto` defines those messages. `macd`, `mac`, `install` and `server` depend on `proto`
  and never on each other.
- A protocol change touches `proto`, its JSON in `crates/proto/fixtures/` and the tests of both
  sides, in the same commit.
- What Quickshell already provides (Hyprland, PipeWire, MPRIS, tray, notifications, Bluetooth,
  Polkit) is used straight from QML, not duplicated in Rust.
- QML modules use `widgets/`, `services/`, `utils/` and `theme/`; a module never imports another.
  Colours and sizes live only in `theme/`.
- Each file in `quickshell/apps/` is an application in its own process, with its own `macd --quiet`;
  `mac app NAME [page]` opens it or changes its page. The folders next to it are symlinks.
  The chat is the exception: a window of the bar's process, which receives the messages.
- The lock screen (`quickshell/lock.qml`) is a separate process, so it survives the bar closing.
- Text of the installer: `frase!("…{gap}…", gap = value)` or `tr("…")` in Rust, `t "…{0}…"` in the shell
  scripts, by its Spanish text. Every phrase is a line of `i18n/install.jsonl`, in the 12 languages.
- UI text goes through `I18n.tr("key")`. A new key goes in all 12 `i18n/*.json` with the same
  `{gaps}`; `es.json` is the reference.
- The server keeps the HTTP API and the SQLite database of 1.x; `crates/server/tests/contract.rs`
  can run against both servers.

## Careful with

- **Pushing to `main` of the public repository offers the update to every 1.x user at once.**
- `mac shell` runs the project that `~/.local/share/macdots` links to, which may be `~/MacDots`
  and not this checkout. `MACDOTS_REPO` changes the project and `MACD_BIN` the daemon.
- Paths that 1.x machines depend on; do not move or rename: `instalar.sh`, `actualizar.sh`,
  `estado.json`, `scripts/macdots-shell`, `config/`, `shell/`, `local-share/`,
  `~/.local/state/macdots/comunidad` and `~/.local/state/fondos`. Losing the chat identity in
  `comunidad` means losing the account.
- `extras/grub/` and `extras/plymouth/` are compared byte by byte: any edit, even whitespace,
  makes the installer reinstall them.
- Migration from 1.x (`crates/install/src/migrate`) copies the user's data, never moves it.

## Conventions

- Code, comments and commits in English. The existing Spanish commands and flags (`mac grabar`,
  `--simular`) stay as they are.
- `unsafe` is denied in the whole workspace.
- No silenced errors, no `sh -c` with variable data; secrets go through stdin, never as arguments.
- Unit tests sit next to the code, whole-process tests in the crate's `tests/`, and tests that
  cross several pieces in the root `tests/`.
