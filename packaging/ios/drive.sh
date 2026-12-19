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
    # macOS has no `timeout`, and a tap that hangs must not hold the run.
    perl -e 'alarm 20; exec @ARGV' axe tap -x "$1" -y "$2" --udid "$udid" 2>&1 | tail -n 3 ||
        echo "tap $1 $2 failed"
    sleep "${3:-3}"
}

# A simulator that has only just booted can take minutes to start its first app, so wait for
# Sonora's first line of output before looking at it.
waited=0
while [ ! -s "$out/console.log" ] && [ "$waited" -lt 420 ]; do
    sleep 5
    waited=$((waited + 5))
done
echo "sonora spoke after ${waited}s"
sleep 15
shot welcome
# "Continue offline", which stands a fixed distance above the foot of the window.
tap 201 755 8
shot offline
