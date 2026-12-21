#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PIN="$(cat "$ROOT/vendor/rive-runtime/PINNED_COMMIT")"
SRC="${RIVE_RUNTIME_SRC:-/tmp/rive-runtime}"

if [[ ! -d "$SRC/.git" ]]; then
  git clone https://github.com/rive-app/rive-runtime.git "$SRC"
fi
git -C "$SRC" fetch --depth 1 origin "$PIN"
git -C "$SRC" checkout "$PIN"

cd "$SRC/tests"
../build/build_rive.sh ninja release clean \
  --with_rive_audio=external \
  --with_rive_scripting \
  --with_rive_tools \
  --with_rive_text

echo "Runtime libraries are in $SRC/tests/out/release"
