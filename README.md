# ussh

[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![release](https://img.shields.io/github/v/release/lakinsbeast/ussh)](https://github.com/lakinsbeast/ussh/releases)

**Remote shell for AI coding agents** — and for everyone else who outgrew plain SSH.

Session lives on the server. Connection survives sleep, Wi‑Fi flips, and flaky mobile networks. Unlike mosh/tmux, **Claude Code, Codex, and friends keep working**: kitty graphics, Shift+Enter, desktop notifications, OSC 8 links.

[Русский README](README.ru.md)

## Why ussh (not mosh / tmux / plain SSH)

| | SSH | tmux over SSH | mosh | **ussh** |
|---|---|---|---|---|
| Survives network change / laptop sleep | no | session yes, client drops | yes | **yes** |
| Native trackpad scrollback | yes | no (alt screen) | limited | **yes** |
| Kitty graphics (images in terminal) | yes | broken / local only | dropped | **yes** |
| Kitty keyboard (Shift+Enter, etc.) | yes | no | no | **yes** |
| Claude Code / Codex feel local | yes* | no | no | **yes** |
| Works when UDP is flaky / DPI’d | yes | yes | often dies | **UDP + SSH relay** |
| Paste local files/screenshots → remote path | scp/sftp | same | no | **Ctrl+V in-band** |

\*Until the VPN blips. Then your agent session is gone or stuck.

**Pitch:** run Claude Code / Codex / neovim on a fat VPS, keep the laptop thin, roam freely — without losing images, Shift+Enter, or the session.

## Install

### Homebrew

```sh
brew tap lakinsbeast/ussh https://github.com/lakinsbeast/ussh
brew install ussh
# Homebrew 7+ may ask you to trust the formula once:
#   brew trust --formula lakinsbeast/ussh/ussh
ussh -V
```

### Binaries

From [Releases](https://github.com/lakinsbeast/ussh/releases):

| Platform | File |
|---|---|
| macOS (Apple Silicon + Intel) | `ussh-macos` |
| Linux x86_64 | `ussh-linux-x86_64` |
| Linux aarch64 | `ussh-linux-aarch64` |

```sh
chmod +x ussh-macos          # or the linux build
mkdir -p ~/.local/bin
mv ussh-macos ~/.local/bin/ussh
ussh -V
```

Nothing to install on the server: the client uploads a matching build to `~/.local/bin/ussh` on first connect. One binary, client or server mode. Cross-arch works (e.g. Mac client → Linux host).

> **macOS tip:** replace the binary with `rm` + copy, not overwrite in place — otherwise macOS may SIGKILL it due to a cached code signature.

## Quick start

```sh
ussh [user@]host            # new session: main, main-2, …
ussh -s work host           # attach/create session "work"
ussh --list host            # sessions: attached / free + idle time
ussh --kill -s work host    # kill a session
ussh --clean host           # kill sessions idle 7+ days
ussh --ssh="ssh -p 2222" host
```

### Keys

`Ctrl-^` is `Ctrl-6` / `Ctrl-Shift-6`.

| Key | Action |
|---|---|
| `Ctrl-^ .` | detach (session keeps running) |
| `Ctrl-^ h` | history: arrows, PgUp/PgDn, wheel, `g/G`, `/` search, `n/N`, `q` |
| `Ctrl-^ ?` | on-screen key help |
| `Ctrl-^ Ctrl-^` | send a literal `Ctrl-^` |

## Built for AI agents

ussh is tuned so remote agent CLIs behave like a local Ghostty/kitty:

- **Kitty graphics** — images from Claude Code, `chafa`, yazi, matplotlib survive the hop (mosh drops them).
- **Kitty keyboard** — Shift+Enter, Ctrl+Enter, Alt+letter (broken under tmux/mosh).
- **XTVERSION** — reports the *client* terminal name so Claude Code enables graphics.
- **Notifications** — BEL / OSC 9 / OSC 777 / OSC 99 reach the desktop once; OSC 9;4 progress syncs.
- **OSC 8 hyperlinks** — clickable links in scrollback and history.
- **`TERM_PROGRAM` passthrough** — agents pick the right notifier/renderer.
- **In-band file paste** — Ctrl+V / Cmd+V uploads screenshots and files over the same encrypted channel; remote path is typed for you.

Use Ghostty or kitty locally. Force graphics with `USSH_GRAPHICS=1`.

### Recipe: Claude Code on a VPS

```sh
# on your laptop (Ghostty/kitty)
brew install ussh          # or install a release binary
ussh -s claude user@vps    # durable named session

# inside the session, on the VPS
# install Claude Code as usual, then:
claude
```

Detach with `Ctrl-^ .`, close the laptop, open again later:

```sh
ussh -s claude user@vps
```

Same session, same agent, images and Shift+Enter still work.

## How it works (short)

- **Bootstrap** over SSH: `ussh server connect NAME` starts or finds a session (`setsid`), returns a key + UDP port (60001–61000).
- **Transport:** custom UDP, ChaCha20-Poly1305, masked headers (no fixed wire signature). Not QUIC — DPI often kills QUIC; this path is meant to survive that.
- **Dual path:** every packet goes UDP *and* over a persistent SSH relay; duplicates are dropped. Relay stays up even when UDP “works” (some NATs pass the first seconds, then blackhole UDP). If SSH dies, the client respawns it; after ~5s offline it reconnects in the background (`BatchMode` — key/agent required). Reconnect never invents a new session if yours is gone.
- **Screen sync:** server-side `vt100`, deflate diffs, loss-tolerant; input is an offset byte stream.
- **Roaming:** server answers recent valid peer addresses (~15s).
- **Native scroll:** no alternate-screen trap; scrollback is local; full history on the server (`Ctrl-^ h`, up to 50k lines).

## File paste (Ctrl+V)

Clipboard image or Finder/file-manager files → upload into `~/.ussh/run/<session>.files/` → remote paths inserted (bracketed paste when enabled). Text Ctrl+V passes through. Progress bar; `Ctrl+C` cancels. Survives roam/sleep because it uses the session channel, not a fresh `scp`.

## Build from source

```sh
./dist.sh          # dist/ussh-linux-* and (with zig) dist/ussh-macos
./setup-cross.sh   # once: zig + cargo-zigbuild for the macOS universal client
```

The client embeds Linux server binaries (`USSH_EMBED_DIR`, see `build.rs`) so a Mac client can bootstrap a Linux host by `uname` + FNV build-id.

Debug: client `USSH_LOG=/path`; server if `~/.ussh/debug` exists → `~/.ussh/run/NAME.debug`.

Test knobs: `USSH_DROP`, `USSH_UDP_DROP`, `USSH_NO_UDP`, `USSH_ROAM_SECS`, `USSH_BLACKHOLE`, `USSH_TEST_CLIPBOARD` — see [README.ru.md](README.ru.md) for the full list.

## License

MIT — [LICENSE](LICENSE). Vendored `vt100` in `vendor/vt100` is also MIT (Jesse Luehrs).
