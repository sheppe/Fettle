#!/bin/bash
# After-fix real-pointer capture: long project path (truncated Save to row + tooltip).
set -u
. /home/sheppe/.hermes/cache/scratch/fettle-fix10/desk.sh
T=/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester
OUT=/home/sheppe/projects/fettle/tools/verify/results/phase3-fix10/after/ui
S=/home/sheppe/.hermes/cache/scratch/fettle-fix10
LONG="$S/t16ui-long/f16-long-folder-segment-01-xxxxxxxxxxxxxxxxxxxx/f16-long-folder-segment-02-xxxxxxxxxxxxxxxxxxxx/f16-long-path-tail-MARKER-04"
mkdir -p "$LONG" "$OUT"
cd /home/sheppe/projects/fettle
./target/release/fettle run "$T/mk_scene.json" -o "$LONG" >/dev/null 2>&1 || { echo "scene create failed"; exit 1; }
pgrep -x fettle-app >/dev/null && pkill -x fettle-app && sleep 1
rm -f "$LONG/model.stl"
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET ./target/release/fettle-app --open "$LONG/scene.fettle" > "$T/ui_after_app_long.log" 2>&1 &
APP=$!
sleep 3
WID=$(xdotool search --pid $APP | head -1)
eval "$(xdotool getwindowgeometry --shell "$WID")"
echo "win X=$X Y=$Y W=$WIDTH H=$HEIGHT scene_len=${#LONG}"
xdotool windowactivate --sync $WID
sleep 0.4
xdotool mousemove $((X+203)) $((Y+66)) click 1
sleep 1.5
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.4
import -display :20 -window root "$OUT/long_01_export_dialog_open.png"
tesseract "$OUT/long_01_export_dialog_open.png" "$OUT/long_ocr_dialog" -l deu >/dev/null 2>&1
# Locate the Save to row from OCR TSV (full-screen coords) and hover it for the tooltip.
COORD=$(tesseract "$OUT/long_01_export_dialog_open.png" stdout -l deu tsv 2>/dev/null | awk -F'\t' 'NR>1 && $12 ~ /^(Save|Sau|Sav)/ && $7>380 && $7<930 {print $7, $8, $9, $10; exit}')
echo "save_token=$COORD"
if [ -n "${COORD:-}" ]; then
  set -- $COORD
  HX=$(( $1 + 420 )); HY=$(( $2 + 8 ))
  [ $HX -gt $((X+WIDTH-40)) ] && HX=$((X+WIDTH-300))
  xdotool mousemove $HX $HY
  sleep 1.4
  import -display :20 -window root "$OUT/long_02_row_hover.png"
  tesseract "$OUT/long_02_row_hover.png" "$OUT/long_ocr_hover" -l deu >/dev/null 2>&1
fi
pkill -x fettle-app
sleep 0.8
pgrep -x fettle-app >/dev/null && echo "APP STILL RUNNING" || echo "APP CLOSED"
