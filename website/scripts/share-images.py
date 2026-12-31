"""Makes the picture that is shown when a page is shared: public/og/<page>.png, 1200 by 630.

Run it again after changing a title in lib/search.ts:
    pip install playwright pillow && playwright install chromium
    python scripts/share-images.py
"""
import base64, html, io, json, math, pathlib, re
from PIL import Image
from playwright.sync_api import sync_playwright

root = pathlib.Path(__file__).parent.parent
found = re.findall(r'^  "(/[^"]*)": \[("(?:[^"\\]|\\.)*"), ', (root / "lib/search.ts").read_text(), re.M)
font = lambda p: "data:font/woff2;base64," + base64.b64encode(pathlib.Path(p).read_bytes()).decode()
out = root / "public/og"; out.mkdir(exist_ok=True)

# A voice comes in from the left as waves, passes the orange dot, and leaves as lines of text.
Y, X = 505, 600
lines = []
for i in range(13):
    k = (i - 6) / 6
    pts = []
    for x in range(-10, X + 1, 10):
        t = max(0, x) / X
        amp = math.sin(math.pi * t) ** 1.2 * 62
        pts.append(f"{x},{Y + k * 20 * (1 - t) + amp * math.sin(x / 47 + i * .34) * (.35 + .65 * abs(k)):.1f}")
    lines.append(f'<polyline points="{" ".join(pts)}" fill="none" stroke="#ff4f00" stroke-opacity="{.25 + .5 * (1 - abs(k)):.2f}" stroke-width="2"/>')
for row, widths in enumerate(([70, 120, 46, 150, 64], [130, 54, 90, 40, 110], [48, 140, 76])):
    x = X + 86
    for w in widths:
        lines.append(f'<rect x="{x}" y="{Y - 41 + row * 34}" width="{w}" height="13" rx="6.5" fill="{"#ff4f00" if row == 1 and w == 90 else "#201515"}" fill-opacity="{1 if row == 1 and w == 90 else .82}"/>'); x += w + 14
mark = re.sub(r"<\?xml.*?\?>", "", (root / "public/logo.svg").read_text())
page_html = lambda title: f"""<style>@font-face{{font-family:L;src:url({font(root/'app/fonts/geist.woff2')});font-weight:100 900}}
*{{margin:0;box-sizing:border-box}}body{{width:1200px;height:630px;background:#fff;color:#201515;font-family:L;overflow:hidden;position:relative}}
.n{{position:absolute;left:70px;top:58px;display:flex;align-items:center;gap:16px;font-size:34px;font-weight:600;letter-spacing:-.03em;color:#201515}}.n svg{{width:46px;height:46px;color:#ff4f00}}
h1{{position:absolute;left:70px;right:70px;top:140px;height:270px;display:flex;align-items:center;font-weight:600;font-size:{76 if len(title) < 46 else 68}px;line-height:1.06;letter-spacing:-.045em;text-wrap:balance}}
.w{{position:absolute;inset:0}}.d{{position:absolute;left:{X-46}px;top:{Y-46}px;width:92px;height:92px;border-radius:50%;background:#ff4f00;box-shadow:0 0 0 12px #fff;display:grid;place-items:center}}</style>
<svg class=w viewBox="0 0 1200 630">{''.join(lines)}</svg><div class=d><svg viewBox="0 0 24 24" width=40 height=40 fill=none stroke=#fff stroke-width=1.9 stroke-linecap=round stroke-linejoin=round><rect x=9 y=3 width=6 height=11 rx=3 /><path d="M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3"/></svg></div>
<div class=n>{mark}Whisprtypr</div><h1><span>{html.escape(title)}</span></h1>"""
with sync_playwright() as p:
    b = p.chromium.launch(); g = b.new_page(viewport={"width": 1200, "height": 630})
    for path, title in found:
        title = json.loads(title); name = "home" if path == "/" else path[1:].replace("/", "-")
        g.set_content(page_html(title)); g.evaluate("document.fonts.ready")
        if g.evaluate("(()=>{const h=document.querySelector('h1'),s=h.firstChild;return s.offsetHeight>h.offsetHeight+4})()"): print("too long for the picture:", path)
        Image.open(io.BytesIO(g.screenshot())).convert("RGB").quantize(96, method=Image.Quantize.MEDIANCUT).save(out / f"{name}.png", optimize=True)
    b.close()
print(len(found), "pictures,", sum(f.stat().st_size for f in out.glob("*.png")) // 1024, "KB")
