#!/bin/bash
# Builds ocroid-cli and packs it with its models and licences into dist/, for the system it runs on:
#   Windows  ocroid-<ver>-windows-x64-portable.zip    one folder with everything
#   Linux    ocroid-<ver>-linux-x86_64.tar.gz         bin/, share/doc/ocroid/, share/ocroid/ (models/, libonnxruntime.so.1)
#   macOS    ocroid-cli-<ver>-macos-arm64.zip         one folder with everything (Apple silicon)
# The shapes are the ones SwapCraft's fetch-engines scripts unpack. Needs Rust and Python; on Windows run it in Git Bash.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo="${CARGO:-cargo}"
# on Windows python3 may be the Microsoft Store stub
python=python3; "$python" -c '' 2>/dev/null || python=python
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
case "$(uname -s)" in
  Darwin) system=macos target=aarch64-apple-darwin exe=ocroid-cli name="ocroid-cli-$ver-macos-arm64" ;;
  Linux) system=linux target=x86_64-unknown-linux-gnu exe=ocroid-cli name="ocroid-$ver-linux-x86_64" ;;
  *) system=windows target=x86_64-pc-windows-msvc exe=ocroid-cli.exe name="ocroid-$ver-windows-x64-portable" ;;
esac
# no path of the building machine in the program
here="$(pwd)"; home="${CARGO_HOME:-$HOME/.cargo}"
if [ "$system" = windows ]; then here=$(cygpath -w "$here"); home=$(cygpath -w "$home"); fi
export RUSTFLAGS="--remap-path-prefix=$here=ocroid --remap-path-prefix=$home=cargo"
if [ "$system" = linux ]; then
  . tools/linux_runtime.sh
  # where the program looks for libonnxruntime.so.1: beside itself, then where the package keeps it
  RUSTFLAGS="$RUSTFLAGS -C link-arg=-Wl,-rpath,\$ORIGIN:\$ORIGIN/../share/ocroid"
fi
if [ "$system" = macos ]; then
  # the ready-made ONNX Runtime is built for macOS 13.4, and asks at run time which macOS it is on: the function for that
  # is in Apple's compiler library, which rustc does not link
  export MACOSX_DEPLOYMENT_TARGET=13.4
  RUSTFLAGS="$RUSTFLAGS -C link-arg=$(clang -print-resource-dir)/lib/darwin/libclang_rt.osx.a"
fi
"$cargo" build --release --locked -p ocroid-cli --target "$target"

top="dist/$name"
rm -rf "$top"
if [ "$system" = linux ]; then
  bin="$top/bin" doc="$top/share/doc/ocroid" models="$top/share/ocroid/models"
else
  bin="$top" doc="$top" models="$top/models"
fi
mkdir -p "$bin" "$doc" "$models"
cp "target/$target/release/$exe" "$bin/"
cp models/* "$models/"
if [ "$system" = linux ]; then cp -L "$ORT_LIB_LOCATION/libonnxruntime.so.1" "$top/share/ocroid/"; fi
cp LICENSE NOTICE README.md "$doc/"
CARGO="$cargo" "$python" tools/third_party.py "$target" "$doc/THIRD-PARTY-NOTICES.txt"
if [ "$system" = windows ]; then
  # the ready-made ONNX Runtime wants the Visual C++ runtime as DLLs, which a clean PC lacks: Microsoft lets programs
  # carry them in their own folder
  vs=$("/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe" -latest -products '*' -property installationPath | tr -d '\r')
  crt=$(ls -d "$(cygpath -u "$vs")"/VC/Redist/MSVC/*/x64/Microsoft.VC14*.CRT | sort -V | tail -1)
  for f in msvcp140.dll msvcp140_1.dll vcruntime140.dll vcruntime140_1.dll; do cp "$crt/$f" "$bin/"; done
fi

cd dist
if [ "$system" = linux ]; then
  rm -f "$name.tar.gz"; tar czf "$name.tar.gz" --owner=0 --group=0 "$name"
else
  rm -f "$name.zip"
  "$python" -c "
import os, sys, zipfile
name = sys.argv[1]
with zipfile.ZipFile(name + '.zip', 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for d, _, files in sorted(os.walk(name)):
        for f in sorted(files):
            z.write(os.path.join(d, f), os.path.join(d, f).replace(os.sep, '/'))
" "$name"
fi
ls -l "$name".*
