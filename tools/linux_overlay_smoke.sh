#!/usr/bin/env bash
set -euo pipefail
app="$1"
output="$2"
mkdir -p "$output"
export NEXORA_DATA_DIR="$output/profile"
export NEXORA_UI_TRACE=1
export NEXORA_UI_SIZE=360x480
app_pid=""
wm_pid=""
cleanup() {
  if [[ -n "$app_pid" ]]; then
    kill -TERM "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
  fi
  if [[ -n "$wm_pid" ]]; then
    kill -TERM "$wm_pid" 2>/dev/null || true
    wait "$wm_pid" 2>/dev/null || true
  fi
}
failure() {
  result=$?
  printf 'Linux overlay smoke failed at line %s with status %s\n' "${BASH_LINENO[0]}" "$result" >&2
  if [[ -f "$output/app.log" ]]; then
    cat "$output/app.log" >&2
  fi
  printf 'Nexora process pid=%s\n' "$app_pid" >&2
  xwininfo -root -tree >&2 || true
  for candidate in $(xdotool search --onlyvisible --name '.*' 2>/dev/null || true); do
    printf 'Visible window %s pid=%s name=' "$candidate" "$(xdotool getwindowpid "$candidate" 2>/dev/null || true)" >&2
    xdotool getwindowname "$candidate" 2>/dev/null >&2 || true
    xdotool getwindowgeometry --shell "$candidate" 2>/dev/null >&2 || true
    xprop -id "$candidate" WM_NAME WM_CLASS _NET_WM_PID 2>/dev/null >&2 || true
  done
  scrot -o "$output/failure.png" 2>/dev/null || true
  exit "$result"
}
trap failure ERR
trap cleanup EXIT
openbox >"$output/openbox.log" 2>&1 &
wm_pid=$!
sleep 1
"$app" --incognito --new-window >"$output/app.log" 2>&1 &
app_pid=$!
for _ in $(seq 1 240); do
  if grep -q '^ui draw ' "$output/app.log" 2>/dev/null; then
    break
  fi
  sleep 0.5
done
grep -q '^ui draw ' "$output/app.log"
visible_windows() {
  xdotool search --onlyvisible --name '.*' 2>/dev/null | sort || true
}
app_windows() {
  for candidate in $(visible_windows); do
    candidate_pid="$(xdotool getwindowpid "$candidate" 2>/dev/null || true)"
    if [[ "$candidate_pid" == "$app_pid" ]]; then
      printf 'Matched Nexora window id=%s pid=%s\n' "$candidate" "$candidate_pid" >&2
      printf '%s\n' "$candidate"
    fi
  done | sort
}
find_overlay() {
  for candidate in $(xdotool search --onlyvisible --name '^Nexora panel$' 2>/dev/null || true); do
    candidate_pid="$(xdotool getwindowpid "$candidate" 2>/dev/null || true)"
    [[ "$candidate_pid" == "$app_pid" ]] || continue
    geometry="$(xdotool getwindowgeometry --shell "$candidate" 2>/dev/null || true)"
    width="$(printf '%s\n' "$geometry" | awk -F= '$1 == "WIDTH" {print $2}')"
    height="$(printf '%s\n' "$geometry" | awk -F= '$1 == "HEIGHT" {print $2}')"
    if [[ "$width" == "360" && "$height" == "480" ]]; then
      printf '%s\n' "$candidate"
      return
    fi
  done
}
window=""
for _ in $(seq 1 240); do
  window="$(app_windows | head -n 1)"
  [[ -n "$window" ]] && break
  sleep 0.5
done
test -n "$window"
scrot -o "$output/window-found.png"
xdotool windowmove --sync "$window" 0 0
xdotool windowraise "$window"
xdotool windowactivate --sync "$window"
xdotool windowfocus --sync "$window"
printf 'X11 input focus: ' >&2
xdotool getwindowfocus >&2
sleep 0.5
before_overlay="$(visible_windows)"
xdotool mousemove --sync --window "$window" 340 62
printf 'X11 pointer location: ' >&2
xdotool getmouselocation --shell >&2
xdotool click --clearmodifiers 1
sleep 1
scrot -o "$output/menu-attempt.png"
printf 'Visible windows before menu click:\n%s\n' "$before_overlay" >&2
printf 'X11 tree after menu click:\n' >&2
xwininfo -root -tree >&2 || true
overlay="$(find_overlay)"
if [[ -z "$overlay" ]]; then
  xdotool key alt+f
  sleep 1
  scrot -o "$output/menu-shortcut-attempt.png"
  printf 'X11 tree after menu shortcut:\n' >&2
  xwininfo -root -tree >&2 || true
  overlay="$(find_overlay)"
  if [[ -n "$overlay" ]]; then
    printf 'Menu opened by keyboard shortcut but not pointer click.\n' >&2
  fi
fi
if [[ -z "$overlay" ]]; then
  xdotool click --window "$window" --clearmodifiers 1
  xdotool key --window "$window" alt+f
  sleep 1
  scrot -o "$output/menu-x11-injected-attempt.png"
  printf 'X11 tree after direct window events:\n' >&2
  xwininfo -root -tree >&2 || true
  overlay="$(find_overlay)"
fi
test -n "$overlay"
scrot -o "$output/menu-open.png"
xdotool mousemove --sync --window "$overlay" 280 420
xdotool click --repeat 5 --delay 80 5
sleep 0.5
scrot -o "$output/menu-scrolled.png"
xdotool key Escape
for _ in $(seq 1 30); do
  if [[ -z "$(visible_windows | grep -Fx "$overlay" || true)" ]]; then
    break
  fi
  sleep 0.1
done
if [[ -n "$(visible_windows | grep -Fx "$overlay" || true)" ]]; then
  exit 1
fi
scrot -o "$output/menu-escape.png"
xdotool mousemove --sync --window "$window" 340 62
xdotool click --clearmodifiers --window "$window" 1
for _ in $(seq 1 30); do
  overlay="$(find_overlay)"
  [[ -n "$overlay" ]] && break
  sleep 0.1
done
test -n "$overlay"
xdotool mousemove --sync --window "$window" 2 420
xdotool click --clearmodifiers 1
for _ in $(seq 1 30); do
  if [[ -z "$(visible_windows | grep -Fx "$overlay" || true)" ]]; then
    break
  fi
  sleep 0.1
done
if [[ -n "$(visible_windows | grep -Fx "$overlay" || true)" ]]; then
  exit 1
fi
scrot -o "$output/menu-outside-click.png"
