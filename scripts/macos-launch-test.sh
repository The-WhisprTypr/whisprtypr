#!/bin/bash
# Open a built Whisprtypr.app the way a user would and check that it really starts.
#
#   scripts/macos-launch-test.sh path/to/Whisprtypr.app [--downloaded]
#
# --downloaded marks the app as coming from a browser, which is when macOS checks its signature.
# Exits with 1 when the app does not stay open or shows no window.
set -u
APP="$1"
MODE="${2:-}"
NAME="$(basename "$APP" .app)"
OUT="${LAUNCH_TEST_OUT:-launch-test}"
mkdir -p "$OUT"
HERE="$(cd "$(dirname "$0")" && pwd)"

echo "macOS $(sw_vers -productVersion) on $(uname -m)"
echo "--- signature"
if codesign --verify --deep --strict --verbose=1 "$APP" 2>&1; then
  echo "SIGNATURE: valid"
else
  echo "SIGNATURE: broken or missing"
fi

echo "--- functions that macOS 13 does not have"
# They must be weak. Otherwise the app does not open there at all.
TAPS="$(nm -m "$APP/Contents/MacOS/whisprtypr" 2>/dev/null | grep "undefined.*AudioHardwareCreateProcessTap")"
echo "${TAPS:-not used}"
if [ -n "$TAPS" ] && ! echo "$TAPS" | grep -q weak; then
  echo "MACOS 13: would not open"
  exit 1
fi

if [ "$MODE" = "--downloaded" ]; then
  xattr -r -w com.apple.quarantine "0081;$(printf %x "$(date +%s)");Safari;$(uuidgen)" "$APP"
  echo "--- Gatekeeper ($(spctl --status 2>&1))"
  spctl --assess --type execute --verbose=4 "$APP" 2>&1
fi

REPORTS="$HOME/Library/Logs/DiagnosticReports"
touch "$OUT/started"
echo "--- opening"
# In the background: for a refused app, "open" waits until someone answers the macOS warning.
(open "$APP" 2>&1 || echo "open failed") &
OPENER=$!

ALIVE=no
for _ in $(seq 1 25); do
  sleep 1
  if pgrep -x whisprtypr >/dev/null; then ALIVE=yes; else ALIVE=no; fi
done

echo "RUNNING after 25 s: $ALIVE"
screencapture -x "$OUT/$NAME.png" 2>&1 && echo "--- screen"
WINDOWS="$(swift "$HERE/macos-screen-report.swift" "$OUT/$NAME.png" 2>/dev/null)"
echo "$WINDOWS"

CRASH="$(find "$REPORTS" -newer "$OUT/started" -iname '*whisprtypr*' 2>/dev/null | head -1)"
if [ -n "$CRASH" ]; then
  echo "--- crash report $CRASH"
  cp "$CRASH" "$OUT/"
  python3 - "$CRASH" <<'PY'
import json, sys
report = json.loads(open(sys.argv[1]).read().split("\n", 1)[1])
print(report.get("exception"), report.get("termination"), report.get("asi"))
images = report.get("usedImages", [])
for frame in report["threads"][report.get("faultingThread", 0)]["frames"][:30]:
    image = images[frame["imageIndex"]].get("name", "?")
    print("  ", image, frame.get("symbol", hex(frame["imageOffset"])))
PY
fi

kill "$OPENER" 2>/dev/null
pkill -x open
pkill -x whisprtypr
pkill -x CoreServicesUIAgent
sleep 1

if [ "$ALIVE" = yes ] && echo "$WINDOWS" | grep -qi "^WINDOW .*whisprtypr"; then
  echo "RESULT: the app opens"
else
  echo "RESULT: the app does NOT open"
  exit 1
fi
