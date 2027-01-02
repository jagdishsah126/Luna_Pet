#!/bin/bash
# Run against the extracted package on Xvfb, with an isolated profile.
set -euo pipefail
export XDG_CONFIG_HOME=$(mktemp -d)
export NO_AT_BRIDGE=1 GDK_BACKEND=x11
dir="$XDG_CONFIG_HOME/luna-fox"
mkdir -p "$dir"
echo '400 400 0 0 0 0 0 0 0 0 0' > "$dir/settings"
./luna-fox &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$XDG_CONFIG_HOME"' EXIT
id=$(timeout 12 xdotool search --sync --onlyvisible --name '^Luna Fox$' | head -1)
# Test optional private slots with locally created copies of existing artwork.
cp Pipal.png "$dir/private-alya.png"
cp Tara.png "$dir/private-mahiru.png"
for n in 1 2 3 5 6 0; do
  printf 'सागर & <A>\n02-29\n%s\n\n' "$n" > "$dir/pending"
  mv "$dir/pending" "$dir/profile-v2"
  touch "$dir/chat-$n"
  # The marker is removed BEFORE the journal is written. Wait for the
  # stored count rather than racing the write after marker deletion.
  for i in $(seq 1 80); do
    if [[ ! -e "$dir/chat-$n" && -s "$dir/memory-$n" ]] &&
       [[ "$(awk '{print $6}' "$dir/memory-$n")" == 1 ]]; then break; fi
    kill -0 "$pid"
    sleep .1
  done
  if [[ -e "$dir/chat-$n" ]] || [[ ! -s "$dir/memory-$n" ]] ||
     [[ "$(awk '{print $6}' "$dir/memory-$n")" != 1 ]]; then
    echo "Companion $n did not save its chat count" >&2
    exit 1
  fi
  echo "Companion $n journal confirmed"
  kill -0 "$pid"
done
echo 'Six independent journals after live companion changes'
xdotool mousemove --window "$id" 72 78 click 3
sleep .5
xdotool key Home Return
timeout 10 xdotool search --sync --onlyvisible --name 'Companion lounge'
kill -0 "$pid"
echo 'Packaged companion lounge opened from the pet menu'
