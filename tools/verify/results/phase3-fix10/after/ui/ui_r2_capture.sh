#!/bin/bash
# phase3-fix10 R2 real-pointer capture at code pin 269d5fd (post F10-1 fix).
# Runs the real app on :20 with xdotool + OCR, three flows:
#   A. outside cwd (--open <scratch>/t16ui-r2/scene.fettle): scene-open status fold,
#      Export dialog on open (Save to row), Enter -> visible full-path status.
#   B. outside cwd via real Browse... (native rfd/GTK Save dialog driven with the
#      keyboard): row updates to the browsed folder, Export -> visible full-path status.
#   C. inside cwd (--open <repo>/out/scene.fettle): Export -> visible relative status.
# New filenames (r2_*): earlier 70e4929 evidence (short_*/long_*) is left untouched.
set -u
. /home/sheppe/.hermes/cache/scratch/fettle-fix10/desk.sh
S=/home/sheppe/.hermes/cache/scratch/fettle-fix10
T=$S/tester
R=$T/r2
UI=/home/sheppe/projects/fettle/tools/verify/results/phase3-fix10/after/ui
APP_BIN=/home/sheppe/projects/fettle/target/release/fettle-app
PHASE="${1:-all}"
mkdir -p "$UI" "$R"
cd /home/sheppe/projects/fettle || exit 1
export DISPLAY="${DISPLAY:-:20}"

wait_wid() { # $1 = pid
  local i w=""
  for i in $(seq 1 40); do
    w=$(xdotool search --pid "$1" 2>/dev/null | head -1)
    [ -n "${w:-}" ] && { echo "$w"; return 0; }
    sleep 0.5
  done
  return 1
}

launch() { # $1 = scene path
  pkill -x fettle-app; sleep 0.8
  env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET "$APP_BIN" --open "$1" > "$R/r2_app.log" 2>&1 &
  APP=$!
  WID=$(wait_wid "$APP") || { echo "FAIL: no window"; return 1; }
  sleep 3
  eval "$(xdotool getwindowgeometry --shell "$WID")"
  echo "app=$APP wid=$WID X=$X Y=$Y W=$WIDTH H=$HEIGHT"
  xdotool windowactivate --sync "$WID" 2>/dev/null || xdotool windowfocus "$WID"
  sleep 0.4
  xdotool mousemove $((X+1200)) $((Y+780))
  sleep 0.3
}

shot() { # $1 = out name, $2 = optional OCR tag (deu)
  import -display :20 -window root "$UI/$1"
  if [ -n "${2:-}" ]; then
    tesseract "$UI/$1" "$UI/$2" -l deu >/dev/null 2>&1 || true
  fi
}

close_app() {
  pkill -x fettle-app
  sleep 0.8
  pgrep -x fettle-app >/dev/null && echo "APP STILL RUNNING" || echo "APP CLOSED"
}

rm -f "$S/t16ui-r2/model.stl" "$S/t16ui-r2-browse/model.stl" /home/sheppe/projects/fettle/out/model.stl
rm -rf "$S/t16ui-r2-browse"; mkdir -p "$S/t16ui-r2-browse"

# ---------- A. outside cwd via project dir (no Browse) ----------
if [ "$PHASE" = "all" ] || [ "$PHASE" = "short" ]; then
echo "=== A. outside cwd (project dir) ==="
launch "$S/t16ui-r2/scene.fettle" || exit 1
shot "r2_short_00_scene_open.png" "r2_ocr_short_00_scene_open"
xdotool mousemove $((X+203)) $((Y+66)) click 1
sleep 1.5
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.4
shot "r2_short_01_export_dialog_open.png" "r2_ocr_short_01_dialog"
xdotool key --clearmodifiers Return
sleep 1.8
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.4
shot "r2_short_02_after_export.png" "r2_ocr_short_02_after_export"
echo "--- files in t16ui-r2 ---"
ls -la "$S/t16ui-r2/"
# hover the status bar to capture the full-message tooltip
xdotool mousemove $((X+200)) $((Y+782))
sleep 1.5
shot "r2_short_03_status_hover.png" "r2_ocr_short_03_status_hover"
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.3
close_app
fi

# ---------- B. outside cwd via real Browse… (native GTK Save dialog) ----------
if [ "$PHASE" = "all" ] || [ "$PHASE" = "browse" ]; then
echo "=== B. outside cwd via Browse… ==="
rm -f "$S/t16ui-r2/model.stl"
launch "$S/t16ui-r2/scene.fettle" || exit 1
xdotool mousemove $((X+203)) $((Y+66)) click 1
sleep 1.5
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.4
shot "r2_browse_01_dialog_open.png" "r2_ocr_browse_01_dialog"
BROWSE_DIR="$S/t16ui-r2-browse"
xdotool mousemove $((X+727)) $((Y+316)) click 1
DLG=""
for i in $(seq 1 60); do
  sleep 0.25
  for w in $(xdotool search --onlyvisible --name "Export" 2>/dev/null); do
    [ "$w" = "$WID" ] && continue
    echo "candidate dialog window: $w ($(xdotool getwindowname "$w" 2>/dev/null) $(xdotool getwindowgeometry --shell "$w" 2>/dev/null | tr '\n' ' '))"
    DLG="$w"
    break
  done
  [ -n "$DLG" ] && break
done
echo "native browse dialog wid=${DLG:-none}"
if [ -n "${DLG:-}" ]; then
  sleep 0.8
  shot "r2_browse_02_native_dialog.png" "r2_ocr_browse_02_native_dialog"
  xdotool windowactivate --sync "$DLG" 2>/dev/null || xdotool windowfocus "$DLG"
  sleep 0.5
  xdotool key --clearmodifiers ctrl+a
  sleep 0.2
  xdotool type --delay 25 "$BROWSE_DIR/model.stl"
  sleep 0.8
  shot "r2_browse_03_native_typed.png" "r2_ocr_browse_03_native_typed"
  xdotool key --clearmodifiers Return
  sleep 2.2
  xdotool mousemove $((X+1200)) $((Y+780))
  sleep 0.3
  shot "r2_browse_04_dialog_after_browse.png" "r2_ocr_browse_04_dialog_after_browse"
  # Export: focus the File name field then press Enter
  xdotool mousemove $((X+570)) $((Y+316)) click 1
  sleep 0.5
  xdotool key --clearmodifiers Return
  sleep 1.8
  xdotool mousemove $((X+1200)) $((Y+780))
  sleep 0.4
  shot "r2_browse_05_after_export.png" "r2_ocr_browse_05_after_export"
  echo "--- files in t16ui-r2-browse ---"
  ls -la "$BROWSE_DIR/"
else
  echo "FAIL: native browse dialog did not open"
  shot "r2_browse_02_native_dialog_missing.png" "r2_ocr_browse_02_native_missing"
fi
close_app
fi

# ---------- C. inside cwd (project dir = <repo>/out) ----------
if [ "$PHASE" = "all" ] || [ "$PHASE" = "inside" ]; then
echo "=== C. inside cwd (repo/out) ==="
launch "/home/sheppe/projects/fettle/out/scene.fettle" || exit 1
shot "r2_inside_00_scene_open.png" "r2_ocr_inside_00_scene_open"
xdotool mousemove $((X+203)) $((Y+66)) click 1
sleep 1.5
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.4
shot "r2_inside_01_export_dialog_open.png" "r2_ocr_inside_01_dialog"
xdotool key --clearmodifiers Return
sleep 1.8
xdotool mousemove $((X+1200)) $((Y+780))
sleep 0.4
shot "r2_inside_02_after_export.png" "r2_ocr_inside_02_after_export"
echo "--- files in repo/out ---"
ls -la /home/sheppe/projects/fettle/out/
close_app
fi
echo "=== DONE ($PHASE) ==="
