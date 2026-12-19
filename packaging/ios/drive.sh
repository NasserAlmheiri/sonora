#!/bin/sh
# Keeps a screenshot of Sonora in a booted simulator wherever its touch script asks for one.
# usage: drive.sh <udid> <folder>
#
# The script itself runs inside Sonora, which is built with `touch-script` and started with
# `GPUI_TOUCH_SCRIPT` naming `steps.txt`. Its steps are listed in the gpui fork, in
# `gpui_platform_ios/src/ios/script.rs`. Each `shot <name>` there prints a line here.
udid=$1
out=$2
log=$out/console.log
seen=0
waited=0

# A simulator that has only just booted can take minutes to start its first app, and the
# script can run for a long while, so wait for it to say it is done.
while [ "$waited" -lt 1500 ]; do
    sleep 0.5
    waited=$((waited + 1))
    lines=$(grep -c '^script: shot ' "$log" 2>/dev/null || true)
    while [ "$seen" -lt "${lines:-0}" ]; do
        seen=$((seen + 1))
        name=$(grep '^script: shot ' "$log" | sed -n "${seen}p" | tr -d '\r' | cut -d' ' -f3)
        xcrun simctl io "$udid" screenshot "$out/$(printf '%02d' "$seen")-$name.png" >/dev/null 2>&1 || true
    done
    grep -q '^script: done' "$log" 2>/dev/null && break
done
echo "took $seen pictures in $((waited / 2))s"
grep '^script: ' "$log" | tr -d '\r' | tail -n 80
