#!/bin/bash
set -euo pipefail
# Run only against the separate `--cfg luna_test_clock` executable.
export XDG_CONFIG_HOME=$(mktemp -d)
export NO_AT_BRIDGE=1 GDK_BACKEND=x11
export LUNA_TEST_NPT_FILE="$XDG_CONFIG_HOME/npt"
mkdir -p "$XDG_CONFIG_HOME/luna-fox"
settings="$XDG_CONFIG_HOME/luna-fox/settings"
printf '%s\n' '600 400 1 1 0 0 0 0 0 0 1' > "$settings"
clock() {
  printf '%s\n' "$1" > "$LUNA_TEST_NPT_FILE.tmp"
  mv "$LUNA_TEST_NPT_FILE.tmp" "$LUNA_TEST_NPT_FILE"
}
clock 80940 # 22:29
./luna-fox &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$XDG_CONFIG_HOME"' EXIT
id=$(timeout 10 xdotool search --sync --onlyvisible --name '^Luna Fox$' | head -1)
geometry() { eval "$(xdotool getwindowgeometry --shell "$id")"; }
moves() {
  geometry; local x0=$X y0=$Y
  for i in $(seq 1 100); do
    sleep .2
    geometry
    if (( (X-x0)**2 > 400 && (Y-y0)**2 > 400 )); then
      echo "$1: moved from $x0,$y0 to $X,$Y"
      return
    fi
  done
  echo "$1: expected two-axis motion" >&2
  exit 1
}
rests() {
  # Let any action already started finish; verify position does not change.
  sleep 4
  geometry; local x0=$X y0=$Y
  for i in $(seq 1 20); do
    sleep .2
    geometry
    if [[ "$X,$Y" != "$x0,$y0" ]]; then
      echo "$1: unexpectedly moved from $x0,$y0 to $X,$Y" >&2
      exit 1
    fi
  done
  echo "$1: rested at $X,$Y"
}
moves 22:29
clock 81000
rests 22:30
clock $((86400+21540))
rests 05:59
clock $((86400+21600))
moves 06:00
test "$(awk '{print $3}' "$settings")" = 1
echo 'Saved exploration preference remained enabled'
