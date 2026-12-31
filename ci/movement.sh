#!/bin/bash
set -euo pipefail
# Real clock: this tests the exact installed package at whatever hour CI runs.
# Do not start at a bedtime boundary; the injected-clock test covers those.
seconds=$(( ($(date -u +%s) + 20700) % 86400 ))
for boundary in 21600 81000; do
  if (( seconds < boundary && boundary - seconds < 25 )); then
    sleep "$((boundary - seconds + 2))"
    seconds=$(( ($(date -u +%s) + 20700) % 86400 ))
  fi
done
export XDG_CONFIG_HOME=$(mktemp -d)
export NO_AT_BRIDGE=1 GDK_BACKEND=x11
mkdir -p "$XDG_CONFIG_HOME/luna-fox"
echo '600 400 1 1 0 0 0 0 0 0 1' > "$XDG_CONFIG_HOME/luna-fox/settings"
./luna-fox &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$XDG_CONFIG_HOME"' EXIT
id=$(timeout 10 xdotool search --sync --onlyvisible --name '^Luna Fox$' | head -1)
if (( seconds >= 81000 || seconds < 21600 )); then
  sleep 2
  eval "$(xdotool getwindowgeometry --shell "$id")"
  start_x=$X; start_y=$Y
  for i in $(seq 1 15); do
    sleep .2
    eval "$(xdotool getwindowgeometry --shell "$id")"
    test "$X,$Y" = "$start_x,$start_y"
  done
  echo "Luna stayed at $X,$Y during real Nepal bedtime"
  exit 0
fi
for i in $(seq 1 80); do
  eval "$(xdotool getwindowgeometry --shell "$id")"
  if (( i == 1 )); then start_x=$X; start_y=$Y; fi
  if (( (X-start_x)**2>400 && (Y-start_y)**2>400 )); then
    echo "Luna moved from $start_x,$start_y to $X,$Y"
    exit 0
  fi
  sleep .2
done
echo 'No two-axis movement observed' >&2
exit 1
