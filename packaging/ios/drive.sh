#!/bin/sh
# Walks Sonora through the steps of a script in a booted simulator and keeps a screenshot
# wherever the script asks for one.
# usage: drive.sh <udid> <folder> <steps file>
#
# A step is one line: `shot <name>`, `tap <x> <y>`, `double <x> <y>`, `hold <x> <y>`,
# `swipe <x1> <y1> <x2> <y2>`, `drag <x1> <y1> <x2> <y2>`, `type <text>` or `wait <seconds>`.
# Points are in screen points. Lines that start with `#` are left out.
udid=$1
out=$2
steps=$3
count=0

# macOS has no `timeout`, and an input that hangs must not hold the run.
axe_() {
    perl -e 'alarm 30; exec @ARGV' axe "$@" --udid "$udid" 2>&1 | grep -i -E "error|refused|fail" | head -n 2
}

# AXe refuses a plain tap on these runners but sends a swipe, and a swipe of one point is a tap.
tap() {
    axe_ swipe --start-x "$1" --start-y "$2" --end-x "$1" --end-y "$(($2 + 1))" --duration 0.05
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

while read -r verb a b c d; do
    case "$verb" in
    '' | '#'*) continue ;;
    shot)
        count=$((count + 1))
        xcrun simctl io "$udid" screenshot "$out/$(printf '%02d' "$count")-$a.png" >/dev/null 2>&1 || true
        continue
        ;;
    wait) sleep "$a"; continue ;;
    tap) tap "$a" "$b" ;;
    double) tap "$a" "$b"; sleep 0.15; tap "$a" "$b" ;;
    hold) axe_ drag --start-x "$a" --start-y "$b" --end-x "$a" --end-y "$b" --duration 1.2 ;;
    swipe) axe_ swipe --start-x "$a" --start-y "$b" --end-x "$c" --end-y "$d" --duration 0.4 ;;
    drag) axe_ drag --start-x "$a" --start-y "$b" --end-x "$c" --end-y "$d" --duration 1.5 ;;
    type) axe_ type "$a $b $c $d" ;;
    # Anything else AXe can do, with its answer shown, for finding out what a runner accepts.
    raw)
        # shellcheck disable=SC2086
        perl -e 'alarm 30; exec @ARGV' axe $a $b $c $d --udid "$udid" 2>&1 | tail -n 12
        ;;
    *) echo "unknown step: $verb" ;;
    esac
    echo "$verb $a $b $c $d"
    sleep 2
done <"$steps"
