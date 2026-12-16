"""Draws the pictures of the README: logo.svg, before-after.png, reading.gif.

    python docs/img/make_images.py <ocroid-cli> <folder with the fonts> <icon.png>

The page is made up and the text next to it is what the program really read: nothing is typed in by hand, and if the
program gets a line wrong the picture shows it. Fonts: Instrument Sans and JetBrains Mono (SIL Open Font License), .woff2.
Needs Pillow and fontTools with brotli.
"""
import base64, io, json, math, random, subprocess, sys, tempfile
from pathlib import Path

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

cli, fonts, icon = Path(sys.argv[1]).resolve(), Path(sys.argv[2]), Path(sys.argv[3])
out = Path(__file__).parent
BG, CARD, EDGE, LIME, PALE, CREAM, GREY = "#10130e", "#1a1d17", "#3a4032", "#b5e04f", "#e3f5b4", "#f3f0e8", "#8c9380"


def font(name, weight):
    f = TTFont(fonts / f"{name}.woff2")
    if "fvar" in f:
        axes = {a.axisTag: a.defaultValue for a in f["fvar"].axes}
        top = next(a.maxValue for a in f["fvar"].axes if a.axisTag == "wght")
        f = instantiateVariableFont(f, {**axes, "wght": min(weight, top)})
    f.flavor = None
    return f


def pil(f, size):
    b = io.BytesIO()
    f.save(b)
    b.seek(0)
    return ImageFont.truetype(b, size)


# --- logo.svg: OCR and VOID slide into each other and leave OCRoid. Still viewers show the finished name.
def glyphs(f, text, size, x, y):
    """(path, x where the next letter starts) for every letter."""
    gs, cmap, hmtx, k = f.getGlyphSet(), f.getBestCmap(), f["hmtx"], size / f["head"].unitsPerEm
    res = []
    for c in text:
        pen = SVGPathPen(gs, ntos=lambda v: f"{v:.1f}".rstrip("0").rstrip("."))
        gs[cmap[ord(c)]].draw(TransformPen(pen, (k, 0, 0, -k, x, y)))
        x += hmtx[cmap[ord(c)]][0] * k
        res.append((pen.getCommands(), x))
    return res


def logo():
    bold, mid = font("instrument-sans", 650), font("instrument-sans", 500)
    ocr = glyphs(bold, "OCR", 50, 122, 56)
    x = ocr[-1][1]
    low = glyphs(bold, "oid", 50, x, 56)
    v = glyphs(bold, "V", 50, x, 56)
    caps = glyphs(bold, "OID", 50, v[-1][1], 56)
    by = glyphs(mid, "by voidflare", 15, 124, 79)
    pic = io.BytesIO()
    im = Image.open(icon).convert("RGBA")
    Image.alpha_composite(Image.new("RGBA", im.size, "black"), im).convert("RGB").resize((160, 160), Image.LANCZOS).save(pic, "PNG", optimize=True)
    d = lambda gl: "".join(p for p, _ in gl)
    back = v[-1][1] - x  # the capitals slide back by the width of the V while it goes out
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="410" height="96" viewBox="0 0 410 96" role="img" aria-label="OCRoid by voidflare">
  <style>
    .v, .caps, .scan {{ opacity: 0 }}
    @media (prefers-reduced-motion: no-preference) {{
      .low, .v, .caps, .scan {{ animation-duration: 10s; animation-iteration-count: infinite; animation-timing-function: cubic-bezier(.6, 0, .2, 1) }}
      .low {{ animation-name: low }}
      .v {{ animation-name: v }}
      .caps {{ animation-name: caps }}
      .scan {{ animation-name: scan }}
    }}
    @keyframes v {{ 0%, 2% {{ opacity: 0; transform: translateX(22px) }} 7%, 14% {{ opacity: 1; transform: translateX(8px) }} 24%, 100% {{ opacity: 0; transform: translateX(-10px) }} }}
    @keyframes caps {{ 0%, 2% {{ opacity: 0; transform: translateX(22px) }} 7%, 14% {{ opacity: 1; transform: translateX(8px) }} 24% {{ opacity: 1; transform: translateX(-{back:.1f}px) }} 29%, 100% {{ opacity: 0; transform: translateX(-{back:.1f}px) }} }}
    @keyframes low {{ 0%, 23% {{ opacity: 0 }} 29%, 95% {{ opacity: 1 }} 100% {{ opacity: 0 }} }}
    @keyframes scan {{ 0%, 30% {{ opacity: 0; transform: translateX(0) }} 33%, 46% {{ opacity: .9 }} 49%, 100% {{ opacity: 0; transform: translateX({low[-1][1] - 122:.0f}px) }} }}
  </style>
  <defs><linearGradient id="oid" gradientUnits="userSpaceOnUse" x1="{x:.0f}" y1="0" x2="{low[-1][1]:.0f}" y2="0"><stop offset="0" stop-color="{LIME}"/><stop offset="1" stop-color="{PALE}"/></linearGradient></defs>
  <rect width="410" height="96" fill="#000000"/>
  <image x="22" y="8" width="80" height="80" href="data:image/png;base64,{base64.b64encode(pic.getvalue()).decode()}"/>
  <path fill="#f4f4f5" d="{d(ocr)}"/>
  <path class="v" fill="{LIME}" d="{d(v)}"/>
  <path class="caps" fill="{LIME}" d="{d(caps)}"/>
  <path class="low" fill="url(#oid)" d="{d(low)}"/>
  <rect class="scan" x="121" y="14" width="2" height="50" rx="1" fill="{LIME}"/>
  <path fill="#8b8b95" d="{d(by)}"/>
</svg>
'''
    (out / "logo.svg").write_text(svg, encoding="utf8", newline="\n")


# --- the page: a made-up notice, printed, then badly photographed
TITLE = "Biblioteca di quartiere"
ROWS = ["Avviso ai lettori", "", "Da lunedì 11 gennaio 2027 la sala", "studio apre alle 8:30 e chiude più", "tardi, perché le richieste sono",
        "cresciute del 24%.", "", "La tessera annuale costa € 12,50;", "è gratuita fino a 18 anni. Chi l'ha",
        "già può rinnovarla allo sportello", "o per posta, entro il 28/02/2027."]
PW, PH = 1000, 1180


def page():
    im = Image.new("RGB", (PW, PH), "#fbfaf5")
    d = ImageDraw.Draw(im)
    d.text((90, 96), TITLE, font=pil(font("instrument-sans", 700), 60), fill="#24262b")
    d.line([90, 186, PW - 90, 186], fill="#24262b", width=3)
    body, y = pil(font("instrument-sans", 420), 45), 236
    for r in ROWS:
        d.text((90, y), r, font=body, fill="#2b2d33")
        y += 78 if r else 40
    # tilt, uneven light, soft focus and grain, like a photo taken in a hurry
    im = im.rotate(1.4, resample=Image.BICUBIC, fillcolor="#cfccc2")
    light = Image.new("L", (PW, PH))
    light.putdata([int(255 - 62 * (x / PW) ** 1.6 - 34 * (y / PH) ** 2) for y in range(PH) for x in range(PW)])
    im = ImageChops.multiply(im, Image.merge("RGB", [light, light.point(lambda v: int(v * .985)), light.point(lambda v: int(v * .94))]))
    im = im.filter(ImageFilter.GaussianBlur(1.0))
    rnd = random.Random(4)
    grain = Image.new("L", (PW, PH))
    grain.putdata([128 + int(rnd.gauss(0, 7)) for _ in range(PW * PH)])
    return ImageChops.add(im, Image.merge("RGB", [grain] * 3), 1, -128)


def read(im):
    with tempfile.TemporaryDirectory() as t:
        f = Path(t) / "page.png"
        im.save(f)
        r = subprocess.run([cli, "--json", str(f)], capture_output=True, check=True)
    lines = [l for row in json.loads(r.stdout.decode("utf8"))["rows"] for l in row]
    return [{"text": l["text"], "quad": list(zip(l["quad"][::2], l["quad"][1::2]))} for l in lines]


S = 1.9  # the page is shown this many times smaller
W, H = 1280, 720


def scene(im, lines, upto, mono, small, frac=1.0):
    """The page on the left with the first `upto` lines found, what was read of them on the right."""
    c = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(c)
    pw, ph = int(PW / S), int(PH / S)
    x0, y0 = 60, (H - ph) // 2 + 14
    shown = im.resize((pw, ph), Image.LANCZOS)
    over = Image.new("RGBA", (pw * 2, ph * 2))
    o = ImageDraw.Draw(over)
    for l in lines[:upto]:
        q = [(x / S * 2, y / S * 2) for x, y in l["quad"]]
        o.polygon(q, fill=(140, 190, 40, 62))
        o.line([*q, q[0]], fill=(96, 140, 16, 255), width=4, joint="curve")
    over = over.resize((pw, ph), Image.LANCZOS)
    shown.paste(over, (0, 0), over)
    c.paste(shown, (x0, y0))
    tx = x0 + pw + 60
    d.rounded_rectangle([tx, y0, W - 60, y0 + ph], 10, fill=CARD, outline=EDGE, width=1)
    d.text((x0, y0 - 34), "THE PAGE", font=small, fill=GREY)
    d.text((tx, y0 - 34), "WHAT OCROID READ", font=small, fill=LIME)
    y = y0 + 34
    for i, l in enumerate(lines[:upto]):
        t = l["text"]
        if i == upto - 1:
            t = t[: max(1, math.ceil(len(t) * frac))]
        d.text((tx + 30, y), t, font=mono, fill=LIME if i == 0 else CREAM)
        y += 64 if i in (0, 1) else 45
    return c


def main():
    logo()
    im = page()
    lines = read(im)
    print("\n".join(l["text"] for l in lines))
    want = [TITLE, *[r for r in ROWS if r]]
    print("read exactly:", sum(a["text"] == b for a, b in zip(lines, want)), "of", len(want))
    mono, small = pil(font("jetbrains-mono", 500), 23), pil(font("jetbrains-mono", 600), 15)
    scene(im, lines, len(lines), mono, small).save(out / "before-after.png", optimize=True)
    frames, times = [scene(im, lines, 0, mono, small)], [900]
    for n in range(1, len(lines) + 1):
        for f in (.35, 1.0):
            frames.append(scene(im, lines, n, mono, small, f))
            times.append(110)
    times[-1] = 3200
    frames = [f.resize((960, 540), Image.LANCZOS) for f in frames]
    pal = frames[-1].quantize(128, dither=Image.Dither.NONE)
    frames = [f.quantize(palette=pal, dither=Image.Dither.NONE) for f in frames]
    frames[0].save(out / "reading.gif", save_all=True, append_images=frames[1:], duration=times, loop=0, optimize=True)
    for f in ("logo.svg", "before-after.png", "reading.gif"):
        print(f, (out / f).stat().st_size)


if __name__ == "__main__":
    main()
