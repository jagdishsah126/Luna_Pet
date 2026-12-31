#!/bin/bash
set -euo pipefail
export XDG_CONFIG_HOME=$(mktemp -d)
export NO_AT_BRIDGE=1 GDK_BACKEND=x11
mkdir -p "$XDG_CONFIG_HOME/luna-fox"
echo '600 400 1 1 0 0 0 0 0 0 1' > "$XDG_CONFIG_HOME/luna-fox/settings"
./luna-fox &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
id=$(timeout 10 xdotool search --sync --onlyvisible --name '^Luna Fox$' | head -1)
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
