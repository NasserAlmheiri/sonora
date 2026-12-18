#!/bin/sh
# Walks Sonora through a few screens in a booted simulator and keeps a screenshot of each.
# usage: drive.sh <udid> <folder>
udid=$1
out=$2
step=0

shot() {
    step=$((step + 1))
    xcrun simctl io "$udid" screenshot "$out/$(printf '%02d' "$step")-$1.png" >/dev/null 2>&1 || true
}

tap() {
    idb ui tap --udid "$udid" "$1" "$2" >/dev/null 2>&1 || echo "tap $1 $2 failed"
    sleep "${3:-3}"
}

sleep 12
shot welcome
# "Continue offline", which stands a fixed distance above the foot of the window.
tap 196 731 6
shot offline
