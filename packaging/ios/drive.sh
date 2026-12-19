#!/bin/sh
# Takes the pictures Sonora's touch script asks for while it runs in a booted simulator.
# usage: drive.sh <udid> <folder>
#
# The script itself runs inside Sonora, which is built with `touch-script` and started with
# `GPUI_TOUCH_SCRIPT` naming `steps.txt` and `GPUI_TOUCH_SHOTS` naming the folder. Its steps
# are listed in the gpui fork, in `gpui_platform_ios/src/ios/script.rs`. For each picture it
# leaves `<name>.want` in the folder and waits for `<name>.png`, so a picture is of the step
# that asked for it. What Sonora prints arrives here late and in bursts, so nothing is timed
# by it.
udid=$1
out=$2
taken=0
quiet=0
started=0

# A simulator that has only just booted can take minutes to start its first app, so the script
# gets five minutes to ask for its first picture. After that it is given up on once it has
# asked for nothing for three, which is how a crash or a hang shows from out here.
while [ ! -e "$out/done" ]; do
    sleep 0.2
    quiet=$((quiet + 1))
    for want in "$out"/*.want; do
        [ -e "$want" ] || continue
        picture=${want%.want}.png
        xcrun simctl io "$udid" screenshot "$picture.part" --type=png >/dev/null 2>&1 &&
            mv "$picture.part" "$picture"
        rm -f "$want"
        taken=$((taken + 1))
        started=1
        quiet=0
    done
    [ "$started" -eq 0 ] && [ "$quiet" -ge 1500 ] && echo "the script never started" && break
    [ "$started" -eq 1 ] && [ "$quiet" -ge 900 ] && echo "the script went quiet" && break
done
xcrun simctl io "$udid" screenshot "$out/99-last.png" >/dev/null 2>&1 || true
# Where every thread of Sonora stands as the script ends, which is what tells a hang from a
# page that is only slow. A simulator's app is a process of this Mac, so `sample` reaches it.
pid=$(pgrep -x sonora | head -n 1)
[ -n "$pid" ] && sample "$pid" 2 -file "$out/sample.txt" >/dev/null 2>&1 || true
echo "took $taken pictures"
grep -a '^script: ' "$out/console.log" | tr -d '\r' | tail -n 120
