#!/bin/bash
# Baseline real-pointer capture for phase3-fix10 at 98df73d (pinned app build).
set -u
. /home/sheppe/.hermes/cache/scratch/fettle-fix10/desk.sh
T=/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester
OUT=/home/sheppe/projects/fettle/tools/verify/results/phase3-fix10/baseline/ui
mkdir -p "$OUT" "$T/pin/bin"
cp -f "$T/pin/fettle-app-baseline-98df73d" "$T/pin/bin/fettle-app"
cd /home/sheppe/projects/fettle
pgrep -x fettle-app >/dev/null && pkill -x fettle-app && sleep 1
rm -f "$T/baseline/model.stl"
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET "$T/pin/bin/fettle-app" --open "$T/baseline/scene.fettle" > "$T/ui_baseline_app.log" 2>&1 &
APP=$!
WID=""
for i in $(seq 1 40); do
  WID=$(xdotool search --pid "$APP" 2>/dev/null | head -1)
  [ -n "${WID:-}" ] && break
  sleep 0.5
done
echo "app=$APP wid=${WID:-none}"
sleep 2
eval "$(xdotool getwindowgeometry --shell "$WID")"
echo "X=$X Y=$Y W=$WIDTH H=$HEIGHT"
xdotool windowactivate --sync "$WID" 2>/dev/null || xdotool windowfocus "$WID"
sleep 0.4
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.3
import -display :20 -window root "$OUT/00_scene_open.png"
# Click the toolbar Export button (window-relative 203,66; verified opens Export dialog)
xdotool mousemove $((X+203)) $((Y+66)) click 1
sleep 1.5
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.4
import -display :20 -window root "$OUT/01_export_dialog_open.png"
# File name is autofocused -> Enter submits the export to project_dir (= baseline scratch dir, outside cwd)
xdotool key --clearmodifiers Return
sleep 1.6
import -display :20 -window root "$OUT/02_after_export.png"
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.3
import -display :20 -window root "$OUT/02b_after_export_no_hover.png"
for f in 01_export_dialog_open 02_after_export; do
  tesseract "$OUT/$f.png" "$OUT/ocr_$f" -l deu >/dev/null 2>&1
done
/usr/bin/python3 "$T/atspi_dump.py" fettle 600 > "$OUT/a11y_attempt.txt" 2>&1
echo "--- files ---"
ls -la "$OUT"
echo "--- project dir after export ---"
ls -la "$T/baseline/"
pkill -x fettle-app
sleep 1
pgrep -x fettle-app >/dev/null && echo "APP STILL RUNNING" || echo "APP CLOSED"
