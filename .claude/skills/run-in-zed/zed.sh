#!/usr/bin/env bash
# Drive one Zed window on Hyprland: open it, send it keys, screenshot it.
# The window's address is kept in $ZED_STATE so later calls reach the same window.
#
#   zed.sh open PATH [FILE...]   open PATH in a new Zed window, remember it
#   zed.sh keys ARGS...          focus that window, then run wtype ARGS
#   zed.sh type TEXT             focus that window, then type TEXT
#   zed.sh shot OUT.png          screenshot that window to OUT.png
#   zed.sh close                 close that window
set -euo pipefail

state=${ZED_STATE:-${TMPDIR:-/tmp}/zed-drive-window}

windows() {
  hyprctl clients -j | python3 -c '
import json, sys
for c in json.load(sys.stdin):
    if "zed" in c["class"].lower():
        print(c["address"])'
}

geometry() {
  hyprctl clients -j | python3 -c '
import json, sys
for c in json.load(sys.stdin):
    if c["address"] == sys.argv[1]:
        print("%d,%d %dx%d" % (*c["at"], *c["size"]))' "$1"
}

# Hyprland with a Lua config takes hl.dsp.* calls; older ones take the legacy form.
dispatch() { # dispatch LUA LEGACY...
  local lua=$1; shift
  [ "$(hyprctl dispatch "$lua" 2>/dev/null)" = ok ] || [ "$(hyprctl dispatch "$@")" = ok ]
}

window() {
  [ -s "$state" ] || { echo "no window: run zed.sh open first" >&2; exit 1; }
  cat "$state"
}

focus() {
  local w; w=$(window)
  dispatch "hl.dsp.focus({ window = \"address:$w\" })" focuswindow "address:$w" || true
  # Focus alone leaves a floating window under others, and the screenshot would show them.
  dispatch "hl.dsp.window.bring_to_top()" bringactivetotop || true
  sleep 0.3
  # Never send keys to a window that is not ours.
  [[ $(hyprctl activewindow -j) == *"\"$w\""* ]] || { echo "window $w did not take focus" >&2; exit 1; }
}

case ${1:-} in
  open)
    shift
    before=$(windows)
    zeditor -n "$@"
    for _ in $(seq 40); do
      sleep 0.5
      new=$(comm -13 <(sort <<<"$before") <(windows | sort) | head -1)
      [ -n "$new" ] && break
    done
    [ -n "${new:-}" ] || { echo "no new Zed window appeared" >&2; exit 1; }
    echo "$new" >"$state"
    echo "$new $(geometry "$new")"
    ;;
  keys) shift; focus; wtype "$@" ;;
  type) shift; focus; wtype "$*" ;;
  shot)
    w=$(window); g=$(geometry "$w")
    [ -n "$g" ] || { echo "window $w is gone" >&2; exit 1; }
    grim -g "$g" "$2"
    ;;
  close) w=$(window); dispatch "hl.dsp.window.close({ window = \"address:$w\" })" closewindow "address:$w"; rm -f "$state" ;;
  *) sed -n '2,10p' "$0"; exit 2 ;;
esac
