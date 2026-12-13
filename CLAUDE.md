# infernal-init — Project Scope

`infernal-init` is a high-performance shell-initiation banner written in Nim. It is
a "fetch"-style tool stripped of the system-telemetry focus: the point is the custom
ASCII art and branding, not the sysinfo. Binary name: `volinit`.

## What this repo is
- Single-binary Nim program. Source: `src/volinit.nim`. Nimble: `volinit.nimble` (v0.1.0, MIT, author lowcache).
- ASCII art assets are embedded at **compile time** via `staticRead("../assets/tbann")`.
  Changing art means editing `assets/tbann` (the dissected art block) and/or the inline
  `titleArt`/`tagline` constants in `src/volinit.nim`, then rebuilding the derivation.
- Packaged as a Nix flake (`flake.nix`) using `pkgs.buildNimPackage`. Outputs:
  `packages.default`, `apps.default`, `devShells.default` (provides `nim`).

## Critical workflow constraint
This repo is consumed as a **flake input** by the user's main nix-config (`~/.nix-config`).
Any change pushed here is NOT visible on the system until the main flake's lock is
updated to point at the new commit (e.g. `nix flake update infernal-init` in `~/.nix-config`,
then rebuild). Edits here alone change nothing on the live system.

## How it renders (src/volinit.nim)
- Clears screen (`\x1b[H\x1b[2J`), measures terminal width/height (fallback 80x24).
- Splits the banner art; injects the `titleArt` block + identity lines (USER, @lowcache
  handle, OS from `/etc/os-release` PRETTY_NAME, tagline) into the middle via `splitIdx`.
- Centers everything horizontally/vertically using ANSI-stripped visual width (regex strip
  handles 24-bit TrueColor sequences).
- Colors: `red` (bold), `orange`/`cream`/`yellow` (TrueColor palette pulled from the art).
- Tagline: "Neither Master Nor Slave To Neither God Nor Man."

## Build / run
- Build: `nix build .#default` → `./result/bin/volinit`
- Run ad hoc: `nix run .` (clears screen; needs a real TTY)
- Dev: `nix develop` then `nim c -d:release src/volinit.nim`
- `nim` is NOT on the global PATH; it lives in the flake devShell only.

## Memory
Project memory lives in `./.memory/{state,decisions,mistakes,todo}.md`. Read those before
implementation. This file is project scope; `.memory/` is live status.
