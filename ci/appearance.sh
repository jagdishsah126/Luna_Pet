#!/bin/bash
# Exercise size and speed via the packaged GTK menu and a real restart.
set -euo pipefail
export XDG_CONFIG_HOME=$(mktemp -d)
export NO_AT_BRIDGE=1 GDK_BACKEND=x11
dir="$XDG_CONFIG_HOME/luna-fox"
mkdir -p "$dir"
settings="$dir/settings"
printf '%s\n' '600 400 0 0 0 0 0 0 0 0 0 0 0 0 100' > "$settings"
pid=
trap '[[ -z "$pid" ]] || kill "$pid" 2>/dev/null || true; rm -rf "$XDG_CONFIG_HOME"' EXIT

launch() {
  ./luna-fox &
  pid=$!
  id=$(timeout 12 xdotool search --sync --onlyvisible --name '^Luna Fox$' | head -1)
}
geometry() { eval "$(xdotool getwindowgeometry --shell "$id")"; }
expect_size() {
  local w=$1 h=$2
  for i in $(seq 1 60); do
    geometry
    if [[ "$WIDTH,$HEIGHT" == "$w,$h" ]]; then return; fi
    sleep .1
  done
  echo "Expected ${w}x${h}, got ${WIDTH}x${HEIGHT}" >&2
  exit 1
}
menu() {
  geometry
  xdotool mousemove --window "$id" "$((WIDTH/2))" "$((HEIGHT/2))" click 3
  sleep .3
}
launch
expect_size 144 156
echo "Initial window: ${WIDTH}x${HEIGHT}"
# Menu order: Companion lounge, Size, Movement speed, Appearance, ...
menu
xdotool key --delay 140 Home Down Right End Return
expect_size 288 312
test "$(awk '{print $12}' "$settings")" = 6
echo "Enlarged window: ${WIDTH}x${HEIGHT}"
menu
xdotool key --delay 140 Home Down Down Right Home Return
for i in $(seq 1 30); do
  [[ "$(awk '{print $15}' "$settings")" == 50 ]] && break
  sleep .1
done
test "$(awk '{print $15}' "$settings")" = 50
echo "Saved speed 50%"
menu
xdotool key --delay 140 Home Down Right Home Return
expect_size 86 94
test "$(awk '{print $12}' "$settings")" = 2
echo "Reduced window: ${WIDTH}x${HEIGHT}"
kill "$pid"
wait "$pid" || true
pid=
launch
expect_size 86 94
test "$(awk '{print $15}' "$settings")" = 50
echo "Size changed from 100% to 200% to 60%; speed and size persisted."
