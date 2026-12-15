# OCRoid

[Italiano](LEGGIMI.md)

OCRoid reads the text in photos and scans of documents, offline: nothing leaves your computer. It is made for Italian (accented letters, the euro sign, numbers, office documents); it has not been measured on other languages.

It is the reading engine of [SwapCraft](https://github.com/Flaeren/swapcraft), where it has its own window and makes scanned PDFs searchable. This repository holds the engine: a command-line program and a Rust library.

## What it does

1. Turns the page upright if it is rotated by 90, 180 or 270 degrees.
2. Finds the lines of text.
3. Reads them with a small model we trained further on Italian text.
4. Reads the lines it is unsure of again, with a larger model.
5. Puts the lines in reading order, with two columns and simple tables too.

Everything runs on the processor, with no graphics card. A page takes about 2 seconds on an ordinary PC, on one thread.

## Download

The packages for Windows (x64), Linux (x86-64) and macOS 13.4 or later (Apple silicon) are on the [releases page](https://github.com/Flaeren/ocroid/releases), with their SHA-256 in `SHA256SUMS.txt`. Unpack one and run `ocroid-cli`; the models are inside. The Linux one starts on Ubuntu 22.04 or anything as recent. There is no build for Intel Macs: the ready-made ONNX Runtime we build on does not cover them.

## Use

```
ocroid-cli page.jpg            # the text
ocroid-cli --lines page.jpg    # one line per box, with confidence and coordinates
ocroid-cli --json page.jpg     # JSON, for other programs
ocroid-cli --fast page.jpg     # quicker, without the second reading
```

It opens PNG, JPEG, TIFF, BMP and WebP. For PDF files use SwapCraft, which draws the pages first.

From Rust:

```rust
let mut ocr = ocroid::Ocroid::new(ocroid::Config::from_dir("models"))?;
let page = ocr.read_path("page.jpg")?;
println!("{}", page.text);
```

## How accurate it is

On our 175 test pages (modern Italian documents) it gets 5.7% of the words wrong; the model it starts from gets 6.5%. On old books from Italian Wikisource it gets about 2 characters in 100 wrong, slightly more than the original. We measured this ourselves and the test pages are not published. Details in [models/MODELLI.md](models/MODELLI.md) (in Italian).

## Limits

- Strongly curved or shaded pages: some lines are read badly. Curved pages are not flattened yet.
- Complex tables and handwriting: not yet.

## Build

You need Rust 1.95 or later and, for the first build, an internet connection (ONNX Runtime is downloaded ready-made).

```
. tools/linux_runtime.sh    # only on Linux older than Ubuntu 24.04
cargo build --release
cargo test
bash tools/package.sh    # the package of this system, in dist/
```

## Licences

- Code: GNU GPL 3.0 or later ([LICENSE](LICENSE)). If you distribute a modified version, you must give its source under the same licence.
- Models: Apache-2.0 ([models/LICENSE-APACHE](models/LICENSE-APACHE)). They come from PaddleOCR; origin, changes and training data of each are in [models/MODELLI.md](models/MODELLI.md) and [NOTICE](NOTICE).
