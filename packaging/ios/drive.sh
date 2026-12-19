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
said=0
quiet=0

# A simulator that has only just booted can take minutes to start its first app, so the script
# gets five minutes to say its first line. After that it is given up on once it has said
# nothing for two, which is how a crash or a hang shows from out here.
while :; do
    sleep 1
    lines=$(grep -a -c '^script: ' "$log" 2>/dev/null || true)
    lines=${lines:-0}
    if [ "$lines" -gt "$said" ]; then
        said=$lines
        quiet=0
    else
        quiet=$((quiet + 1))
    fi
    shots=$(grep -a -c '^script: shot ' "$log" 2>/dev/null || true)
    while [ "$seen" -lt "${shots:-0}" ]; do
        seen=$((seen + 1))
        name=$(grep -a '^script: shot ' "$log" | sed -n "${seen}p" | tr -d '\r' | cut -d' ' -f3)
        xcrun simctl io "$udid" screenshot "$out/$(printf "%02d" "$seen")-$name.png" 2>&1 | tail -n 1
    done
    grep -a -q '^script: done' "$log" 2>/dev/null && break
    [ "$said" -eq 0 ] && [ "$quiet" -ge 300 ] && echo "the script never started" && break
    [ "$said" -gt 0 ] && [ "$quiet" -ge 120 ] && echo "the script went quiet" && break
done
xcrun simctl io "$udid" screenshot "$out/99-last.png" >/dev/null 2>&1 || true
# Where every thread of Sonora stands as the script ends, which is what tells a hang from a
# page that is only slow. A simulator's app is a process of this Mac, so `sample` reaches it.
pid=$(pgrep -x sonora | head -n 1)
[ -n "$pid" ] && sample "$pid" 2 -file "$out/sample.txt" >/dev/null 2>&1 || true
echo "took $seen pictures"
grep -a '^script: ' "$log" | tr -d '\r' | tail -n 80
