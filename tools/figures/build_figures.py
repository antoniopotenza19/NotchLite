"""Disegna le tavole del README: python tools/figures/build_figures.py

Le quote della navigazione vengono lette dalle costanti in src/navigation.rs.
"""
import re
from pathlib import Path

from blueprint import AXIS, BLUE, HIDDEN, MED, THICK, THIN, Sheet

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs" / "assets"
SRC = (ROOT / "src" / "navigation.rs").read_text(encoding="utf-8")
C = {k: float(v) for k, v in re.findall(r"^const (\w+): (?:f32|usize) = ([\d.]+);", SRC, re.M)}


def icon(s, x, y, k, i):
    """Simboli generici delle pagine: deposito file, attività, timer, impostazioni."""
    if i == 0:
        s.rect(x - 5 * k, y - 7 * k, 10 * k, 14 * k)
    elif i == 1:
        s.path(f"M{x - 6 * k} {y}L{x - 1.5 * k} {y + 5 * k}L{x + 7 * k} {y - 5 * k}", THICK)
    elif i == 2:
        s.circle(x, y + k, 6 * k)
        s.path(f"M{x} {y + k}V{y - 3 * k}M{x - 2 * k} {y - 7.5 * k}H{x + 2 * k}")
    else:
        s.circle(x, y, 3 * k)
        s.circle(x, y, 6.5 * k, 2.4, dash=f"{2.6 * k} {2.5 * k}")


def banner():
    s = Sheet(1280, 380, "NotchLite: notch per Windows derivata da Ada, vista frontale del monitor e dettaglio del pannello")
    s.border()
    s.text(64, 92, "Versione derivata di Ada Notch, sperimentale", 10.5)
    s.text(60, 176, "NotchLite", 54, b=True)
    s.line(64, 210, 540, 210)
    s.lines(64, 244, ("Una notch per Windows semplice e leggera:", "deposito file, attività e timer."), 12, 25)
    # monitor, vista frontale
    x, y, w, h = 650, 66, 330, 200
    s.rect(x, y, w, h, THICK, BLUE)
    s.rect(x + 8, y + 8, w - 16, h - 16)
    s.rect(x + 8, y + h - 24, w - 16, 16, THIN)
    s.poly([(x + 140, y + h), (x + 132, y + h + 38), (x + 198, y + h + 38), (x + 190, y + h)], THICK, True, BLUE)
    s.rect(x + 95, y + h + 38, 140, 8, THICK, BLUE)
    c = x + w / 2
    s.line(c, y - 14, c, y + h + 60, THIN, AXIS)
    s.path(f"M{c - 36} {y + 8}V{y + 15}Q{c - 36} {y + 21} {c - 30} {y + 21}H{c + 30}Q{c + 36} {y + 21} {c + 36} {y + 15}V{y + 8}Z", THICK, fill="#fff")
    s.circle(c, y + 14, 50, THIN, dash=HIDDEN)
    s.line(c + 46, y + 34, 1010, 142, THIN)
    s.text(c + 56, y + 62, "A", 11, b=True)
    # dettaglio A: pannello aperto
    px, py, pw, ph = 1010, 122, 226, 118
    s.path(f"M{px} {py}H{px + pw}V{py + ph - 16}Q{px + pw} {py + ph} {px + pw - 16} {py + ph}H{px + 16}Q{px} {py + ph} {px} {py + ph - 16}Z", THICK, fill=BLUE)
    s.line(px, py + 30, px + pw, py + 30, THIN)
    s.text(px + 14, py + 20, "09:41", 9.4, b=True)
    for i in range(4):
        icon(s, px + 122 + i * 28, py + 15, 0.9, i)
    for i in range(3):
        s.rect(px + 18, py + 44 + i * 22, 11, 11)
        s.line(px + 40, py + 50 + i * 22, px + 40 + (128, 96, 148)[i], py + 50 + i * 22)
    s.text(px + pw / 2, 270, "Dettaglio A", 10, "middle", True)
    s.text(px + pw / 2, 287, "pannello aperto, contenuto illustrativo", 8.2, "middle")
    s.save(OUT / "banner.svg")


def navigation():
    n, k = 4, 4.1
    tab, gap, pad, margin = C["TAB_SIZE"], C["TAB_GAP"], C["PADDING"], C["MARGIN"]
    pill = n * tab + (n - 1) * gap + 2 * pad
    width = 2 * margin + C["STATUS_MIN_W"] + C["STATUS_GAP"] + pill
    f = lambda v: f"{v:g}"
    s = Sheet(1000, 520, f"Geometria della barra di navigazione con {n} pagine, quote in DIP")
    s.frame("NotchLite", "Geometria della navigazione", 1)
    x0, y0 = (1000 - width * k) / 2, 176
    X = lambda v: x0 + v * k
    H = C["HEADER_H"] * k
    s.path(f"M{X(0)} {y0}H{X(width)}V{y0 + H + 62}M{X(0)} {y0}V{y0 + H + 62}", THICK)
    s.path(f"M{X(0)} {y0 + H + 62}l12 8l12 -16l12 16l12 -8H{X(width)}", THIN)
    s.line(X(0), y0 + H, X(width), y0 + H, THIN, HIDDEN)
    st = margin
    s.rect(X(st), y0, C["STATUS_MIN_W"] * k, H, MED, dash=HIDDEN)
    s.text(X(st + C["STATUS_MIN_W"] / 2), y0 + H / 2, "Stato", 11, "middle", True)
    s.text(X(st + C["STATUS_MIN_W"] / 2), y0 + H / 2 + 18, "ora e batteria", 8.8, "middle")
    p = width - margin - pill
    s.rect(X(p), y0, pill * k, H, THICK, BLUE)
    for i in range(n):
        x = p + pad + i * (tab + gap)
        s.rect(X(x), y0 + pad * k, tab * k, tab * k, THICK if i == 1 else MED, BLUE)
        if i == 1:
            s.rect(X(x) + 34, y0 + (pad + tab) * k - 9, tab * k - 68, 4, THIN, "#fff")
        icon(s, X(x + tab / 2), y0 + H / 2, 2.4, i)
    for a, b, lab in ((0, margin, margin), (st, st + C["STATUS_MIN_W"], f"min {f(C['STATUS_MIN_W'])}"), (p - C["STATUS_GAP"], p, C["STATUS_GAP"]),
                      (p, p + pill, f"{f(pill)} con {n} pagine"), (width - margin, width, margin)):
        s.dim(X(a), X(b), 140, lab if isinstance(lab, str) else f(lab), 9, y0 - 6)
    s.dim(X(0), X(width), 92, f"larghezza minima {f(width)}", 9.4, y0 - 6)
    t0 = p + pad
    yy = y0 + H + 34
    s.dim(X(t0), X(t0 + tab), yy, f(tab), 9, y0 + H - pad * k)
    s.arrow([(X(t0 + tab + gap) + 30, yy), (X(t0 + tab + gap), yy)], THIN)
    s.line(X(t0 + tab + gap), y0 + H - pad * k, X(t0 + tab + gap), yy + 5, THIN)
    s.text(X(t0 + tab + gap) + 36, yy + 4, f"{f(gap)} tra i pulsanti", 9)
    s.arrow([(X(0) - 20, y0), (X(0) - 20, y0 + H)], THIN, both=True)
    s.line(X(0) - 26, y0, X(0) - 4, y0, THIN)
    s.line(X(0) - 26, y0 + H, X(0) - 4, y0 + H, THIN)
    s.text(X(0) - 20, y0 + H / 2 + 4, f(C["HEADER_H"]), 9, "middle", mask=True)
    s.lines(48, 420, (f"Quote in DIP, dalle costanti di src/navigation.rs. Bordo interno della barra: {f(pad)}.",
                      f"Fino a {f(C['MAX_TABS'])} pagine. Se la barra non entra, resta la navigazione precedente."), 9, 18)
    s.save(OUT / "navigation-geometry.svg")


if __name__ == "__main__":
    banner()
    navigation()
    print("wrote", OUT)
