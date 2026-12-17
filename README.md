# volinit

The volnix terminal admin panel. Every new shell opens on an animated VOLNIX wordmark;
any key reveals a row of category tiles. Pick a category, drill into its
submenu, and land on an endpoint: the panel closes and your shell runs the command.

Ember highlights, bone text and crimson warnings on an obsidian background. Wireframes render as real pixels in kitty
(graphics protocol) and fall back to braille everywhere else.

![volinit: loader, tile row re-theming live through four Noctalia color schemes, submenus, POWER confirm, and a systemd report endpoint, recorded in kitty](demo/demo.gif)

## Categories

| Tile | Leads to |
|---|---|
| NETWORK | `cd ~/Code/lowcache-git/thePanhandler && make` |
| SYSTEM | S.M.A.R.T. (`sudo smartctl -a`, per disk) · systemd failed units · `htop` |
| CODE | REPO: pick a repo under `~/Code`, then `lazygit` · GIT: `gh skill search`, `ssh-add` |
| AI | claude · muse · codex · opencode · antigravity · nodecode · ollama models · Open WebUI |
| POWER | reboot · shutdown · logout (each behind a confirm) |
| NIX | `cd ~/.nix-config && make` · `nix search nixpkgs` · `nix-shell -p` |
| TERM | straight to the prompt |

## Keys

`←` `→` select · `⏎` / `↓` engage · `↑` / `⌫` back · `ESC` abort to shell at any level ·
`1`–`9` jump. Mouse: hover selects, click engages, click a collapsed sliver to jump.

## Install

Flake input, then in fish:

```fish
volinit init fish | source   # defines the `volinit` wrapper
volinit                      # run it (e.g. from interactive shell init)
```

The wrapper is what lets an endpoint change your shell's directory: the panel writes
the chosen directory and command to a handoff file, and the wrapper `cd`s and runs it.
Without the wrapper, `volinit` runs the endpoint itself as a child process.

```
volinit [--no-intro] [--gfx auto|kitty|braille] [--handoff FILE]
```

`VOLINIT_NO_INTRO=1` skips the loader; `VOLINIT_GFX` sets the renderer.
Set `VOLINIT_REDUCED_MOTION=1` for static artwork and instant transitions, including exit.
In TrueColor mode, Volinit checks `$XDG_CONFIG_HOME/kitty/themes/noctalia.conf` (default `~/.config/kitty/themes/noctalia.conf`) once per second. Noctalia’s active tab colors drive highlights, inactive tabs supply muted text and surfaces, and `color1` marks warnings. Missing or incomplete themes retain the last valid colors, starting with the built-in ember palette.

Text and braille colors adapt to TrueColor, 256-color or basic terminals using `COLORTERM` and `TERM`.

## Build

```
nix build            # ./result/bin/volinit, tests run in the build
nix develop          # cargo, rustc, clippy, rustfmt, rust-analyzer
cargo test
```

Headless frame review: `cargo test snapshot -- --ignored` writes cell dumps to
`target/snap/`; `scripts/snap2png.py FONT.ttf target/snap` paints them to PNG.

Demo: `OUT=demo scripts/record-demo.sh` drives a real kitty window on niri (kitty
remote control + wf-recorder) and writes `demo.mp4` and `demo.gif`. Endpoints really
run; the POWER confirm is checked on screen and dismissed, never accepted. On the
dashboard it cycles the Noctalia schemes in `SCHEMES` (re-theming the whole desktop),
then restores yours; `SCHEMES=""` skips that. To record a local build, put
`target/release` first on `PATH`.

---

If volinit is useful to you, you can [sponsor the work](https://github.com/sponsors/lowcache)
or [buy me a coffee](https://buymeacoffee.com/lowcache).

---
*lowcache 2026*
