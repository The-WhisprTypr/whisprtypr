#!/bin/bash
# Gets ONNX Runtime, which runs the speech models, for building Whisprtypr on a Mac.
#
#   eval "$(scripts/setup-macos.sh)"
#
# Puts it into src-tauri/Frameworks and prints the settings that the build needs.
set -euo pipefail
VERSION="1.23.2" # Also named in tauri.conf.json.
case "$(uname -m)" in
  arm64) ARCH=arm64 ;;
  x86_64) ARCH=x86_64 ;;
  *) echo "This Mac has an unknown processor: $(uname -m)" >&2; exit 1 ;;
esac
DIR="$(cd "$(dirname "$0")/.." && pwd)/src-tauri/Frameworks"
LIB="$DIR/onnxruntime-osx-$ARCH-$VERSION/lib"

if [ ! -f "$LIB/libonnxruntime.$VERSION.dylib" ]; then
  echo "Downloading ONNX Runtime $VERSION" >&2
  mkdir -p "$DIR"
  curl -fsSL "https://github.com/microsoft/onnxruntime/releases/download/v$VERSION/onnxruntime-osx-$ARCH-$VERSION.tgz" | tar -xz -C "$DIR"
fi
cp "$LIB/libonnxruntime.$VERSION.dylib" "$DIR/"
ln -sf "libonnxruntime.$VERSION.dylib" "$DIR/libonnxruntime.dylib"

echo "export ORT_LIB_PATH=$LIB"
echo "export ORT_LIB_LOCATION=$LIB"
echo "export ORT_PREFER_DYNAMIC_LINK=1"
echo "export DYLD_LIBRARY_PATH=$LIB"
