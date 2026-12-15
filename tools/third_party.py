"""Writes THIRD-PARTY-NOTICES.txt: the licence texts of every Rust library built into ocroid-cli, and ONNX Runtime's.

    python tools/third_party.py <target triple> <output file>
"""
import json
import os
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
target, out = sys.argv[1], Path(sys.argv[2])
cargo = os.environ.get("CARGO", "cargo")
meta = json.loads(subprocess.run([cargo, "metadata", "--format-version", "1", "--locked", "--filter-platform", target],
                                 cwd=root, check=True, capture_output=True, stdin=subprocess.DEVNULL).stdout)
names = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE")
parts = ["Third-party software in OCRoid", "=" * 30, ""]
for p in sorted(meta["packages"], key=lambda p: (p["name"], p["version"])):
    if p["source"] is None:
        continue  # ours
    folder = Path(p["manifest_path"]).parent
    texts = sorted(f for f in folder.iterdir() if f.is_file() and f.name.upper().startswith(names))
    parts += ["-" * 100, f"{p['name']} {p['version']}", f"Licence: {p['license'] or 'see below'}", p["repository"] or "", ""]
    if not texts:
        who = ", ".join(p["authors"]) or "see the repository"
        parts += [f"(the package carries no licence file; authors: {who})", ""]
    for f in texts:
        parts += [f"[{f.name}]", f.read_text(encoding="utf-8", errors="replace").strip(), ""]
for f in ("LICENSE", "ThirdPartyNotices.txt"):
    parts += ["-" * 100, f"ONNX Runtime 1.31.0: {f}", "https://github.com/microsoft/onnxruntime", "",
              (root / "licenses/onnxruntime" / f).read_text(encoding="utf-8", errors="replace").strip(), ""]
out.write_text("\n".join(parts), encoding="utf-8", newline="\n")
print(f"{out}: {out.stat().st_size} bytes, {len(meta['packages'])} packages")
