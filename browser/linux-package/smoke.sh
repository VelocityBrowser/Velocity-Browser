#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist/linux-smoke
root="$(mktemp -d)"
export XDG_DATA_HOME="$root/data" XDG_CACHE_HOME="$root/cache" XDG_CONFIG_HOME="$root/config"
mkdir -p "$root/www" "$XDG_DATA_HOME" "$XDG_CACHE_HOME" "$XDG_CONFIG_HOME"
app_pid= server_pid= wm_pid=
cleanup() {
  local code=$?
  if [[ -n "$app_pid" ]]; then kill "$app_pid" 2>/dev/null || true; fi
  if [[ -n "$server_pid" ]]; then kill "$server_pid" 2>/dev/null || true; fi
  if [[ -n "$wm_pid" ]]; then kill "$wm_pid" 2>/dev/null || true; fi
  if [[ "$code" != 0 ]]; then cat dist/linux-smoke/app.log 2>/dev/null || true; cat "$XDG_DATA_HOME/velocity-browser/startup.log" 2>/dev/null || true; fi
  if [[ -d "$XDG_DATA_HOME/velocity-browser" ]]; then
    cp "$XDG_DATA_HOME/velocity-browser/"{startup.log,state.json} dist/linux-smoke/ 2>/dev/null || true
  fi
  rm -rf "$root"
  exit "$code"
}
trap cleanup EXIT
printf '%s\n' '<!doctype html><title>Velocity Linux Smoke</title><h1>Linux navigation works</h1><a href="/next.html">Next page</a>' > "$root/www/index.html"
printf '%s\n' '<!doctype html><title>Velocity Linux Second Page</title><h1>Second page</h1>' > "$root/www/next.html"
python3 -m http.server 18765 --bind 127.0.0.1 --directory "$root/www" >dist/linux-smoke/server.log 2>&1 &
server_pid=$!
openbox >dist/linux-smoke/window-manager.log 2>&1 &
wm_pid=$!
for i in $(seq 1 20); do if curl -fsS http://127.0.0.1:18765/ >/dev/null; then break; fi; sleep .25; done
target/release/velocity-browser http://127.0.0.1:18765/ >dist/linux-smoke/app.log 2>&1 &
app_pid=$!
profile="$XDG_DATA_HOME/velocity-browser"
for i in $(seq 1 60); do
  kill -0 "$app_pid"
  if grep -q 'Initial interface rendered; window shown' "$profile/startup.log" 2>/dev/null && grep -q 'Velocity Linux Smoke' "$profile/state.json" 2>/dev/null; then break; fi
  sleep 1
done
grep -q 'Initial interface rendered; window shown' "$profile/startup.log"
grep -q 'Velocity Linux Smoke' "$profile/state.json"
import -window root dist/linux-smoke/desktop.png
# Validate a second instance cannot write into the same active profile.
target/release/velocity-browser >dist/linux-smoke/second-instance.log 2>&1
grep -q 'profile could not be locked' dist/linux-smoke/second-instance.log
kill -0 "$app_pid"
# Close normally so the application's own session-save path runs.
window="$(xdotool search --onlyvisible --name '^Velocity Browser$' | head -1)"
xdotool windowactivate --sync "$window" key alt+F4
for i in $(seq 1 20); do if ! kill -0 "$app_pid" 2>/dev/null; then break; fi; sleep .25; done
if kill -0 "$app_pid" 2>/dev/null; then echo "Velocity did not close normally"; exit 1; fi
wait "$app_pid"
app_pid=
