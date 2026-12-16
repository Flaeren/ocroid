<p align="center">
  <a href="https://ocroid.voidflare.app">
    <img src="docs/img/logo.svg" alt="OCRoid by voidflare" width="410">
  </a>
</p>

<h3 align="center">The text in the photo, on your PC.</h3>

<p align="center"><b>Offline OCR for Italian documents: it reads photos and scans, accents and euro signs included, on an ordinary PC with no graphics card.</b><br>One page in, text out. Nothing is uploaded.</p>

<p align="center"><sub>This repository and <a href="https://ocroid.voidflare.app">ocroid.voidflare.app</a> are OCRoid's only official homes. · <a href="LEGGIMI.md">Italiano</a></sub></p>

<p align="center">
  <!-- The project -->
  <a href="https://github.com/Flaeren/ocroid/releases/latest"><img src="https://img.shields.io/github/v/release/Flaeren/ocroid?sort=semver&color=6b8f1a" alt="Latest release"></a>
  <a href="https://github.com/Flaeren/ocroid/actions/workflows/build.yml"><img src="https://github.com/Flaeren/ocroid/actions/workflows/build.yml/badge.svg?branch=main" alt="Build and tests"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS%20(Apple%20silicon)-1f2937.svg" alt="Platform: Windows, Linux, macOS on Apple silicon">
  <img src="https://img.shields.io/badge/made%20with-Rust-1f2937.svg" alt="Made with Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-6b8f1a.svg" alt="License: GPL-3.0-or-later"></a>
  <br>
  <!-- What it promises -->
  <img src="https://img.shields.io/badge/works-100%25%20offline-0f766e.svg" alt="Works 100% offline">
  <img src="https://img.shields.io/badge/telemetry-none-0f766e.svg" alt="No telemetry">
  <a href="#credits-and-licences"><img src="https://img.shields.io/badge/built%20on-PaddleOCR-6b8f1a.svg" alt="Built on PaddleOCR"></a>
</p>

<p align="center">
  <a href="#principles">Principles</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#what-it-reads">What it reads</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#accuracy">Accuracy</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#credits-and-licences">Credits and licences</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="#contributing">Contributing</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://swapcraft.voidflare.app"><img src="docs/img/window.png" alt="OCRoid's window in SwapCraft: the list of scans to read, the output format and where to save" width="640"></a>
</p>

**OCRoid** (by voidflare) reads the text in photos and scans of documents. It was trained further on Italian, so accented letters, amounts in euros, dates and numbers are what it is best at. There are two ways to use it: inside [SwapCraft](https://github.com/Flaeren/swapcraft), where it has its own window and makes scanned PDFs searchable, or on its own, as the command-line program and the Rust library in this repository.

<p align="center">
  <img src="docs/img/reading.gif" alt="A tilted, unevenly lit page: OCRoid finds the lines one by one and the text it reads appears next to them" width="720">
</p>

## Principles

- **The page stays on your PC.** OCRoid makes no network request of any kind: no account, no telemetry, no update check, no model to download later. The models are in the package.
- **An ordinary PC is enough.** Everything runs on the processor. The models weigh about 21 MB in all.
- **Say how sure it is.** Every line comes with its confidence and its position, so a program can tell a solid reading from a doubtful one.
- **Say where it fails.** The numbers below are measured, and so are the limits.

## Quick start

**With a window:** install [SwapCraft](https://github.com/Flaeren/swapcraft/releases/latest) and add OCRoid from its card. Drop scans on it, choose text or searchable PDF.

**From the command line:**

1. Download the package for your system from the [Releases](../../releases) page.
2. Unpack it. The models are inside, there is nothing to install.
3. Run it on a picture:

```
ocroid-cli page.jpg            # the text
ocroid-cli --lines page.jpg    # one line per box, with confidence and coordinates
ocroid-cli --json page.jpg     # JSON, for other programs
ocroid-cli --fast page.jpg     # quicker, without the second reading
```

| System | Package | Needs |
|---|---|---|
| Windows | `ocroid-<version>-windows-x64-portable.zip` | 64-bit x86 |
| Linux | `ocroid-<version>-linux-x86_64.tar.gz` | 64-bit x86, Ubuntu 22.04 or anything as recent (glibc 2.35) |
| macOS | `ocroid-cli-<version>-macos-arm64.zip` | Apple silicon, macOS 13.4 or later; there is no build for Intel Macs |

Each release lists the SHA-256 of its packages in `SHA256SUMS.txt`. The programs are not code-signed, so Windows SmartScreen and macOS may warn on first run.

## What it reads

| | |
|---|---|
| **Files** | PNG, JPEG, TIFF, BMP, WebP. For PDF use SwapCraft, which draws the pages first |
| **Pages** | Printed documents: letters, notices, invoices, office documents, books |
| **Turned pages** | By 90, 180 or 270 degrees, and slightly tilted |
| **Layout** | One or two columns, simple tables |
| **Language** | Italian. Other languages in Latin letters may work, but have not been measured |
| **Writes** | Text, or JSON with lines, positions and confidence. Through SwapCraft, also a searchable PDF |

## How it works

<p align="center">
  <img src="docs/img/before-after.png" alt="On the left a tilted page with the lines OCRoid found outlined in green; on the right the text it read" width="720">
</p>

1. **Orientation.** A small model decides whether the page is turned, and it is put upright.
2. **Detection.** A second model finds the lines of text and their outlines.
3. **Reading, twice where needed.** A small, quick model that we trained further on Italian reads every line. The lines it is unsure of go to a larger model for Latin scripts.
4. **Reading order.** Lines are sorted the way a person reads them, columns and simple tables included.
5. **Invisible text (in SwapCraft).** For a searchable PDF the scan stays as it is, not compressed again, and the words go over it, invisible: you can search, select and copy them.

From Rust:

```rust
let mut ocr = ocroid::Ocroid::new(ocroid::Config::from_dir("models"))?;
let page = ocr.read_path("page.jpg")?;
println!("{}", page.text);
```

The page in the pictures is made up, and the text beside it is what the program really read: [`docs/img/make_images.py`](docs/img/make_images.py) draws the page, runs OCRoid on it and builds the images.

## Accuracy

| Test | The model it starts from | OCRoid |
|---|---|---|
| 175 pages of modern Italian documents, words wrong | 6.5% | **5.7%** |
| 200 pages of old books (1802–1973, Italian Wikisource), characters wrong | **2.1%** | 2.2% |

About 2 seconds a page on an ordinary PC, using one thread. We measured this ourselves and the test pages are not published. Details are in [models/MODELLI.md](models/MODELLI.md) (in Italian).

**Where it fails:**

- strongly curved or shaded pages: some lines are read badly;
- complex tables;
- handwriting.

## Roadmap

| Done | Next |
|---|---|
| ✅ Model trained further on Italian | 🔜 Flattening curved pages |
| ✅ Second reading of the doubtful lines | 🔜 More complex tables |
| ✅ Windows, Linux and macOS packages | 🔜 Code signing |
| ✅ Its own window, and searchable PDFs, in SwapCraft |  |

## Credits and licences

OCRoid stands on the work of others. It is an independent project, not affiliated with or endorsed by PaddlePaddle or Microsoft.

| Part | From | Licence |
|---|---|---|
| Detection, orientation and Latin reading models, unchanged | [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR), by the PaddlePaddle Authors | Apache-2.0 |
| Italian reading model | PP-OCRv6 tiny by the PaddlePaddle Authors, trained further by us | Apache-2.0 |
| Italian training texts | public PDFs from [dati.gov.it](https://www.dati.gov.it) | CC BY 4.0 |
| Fonts of the synthetic training lines | Arimo, Tinos, Lato, Noto and others, listed in [models/MODELLI.md](models/MODELLI.md) | SIL Open Font License 1.1 |
| Running the models | [ONNX Runtime](https://github.com/microsoft/onnxruntime), by Microsoft | MIT |
| OCRoid's own code | this repository | GPL-3.0-or-later |

No private document was used for training. Origin, checksums and training data of every model: [models/MODELLI.md](models/MODELLI.md) and [NOTICE](NOTICE). The packages carry the full licence texts in `THIRD-PARTY-NOTICES.txt`.

## Build from source

You need Rust 1.95 or later, Python for the package and, for the first build, an internet connection (ONNX Runtime is downloaded ready-made).

```sh
. tools/linux_runtime.sh    # only on Linux older than Ubuntu 24.04
cargo build --release
cargo test
bash tools/package.sh       # the package of this system, in dist/
```

```
crates/
  ocroid/       the library: orientation, detection, reading, reading order
  ocroid-cli/   the command-line program
models/         the models, their licence and where each comes from
tools/          packaging
tests/          the page every package must read before it is published
docs/           pictures of this page
```

## Contributing

Bug reports are welcome in the [issues](../../issues). For a page that is read badly, say what it is and what came out; attach it only if it can be public, since issues are visible to everyone. By contributing you agree that your work is licensed under GPL-3.0-or-later, like the rest of the code. If OCRoid is useful to you, a star on GitHub helps other people find it.

## Licence

OCRoid's code is free software under the **GNU General Public License, version 3 or later** (see [LICENSE](LICENSE)). You may use, study, modify and redistribute it; if you distribute a modified version, you must publish its source code under the same licence, keep the copyright notices and say that you changed it. The models are under **Apache-2.0** ([models/LICENSE-APACHE](models/LICENSE-APACHE)).

The names "voidflare" and "OCRoid", the logo and the icon are not covered by these licences. If you distribute a modified version, use another name and other artwork. You may say that it is based on OCRoid.

---

<p align="center"><sub>Made by Gabriele Denaro · <a href="https://github.com/Flaeren">GitHub: Flaeren</a> · <a href="https://gabrieledenaro.com">gabrieledenaro.com</a><br>Built on <a href="https://github.com/PaddlePaddle/PaddleOCR">PaddleOCR</a> · Made with Rust</sub></p>
