#!/usr/bin/env bash
# Download the pinned PDFium build (bblanchon/pdfium-binaries) into vendor/pdfium/<platform>/.
#
# Pinned to chromium/8179, the release that pdfium-render 0.9.7 binds with its `pdfium_latest`
# feature. The archive SHA-256 is verified before extraction.
#
# Usage: scripts/fetch-pdfium.sh [platform] [--force]
#   platform: win-x64 | win-arm64 | mac-arm64 | mac-x64 | linux-x64 | linux-arm64
#             (default: detected from `uname`)
set -euo pipefail

TAG="chromium/8179"
platform=""
force=0
for arg in "$@"; do
  case "$arg" in
    --force) force=1 ;;
    *) platform="$arg" ;;
  esac
done

if [ -z "$platform" ]; then
  os="$(uname -s)"; arch="$(uname -m)"
  case "$os-$arch" in
    Darwin-arm64) platform=mac-arm64 ;;
    Darwin-x86_64) platform=mac-x64 ;;
    Linux-x86_64) platform=linux-x64 ;;
    Linux-aarch64|Linux-arm64) platform=linux-arm64 ;;
    MINGW*-x86_64|MSYS*-x86_64|CYGWIN*-x86_64) platform=win-x64 ;;
    *) echo "Cannot detect platform for $os-$arch; pass one explicitly." >&2; exit 1 ;;
  esac
fi

case "$platform" in
  win-x64)     sha=836a77c9053f624839c66010cddea7b675628a36b8831d2330178bb169d241b6; lib=bin/pdfium.dll ;;
  win-arm64)   sha=9c659bf0cd9bdefcbf7ec0e4b1675c2961e0fdfd4ce097b411efd9742832fe06; lib=bin/pdfium.dll ;;
  mac-arm64)   sha=44b7c6f55dd33454d0909728bd0adf6c86a8e141b36f07a6b6f50e228e1dfb46; lib=lib/libpdfium.dylib ;;
  mac-x64)     sha=b29bbfe37efcad5b443fa3556c0485ec96fc1992d5b19d84df49d48fbed1d0d2; lib=lib/libpdfium.dylib ;;
  linux-x64)   sha=b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b; lib=lib/libpdfium.so ;;
  linux-arm64) sha=18bb6d568257b28d14f6c3b8bfb48caf73d4615b319ca4d43b424c2a03431d9f; lib=lib/libpdfium.so ;;
  *) echo "Unknown platform '$platform'" >&2; exit 1 ;;
esac

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dest="$root/vendor/pdfium/$platform"
# Skip only an install of this pinned build; one from an older pin is replaced.
stamp="bblanchon/pdfium-binaries $TAG ($platform)"
if [ -f "$dest/$lib" ] && [ "$(cat "$dest/VERSION.txt" 2>/dev/null)" = "$stamp" ] && [ "$force" -eq 0 ]; then
  echo "PDFium $TAG already present: $dest/$lib"
  exit 0
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
url="https://github.com/bblanchon/pdfium-binaries/releases/download/$TAG/pdfium-$platform.tgz"
echo "Downloading $url"
curl --fail --location --silent --show-error -o "$work/pdfium.tgz" "$url"

if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "$work/pdfium.tgz" | cut -d' ' -f1)"
else
  actual="$(shasum -a 256 "$work/pdfium.tgz" | cut -d' ' -f1)"
fi
if [ "$actual" != "$sha" ]; then
  echo "SHA-256 mismatch for pdfium-$platform.tgz: expected $sha but got $actual" >&2
  exit 1
fi

mkdir -p "$work/extract"
tar -xzf "$work/pdfium.tgz" -C "$work/extract"
rm -rf "$dest"
mkdir -p "$(dirname "$dest")"
mv "$work/extract" "$dest"
echo "$stamp" > "$dest/VERSION.txt"
[ -f "$dest/$lib" ] || { echo "Expected library not found after extraction: $dest/$lib" >&2; exit 1; }
echo "PDFium $TAG installed: $dest/$lib"
