#!/bin/bash
# After-fix real-pointer capture (phase3-fix10) for one scene.
# usage: ui_after_capture.sh <app-bin> <scene.fettle> <outdir> <tag> [do_enter=1]
set -u
. /home/sheppe/.hermes/cache/scratch/fettle-fix10/desk.sh
APP_BIN="$1"; SCENE="$2"; OUT="$3"; TAG="$4"; DO_ENTER="${5:-1}"
T=/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester
mkdir -p "$OUT"
cd /home/sheppe/projects/fettle
pgrep -x fettle-app >/dev/null && pkill -x fettle-app && sleep 1
rm -f "$(dirname "$SCENE")/model.stl"
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET "$APP_BIN" --open "$SCENE" > "$T/ui_after_app_${TAG}.log" 2>&1 &
APP=$!
WID=""
for i in $(seq 1 40); do
  WID=$(xdotool search --pid "$APP" 2>/dev/null | head -1)
  [ -n "${WID:-}" ] && break
  sleep 0.5
done
echo "app=$APP wid=${WID:-none}"
sleep 2.5
eval "$(xdotool getwindowgeometry --shell "$WID")"
echo "X=$X Y=$Y W=$WIDTH H=$HEIGHT"
xdotool windowactivate --sync "$WID" 2>/dev/null || xdotool windowfocus "$WID"
sleep 0.4
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.3
import -display :20 -window root "$OUT/${TAG}_00_scene_open.png"
xdotool mousemove $((X+203)) $((Y+66)) click 1
sleep 1.5
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.4
import -display :20 -window root "$OUT/${TAG}_01_export_dialog_open.png"
tesseract "$OUT/${TAG}_01_export_dialog_open.png" "$OUT/${TAG}_ocr_dialog" -l deu >/dev/null 2>&1
if [ "$DO_ENTER" = "1" ]; then
  xdotool key --clearmodifiers Return
  sleep 1.6
  xdotool mousemove $((X+1200)) $((Y+780))
  sleep 0.3
  import -display :20 -window root "$OUT/${TAG}_02_after_export.png"
  tesseract "$OUT/${TAG}_02_after_export.png" "$OUT/${TAG}_ocr_after_export" -l deu >/dev/null 2>&1
  echo "--- file in project dir? ---"
  ls -la "$(dirname "$SCENE")/"
fi
pkill -x fettle-app
sleep 0.8
pgrep -x fettle-app >/dev/null && echo "APP STILL RUNNING" || echo "APP CLOSED"
