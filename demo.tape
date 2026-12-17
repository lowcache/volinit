# volinit README demo — render with: nix shell nixpkgs#vhs -c vhs demo.tape
# Endpoints really run. The only one reached here is SYSTEM → SYSTEMD (read-only report);
# POWER's confirm is closed with `n`, never toggled to yes.

Output demo.gif
Set Shell bash
Set FontFamily "VictorMono Nerd Font Mono"
Set FontSize 14
Set Width 1400
Set Height 800
Set Padding 20
Set LetterSpacing 0
Set LineHeight 1
Set TypingSpeed 110ms

Hide
# vhs's default bash prompt renders its \[ \] escapes literally here; use a plain one.
Type "PS1='$ '; unset KITTY_WINDOW_ID; export TERM=xterm-256color VOLINIT_GFX=braille; clear" Enter
Show

# ── loader → panel ───────────────────────────────────────────────
# xterm.js has no kitty graphics and volinit's auto-detect is env-only (KITTY_WINDOW_ID leaks in from the
# host kitty and hangs it), so the hidden prelude unsets it and forces braille. Font 14 = finer braille grid.
Type "volinit" Sleep 400ms Enter
Wait+Screen@30s /PRESS ANY KEY/
Sleep 5s
Wait+Screen@5s /100%/
Space
Wait+Screen@10s /ENGAGE/
Sleep 1s

# ── tile tour: NETWORK … TERM, then back to SYSTEM ───────────────
Right Sleep 700ms
Right Sleep 700ms
Right Sleep 700ms
Right Sleep 700ms
Right Sleep 700ms
Right Sleep 1s
Left Sleep 500ms
Left Sleep 500ms
Left Sleep 500ms
Left Sleep 500ms
Left Sleep 1s

# ── SYSTEM: S.M.A.R.T. disk list (dynamic), then the siblings ────
Enter Sleep 1.2s
Enter Sleep 2s
Right Sleep 800ms
Up Sleep 1s
Right Sleep 800ms
Right Sleep 1s
Up Sleep 1.2s

# ── CODE → REPO: fuzzy repo picker ───────────────────────────────
Right Sleep 1s
Enter Sleep 1.2s
Enter Sleep 1.5s
Type "vol" Sleep 1.2s
Down Sleep 600ms
Down Sleep 600ms
Up Sleep 600ms
Tab Sleep 1.5s
Ctrl+U Sleep 600ms
Type "nix" Sleep 1.2s
Ctrl+U Sleep 400ms
Backspace Sleep 1s

# ── CODE → GIT: nested submenu, skill search prompt, ssh keys ────
Right Sleep 800ms
Enter Sleep 1.2s
Enter Sleep 1s
Type "nix flakes" Sleep 1.2s
Ctrl+U Sleep 400ms
Backspace Sleep 800ms
Right Sleep 800ms
Enter Sleep 2s
Up Sleep 800ms
Up Sleep 800ms
Up Sleep 1.2s

# ── AI: agents, then OLLAMA models (dynamic) ─────────────────────
Right Sleep 1s
Enter Sleep 1.2s
Right Sleep 500ms
Right Sleep 500ms
Right Sleep 500ms
Right Sleep 500ms
Right Sleep 500ms
Right Sleep 800ms
Enter Sleep 2s
Right Sleep 700ms
Up Sleep 800ms
Up Sleep 1.2s

# ── POWER: confirm modal, dismissed ──────────────────────────────
Right Sleep 1s
Enter Sleep 1.2s
Enter
Wait+Screen@5s /REBOOT THE MACHINE/
Sleep 2s
Type "n" Sleep 1s
Up Sleep 1.2s

# ── NIX: search + nix-shell prompts ──────────────────────────────
Right Sleep 1s
Enter Sleep 1.2s
Right Sleep 800ms
Enter Sleep 1s
Type "ripgrep" Sleep 1.2s
Ctrl+U Sleep 400ms
Backspace Sleep 800ms
Right Sleep 800ms
Enter Sleep 1s
Type "htop jq" Sleep 1.2s
Ctrl+U Sleep 400ms
Backspace Sleep 800ms
Up Sleep 1.2s

# ── number jumps, ending on a real endpoint ──────────────────────
Type "2" Sleep 1.5s
Type "2"
Wait+Screen@20s /USER +[a-z]/
Sleep 3s
