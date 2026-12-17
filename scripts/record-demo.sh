#!/usr/bin/env bash
# Record the volinit README demo from a REAL kitty window (niri/Wayland), so the
# kitty-graphics renderer looks exactly as it does day to day. vhs can't do this
# (xterm.js has no kitty graphics). Keys are injected via kitty remote control,
# the window is captured with wf-recorder, then encoded to mp4 + gif.
#
#   scripts/record-demo.sh            # record demo.mp4 + demo.gif
#   scripts/record-demo.sh --probe    # open window, grab one grim frame of the
#                                     # computed region to $OUT/probe.png, exit
# Env: OUT (default .), W/H window px (1400x800), GIF_W gif width (800), FPS (25),
#      INTRO_S (5, seconds on the loader), GIF_FPS (10), KITTY_OPTS (extra kitty args; default hides the tab bar, set to "" to keep yours),
#      VOLINIT (binary, default: volinit on PATH; use ./target/release/volinit),
#      SCHEMES (comma list of source:name Noctalia schemes cycled on the dashboard, then the
#      current scheme is restored; "" skips; re-themes the whole desktop live), SCHEME_S (2.5).
set -euo pipefail

if ! command -v wf-recorder >/dev/null || ! command -v jq >/dev/null || ! command -v gifsicle >/dev/null; then
  exec nix shell nixpkgs#wf-recorder nixpkgs#jq nixpkgs#ffmpeg nixpkgs#gifsicle -c "$0" "$@"
fi

OUT=${OUT:-.}; W=${W:-1400}; H=${H:-800}; GIF_W=${GIF_W:-800}; GIF_FPS=${GIF_FPS:-10}; FPS=${FPS:-25}
VOLINIT=${VOLINIT:-volinit}
SOCK="${XDG_RUNTIME_DIR:-/tmp}/volinit-demo.sock"
APPID=volinit-demo
PROBE=0; [[ ${1:-} == --probe ]] && PROBE=1
mkdir -p "$OUT"

SCHEMES=${SCHEMES-community:Gruvbox Hard,community:Everforest,community:Catppuccin Mocha Mauve-Lavender}
ORIG_SCHEME='' SCHEMED=0
[[ -n $SCHEMES ]] && ORIG_SCHEME=$(noctalia msg color-scheme-get)   # "<source> <name>"
# color-scheme-set accepts unknown names silently; require community schemes to be cached.
IFS=, read -ra list <<<"$SCHEMES"
for s in "${list[@]}"; do
  [[ $s != community:* ]] && continue
  f="${XDG_STATE_HOME:-$HOME/.local/state}/noctalia/community-palettes/${s#community:}.json"
  [[ -f ${f// /%20} ]] || { echo "scheme not cached: $s" >&2; exit 1; }
done
scheme() { noctalia msg color-scheme-set "${1%% *}" "${1#* }" >/dev/null; }

KPID='' WPID=''
cleanup() {
  [[ -n $WPID ]] && kill -INT "$WPID" 2>/dev/null && wait "$WPID" 2>/dev/null || true
  [[ -n $KPID ]] && kill "$KPID" 2>/dev/null || true
  ((SCHEMED)) && scheme "$ORIG_SCHEME" || true
  rm -f "$SOCK"
}
trap cleanup EXIT

# ── key helpers (kitty remote control) ────────────────────────────
kc()  { kitten @ --to "unix:$SOCK" "$@"; }
K()   { kc send-key "$1"; sleep "${2:-0.7}"; }            # K right 0.7
T()   { local s=$1 i; for ((i = 0; i < ${#s}; i++)); do kc send-text -- "${s:i:1}"; sleep 0.09; done; sleep "${2:-1}"; }
wait_for() {                                               # wait_for REGEX SECONDS
  local end=$((SECONDS + $2))
  until kc get-text | grep -qE "$1"; do
    ((SECONDS < end)) || { echo "timeout waiting for /$1/" >&2; return 1; }
    sleep 0.2
  done
}
wait_gone() {                                              # wait_gone REGEX SECONDS
  local end=$((SECONDS + $2))
  while kc get-text | grep -qE "$1"; do
    ((SECONDS < end)) || return 1
    sleep 0.2
  done
}

# ── window: kitty, opaque, floating at a fixed size, centred ──────
env PS1='$ ' kitty --class "$APPID" --listen-on "unix:$SOCK" \
  -o allow_remote_control=socket-only -o confirm_os_window_close=0 \
  -o background_opacity=1 -o remember_window_size=no ${KITTY_OPTS--o tab_bar_style=hidden} \
  bash --norc --noprofile &
KPID=$!

ID=
for _ in $(seq 100); do
  ID=$(niri msg -j windows | jq -r --arg a "$APPID" '[.[] | select(.app_id==$a)][0].id // empty')
  [[ -n $ID ]] && break; sleep 0.1
done
[[ -n $ID ]] || { echo "kitty window never appeared" >&2; exit 1; }

niri msg action focus-window --id "$ID"
niri msg action move-window-to-floating --id "$ID"
niri msg action set-window-width --id "$ID" "$W"
niri msg action set-window-height --id "$ID" "$H"
niri msg action center-window --id "$ID"
sleep 0.8

# Region in logical output coordinates: output origin + tile position in workspace view.
OUTJ=$(niri msg -j focused-output)
read -r OX OY < <(jq -r '.logical | "\(.x) \(.y)"' <<<"$OUTJ")
OUTNAME=$(jq -r '.name' <<<"$OUTJ")
read -r TX TY SW SH < <(niri msg -j windows | jq -r --argjson id "$ID" \
  '.[] | select(.id==$id) | .layout | "\(.tile_pos_in_workspace_view[0] + .window_offset_in_tile[0]) \(.tile_pos_in_workspace_view[1] + .window_offset_in_tile[1]) \(.window_size[0]) \(.window_size[1])"')
GEOM="$(printf '%.0f,%.0f %dx%d' "$((OX + ${TX%.*}))" "$((OY + ${TY%.*}))" "$SW" "$SH")"
echo "window $ID on $OUTNAME, region: $GEOM"

if ((PROBE)); then
  grim -o "$OUTNAME" -g "$GEOM" "$OUT/probe.png" 2>/dev/null || grim -g "$GEOM" "$OUT/probe.png"
  echo "wrote $OUT/probe.png"; exit 0
fi

kc send-text -- $'clear\r'; sleep 0.5

# ── record ────────────────────────────────────────────────────────
wf-recorder -o "$OUTNAME" -g "$GEOM" -r "$FPS" -c libx264 -p crf=16 -p preset=fast \
  -f "$OUT/demo.raw.mp4" >/dev/null 2>&1 &
WPID=$!
sleep 1

T "$VOLINIT" 0.4; kc send-key enter
wait_for 'PRESS ANY KEY' 60
# loader is a one-shot reveal ending when the tagline finishes typing; hold on it
sleep "${INTRO_S:-5}"; wait_for 'A D M I N' 5
K space 0.3
wait_for 'ENGAGE' 15
sleep 1

# tile tour: NETWORK … TERM, then back to SYSTEM
for _ in 1 2 3 4 5 6; do K right 0.7; done; sleep 0.3
for _ in 1 2 3 4 5; do K left 0.5; done; sleep 0.5

# live Noctalia schemes: volinit re-reads the kitty theme each second
if [[ -n $SCHEMES ]]; then
  SCHEMED=1
  for s in "${list[@]}"; do scheme "${s/:/ }"; sleep "${SCHEME_S:-2.5}"; done
  scheme "$ORIG_SCHEME"; SCHEMED=0; sleep "${SCHEME_S:-2.5}"
fi

# SYSTEM: S.M.A.R.T. list, then siblings
K enter 1.2; K enter 2; K right 0.8; K up 1; K right 0.8; K right 1; K up 1.2

# CODE -> REPO: fuzzy picker
K right 1; K enter 1.2; K enter 1.5
T vol 1.2; K down 0.6; K down 0.6; K up 0.6; K tab 1.5
K ctrl+u 0.6; T nix 1.2; K ctrl+u 0.4; K backspace 1

# CODE -> GIT: submenu, skill search, ssh keys
K right 0.8; K enter 1.2; K enter 1
T "nix flakes" 1.2; K ctrl+u 0.4; K backspace 0.8
K right 0.8; K enter 2; K up 0.8; K up 0.8; K up 1.2

# AI: agents, then OLLAMA models
K right 1; K enter 1.2
for _ in 1 2 3 4 5; do K right 0.5; done
K right 0.8; K enter 2; K right 0.7; K up 0.8; K up 1.2

# POWER: confirm modal, dismissed (never confirmed)
K right 1; K enter 1.2; K enter 0.3
wait_for 'REBOOT THE MACHINE' 5 || { kc send-key escape; echo "POWER modal not where expected; aborted" >&2; exit 1; }
sleep 1.7; T n 0.3
wait_gone 'REBOOT THE MACHINE' 3 || { kc send-key escape; echo "POWER modal did not close; aborted" >&2; exit 1; }
sleep 0.7; K up 1.2

# NIX: search + nix-shell prompts
K right 1; K enter 1.2; K right 0.8; K enter 1
T ripgrep 1.2; K ctrl+u 0.4; K backspace 0.8
K right 0.8; K enter 1
T "htop jq" 1.2; K ctrl+u 0.4; K backspace 0.8; K up 1.2

# number jumps, ending on a real (read-only) endpoint
T 2 1.5; T 2 0
wait_for 'USER +[a-z]' 20; sleep 3

kill -INT "$WPID"; wait "$WPID" 2>/dev/null || true; WPID=

# ── encode ────────────────────────────────────────────────────────
# wf-recorder only emits frames on damage, so the static final report has ~1 frame; hold it.
HOLD="tpad=stop_mode=clone:stop_duration=${HOLD_S:-4}"
ffmpeg -y -loglevel error -i "$OUT/demo.raw.mp4" -vf "$HOLD" -c:v libx264 -crf 18 -pix_fmt yuv420p "$OUT/demo.mp4"
ffmpeg -y -loglevel error -i "$OUT/demo.raw.mp4" \
  -vf "$HOLD,fps=$GIF_FPS,scale=$GIF_W:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle" \
  "$OUT/demo.gif"
# ~6 MB instead of ~13; a full-size 80s gif also overflows kitty icat's image memory.
gifsicle -O3 --lossy=30 "$OUT/demo.gif" -o "$OUT/demo.gif"
rm -f "$OUT/demo.raw.mp4"
ls -lh "$OUT/demo.mp4" "$OUT/demo.gif"
