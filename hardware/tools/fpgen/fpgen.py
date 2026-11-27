#!/usr/bin/env python3
"""Generate the head I/O board's two project footprints (KiCad 10 .kicad_mod) from the makers' drawings.

Copied 2026-11-26 from the owner's wildlife-station tools/fpgen/fpgen.py (the FP writer class, unchanged apart
from paths, the namespace uuid and the generator name); the footprint functions at the end are new. Standard
library only. Every number written into a footprint comes from a table in this file, and every table names its
source drawing.

Run from the hardware/ folder:   python3 tools/fpgen/fpgen.py      (tools/build.sh runs it)
Writes io-board/lib/mca_io.pretty/<footprint>.kicad_mod (deterministic output: same input, same bytes).

Conventions
* KiCad coordinates: mm, x to the right, y DOWN, footprint seen from the TOP (component side).
* Drawings dimensioned with y up are converted with y_kicad = -y_drawing (axis convention, not a mirror).
* Bottom-view drawings are mirrored left-right before use; each footprint states which view its source is.
* Courtyard: IPC-7351 nominal excess (0.25 mm; 0.15 mm for parts below 1 mm; 0.5 mm for connectors), rounded out to
  0.01 mm.
* Silkscreen: body outline 0.11 mm outside the body, clipped 0.2 mm away from copper.
"""
import math
import os
import uuid

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))  # the hardware/ folder
LIB = os.path.join(ROOT, "io-board", "lib")
NS = uuid.UUID("7c3e2a91-5b4d-4f0a-8e61-2d9b6c0a4f17")  # mca fpgen namespace (deterministic uuids)

SILK_W, FAB_W, CRT_W = 0.12, 0.10, 0.05
SILK_OFF, SILK_PAD_CLR = 0.11, 0.2
VERIFIED = "NO - drawn from {src}, needs human check"  # overridden per footprint below


def r(v, n=4):
    v = round(v, n)
    return 0.0 if v == 0 else v


def fmt(v):
    s = ("%.4f" % r(v)).rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def q(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


class FP:
    def __init__(self, lib, name, descr, tags, source, datasheet, description, attr="smd"):
        self.lib, self.name, self.descr, self.tags = lib, name, descr, tags
        self.source, self.datasheet, self.description, self.attr = source, datasheet, description, attr
        self.items = []      # graphic items (strings)
        self.pads = []       # (number, sexpr, bbox) bbox for silk clipping, None for paste-only
        self.zones = []
        self.n = 0

    def uid(self):
        self.n += 1
        return str(uuid.uuid5(NS, "%s/%s/%d" % (self.lib, self.name, self.n)))

    # ---- graphics
    def line(self, layer, x1, y1, x2, y2, w=None):
        w = w if w is not None else {"F.SilkS": SILK_W, "F.Fab": FAB_W, "F.CrtYd": CRT_W}.get(layer, 0.1)
        self.items.append('\t(fp_line\n\t\t(start %s %s)\n\t\t(end %s %s)\n\t\t(stroke\n\t\t\t(width %s)\n\t\t\t(type solid)\n\t\t)\n\t\t(layer %s)\n\t\t(uuid %s)\n\t)'
                          % (fmt(x1), fmt(y1), fmt(x2), fmt(y2), fmt(w), q(layer), q(self.uid())))

    def rect(self, layer, x1, y1, x2, y2, w=None, fill=False):
        w = w if w is not None else {"F.SilkS": SILK_W, "F.Fab": FAB_W, "F.CrtYd": CRT_W}.get(layer, 0.1)
        self.items.append('\t(fp_rect\n\t\t(start %s %s)\n\t\t(end %s %s)\n\t\t(stroke\n\t\t\t(width %s)\n\t\t\t(type solid)\n\t\t)\n\t\t(fill %s)\n\t\t(layer %s)\n\t\t(uuid %s)\n\t)'
                          % (fmt(x1), fmt(y1), fmt(x2), fmt(y2), fmt(w), "yes" if fill else "no", q(layer), q(self.uid())))

    def poly(self, layer, pts, w=0.1, fill=False):
        p = " ".join("(xy %s %s)" % (fmt(x), fmt(y)) for x, y in pts)
        self.items.append('\t(fp_poly\n\t\t(pts %s)\n\t\t(stroke\n\t\t\t(width %s)\n\t\t\t(type solid)\n\t\t)\n\t\t(fill %s)\n\t\t(layer %s)\n\t\t(uuid %s)\n\t)'
                          % (p, fmt(w), "yes" if fill else "no", q(layer), q(self.uid())))

    def circle(self, layer, cx, cy, rad, w=None, fill=False):
        w = w if w is not None else {"F.SilkS": SILK_W, "F.Fab": FAB_W}.get(layer, 0.1)
        self.items.append('\t(fp_circle\n\t\t(center %s %s)\n\t\t(end %s %s)\n\t\t(stroke\n\t\t\t(width %s)\n\t\t\t(type solid)\n\t\t)\n\t\t(fill %s)\n\t\t(layer %s)\n\t\t(uuid %s)\n\t)'
                          % (fmt(cx), fmt(cy), fmt(cx + rad), fmt(cy), fmt(w), "yes" if fill else "no", q(layer), q(self.uid())))

    def text(self, layer, s, x, y, size=1.0, thick=None):
        thick = thick if thick is not None else r(size * 0.15, 3)
        self.items.append('\t(fp_text user %s\n\t\t(at %s %s 0)\n\t\t(layer %s)\n\t\t(uuid %s)\n\t\t(effects\n\t\t\t(font\n\t\t\t\t(size %s %s)\n\t\t\t\t(thickness %s)\n\t\t\t)\n\t\t)\n\t)'
                          % (q(s), fmt(x), fmt(y), q(layer), q(self.uid()), fmt(size), fmt(size), fmt(thick)))

    # ---- pads
    def smd(self, num, x, y, w, h, shape="rect", layers=("F.Cu", "F.Paste", "F.Mask"), paste_margin=None, rratio=0.25,
            extra=""):
        s = '\t(pad %s smd %s\n\t\t(at %s %s)\n\t\t(size %s %s)\n' % (q(num), shape, fmt(x), fmt(y), fmt(w), fmt(h))
        s += '\t\t(layers %s)\n' % " ".join(q(l) for l in layers)
        if shape == "roundrect":
            s += '\t\t(roundrect_rratio %s)\n' % fmt(rratio)
        if paste_margin is not None:
            s += '\t\t(solder_paste_margin %s)\n' % fmt(paste_margin)
        s += extra
        s += '\t\t(uuid %s)\n\t)' % q(self.uid())
        bbox = (x - w / 2, y - h / 2, x + w / 2, y + h / 2) if "F.Cu" in layers else None
        self.pads.append((num, s, bbox))

    def tht(self, num, x, y, dia, drill, shape="circle", w=None):
        w = w or dia
        s = '\t(pad %s thru_hole %s\n\t\t(at %s %s)\n\t\t(size %s %s)\n\t\t(drill %s)\n\t\t(layers "*.Cu" "*.Mask")\n\t\t(remove_unused_layers no)\n\t\t(uuid %s)\n\t)' % (
            q(num), shape, fmt(x), fmt(y), fmt(w), fmt(dia), fmt(drill), q(self.uid()))
        self.pads.append((num, s, (x - w / 2, y - dia / 2, x + w / 2, y + dia / 2)))

    def npth(self, x, y, drill):
        s = '\t(pad "" np_thru_hole circle\n\t\t(at %s %s)\n\t\t(size %s %s)\n\t\t(drill %s)\n\t\t(layers "*.Cu" "*.Mask")\n\t\t(uuid %s)\n\t)' % (
            fmt(x), fmt(y), fmt(drill), fmt(drill), fmt(drill), q(self.uid()))
        self.pads.append(("", s, (x - drill / 2, y - drill / 2, x + drill / 2, y + drill / 2)))

    def custom_pad(self, num, x, y, polys, layers=("F.Cu", "F.Mask"), bbox=None):
        """Custom-shape SMD pad; polys in pad-relative coordinates; anchor is a small rect at the pad origin."""
        prims = "".join('\t\t\t(gr_poly\n\t\t\t\t(pts %s)\n\t\t\t\t(width 0)\n\t\t\t\t(fill yes)\n\t\t\t)\n'
                        % " ".join("(xy %s %s)" % (fmt(px), fmt(py)) for px, py in pts) for pts in polys)
        s = ('\t(pad %s smd custom\n\t\t(at %s %s)\n\t\t(size 0.2 0.2)\n\t\t(layers %s)\n\t\t(options\n\t\t\t(clearance outline)\n'
             '\t\t\t(anchor rect)\n\t\t)\n\t\t(primitives\n%s\t\t)\n\t\t(uuid %s)\n\t)') % (
            q(num), fmt(x), fmt(y), " ".join(q(l) for l in layers), prims, q(self.uid()))
        self.pads.append((num, s, bbox))

    def keepout(self, name, pts, tracks=True, vias=True, pour=True, pads=False, footprints=False):
        na = lambda b: "not_allowed" if b else "allowed"
        p = " ".join("(xy %s %s)" % (fmt(x), fmt(y)) for x, y in pts)
        self.zones.append(
            '\t(zone\n\t\t(net 0)\n\t\t(net_name "")\n\t\t(layers "*.Cu")\n\t\t(uuid %s)\n\t\t(name %s)\n\t\t(hatch edge 0.5)\n'
            '\t\t(connect_pads\n\t\t\t(clearance 0)\n\t\t)\n\t\t(min_thickness 0.25)\n\t\t(filled_areas_thickness no)\n'
            '\t\t(keepout\n\t\t\t(tracks %s)\n\t\t\t(vias %s)\n\t\t\t(pads %s)\n\t\t\t(copperpour %s)\n\t\t\t(footprints %s)\n\t\t)\n'
            '\t\t(placement\n\t\t\t(enabled no)\n\t\t\t(sheetname "")\n\t\t)\n\t\t(fill\n\t\t\t(thermal_gap 0.5)\n\t\t\t(thermal_bridge_width 0.5)\n\t\t)\n'
            '\t\t(polygon\n\t\t\t(pts %s)\n\t\t)\n\t)' % (q(self.uid()), q(name), na(tracks), na(vias), na(pads), na(pour), na(footprints), p))

    # ---- composite helpers
    def copper_boxes(self):
        return [b for _, _, b in self.pads if b]

    def silk_segment(self, x1, y1, x2, y2):
        """Axis-aligned silk segment, clipped SILK_PAD_CLR + half line width away from copper."""
        c = SILK_PAD_CLR + SILK_W / 2
        horiz = abs(y1 - y2) < 1e-9
        a, b = (min(x1, x2), max(x1, x2)) if horiz else (min(y1, y2), max(y1, y2))
        keep = [(a, b)]
        for bx1, by1, bx2, by2 in self.copper_boxes():
            if horiz:
                if not (by1 - c < y1 < by2 + c):
                    continue
                lo, hi = bx1 - c, bx2 + c
            else:
                if not (bx1 - c < x1 < bx2 + c):
                    continue
                lo, hi = by1 - c, by2 + c
            nk = []
            for s, e in keep:
                if hi <= s or lo >= e:
                    nk.append((s, e))
                    continue
                if lo > s:
                    nk.append((s, lo))
                if hi < e:
                    nk.append((hi, e))
            keep = nk
        for s, e in keep:
            if e - s < 0.15:
                continue
            if horiz:
                self.line("F.SilkS", s, y1, e, y1)
            else:
                self.line("F.SilkS", x1, s, x1, e)

    def body(self, x1, y1, x2, y2, pin1="tl", chamfer=None, silk=True):
        """Fab body with a chamfer at the pin-1 corner; silk outline clipped around copper."""
        ch = chamfer if chamfer is not None else min(1.0, 0.25 * min(x2 - x1, y2 - y1))
        if pin1 == "tl":
            pts = [(x1 + ch, y1), (x2, y1), (x2, y2), (x1, y2), (x1, y1 + ch)]
        elif pin1 == "bl":
            pts = [(x1, y1), (x2, y1), (x2, y2), (x1 + ch, y2), (x1, y2 - ch)]
        elif pin1 == "tr":
            pts = [(x1, y1), (x2 - ch, y1), (x2, y1 + ch), (x2, y2), (x1, y2)]
        else:
            pts = [(x1, y1), (x2, y1), (x2, y2), (x1, y2)]
        for i in range(len(pts)):
            (ax, ay), (bx, by) = pts[i], pts[(i + 1) % len(pts)]
            self.line("F.Fab", ax, ay, bx, by)
        if silk:
            o = SILK_OFF
            self.silk_segment(x1 - o, y1 - o, x2 + o, y1 - o)
            self.silk_segment(x1 - o, y2 + o, x2 + o, y2 + o)
            self.silk_segment(x1 - o, y1 - o, x1 - o, y2 + o)
            self.silk_segment(x2 + o, y1 - o, x2 + o, y2 + o)

    def courtyard(self, x1, y1, x2, y2, excess):
        f = lambda v, d: (math.floor(v * 100 + 1e-6) / 100) if d < 0 else (math.ceil(v * 100 - 1e-6) / 100)
        self.cy = (f(x1 - excess, -1), f(y1 - excess, -1), f(x2 + excess, 1), f(y2 + excess, 1))
        self.rect("F.CrtYd", *self.cy)

    def extent(self, body):
        xs = [body[0], body[2]] + [v for b in self.copper_boxes() for v in (b[0], b[2])]
        ys = [body[1], body[3]] + [v for b in self.copper_boxes() for v in (b[1], b[3])]
        return min(xs), min(ys), max(xs), max(ys)

    def pin1_dot(self, x, y, rad=0.1):
        self.circle("F.SilkS", x, y, rad, w=SILK_W, fill=True)

    # ---- output
    def prop(self, name, value, x=0, y=0, layer="F.Fab", hide=True, size=1.0):
        return ('\t(property %s %s\n\t\t(at %s %s 0)\n\t\t(layer %s)\n%s\t\t(uuid %s)\n\t\t(effects\n\t\t\t(font\n\t\t\t\t(size %s %s)\n'
                '\t\t\t\t(thickness %s)\n\t\t\t)\n\t\t)\n\t)') % (q(name), q(value), fmt(x), fmt(y), q(layer),
                                                                  "\t\t(hide yes)\n" if hide else "", q(self.uid()),
                                                                  fmt(size), fmt(size), fmt(r(size * 0.15, 3)))

    def write(self, text_size=1.0, fab_ref=(0, 0), ref_y=None):
        cx1, cy1, cx2, cy2 = self.cy
        out = ['(footprint %s' % q(self.name), '\t(version 20260206)', '\t(generator "mca_fpgen")',
               '\t(generator_version "10.0")', '\t(layer "F.Cu")', '\t(descr %s)' % q(self.descr), '\t(tags %s)' % q(self.tags)]
        # silkscreen reference: never below the boards' minimum text (0.8 mm high, 0.15 mm thick) - 1.0 mm as KiCad's stock footprints
        ref_size = max(1.0, text_size)
        out.append(self.prop("Reference", "REF**", 0, r(cy1 - 0.2 - ref_size / 2) if ref_y is None else ref_y, "F.SilkS", False, ref_size))
        out.append(self.prop("Value", self.name, 0, r(cy2 + 0.2 + text_size / 2), "F.Fab", False, text_size))
        out.append(self.prop("Datasheet", self.datasheet))
        out.append(self.prop("Description", self.description))
        out.append(self.prop("LandPatternVerified", getattr(self, "verified", None) or VERIFIED.format(src=self.source)))
        out.append(self.prop("FootprintSource", self.source))
        out.append('\t(attr %s)' % self.attr)
        out.append('\t(duplicate_pad_numbers_are_jumpers no)')
        fab_size = min(1.0, max(0.2, r(0.25 * min(cx2 - cx1, cy2 - cy1), 2)))
        self.text("F.Fab", "${REFERENCE}", fab_ref[0], fab_ref[1], fab_size)
        out += self.items
        out += [p for _, p, _ in self.pads]
        out += self.zones
        out.append('\t(embedded_fonts no)')
        out.append(')')
        d = os.path.join(LIB, self.lib + ".pretty")
        os.makedirs(d, exist_ok=True)
        path = os.path.join(d, self.name + ".kicad_mod")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write("\n".join(out) + "\n")
        return path



# =====================================================================================================================
# 1. SparkFun GNSS Receiver Breakout MAX-M10S (Qwiic), GPS-18037, plugged into two 2.54 mm socket strips.
#    Source: SparkFun Eagle board file v10 "Hardware/SparkFun u-blox GNSS MAX-M10S.brd" in the GitHub repository
#    sparkfun/SparkFun_u-blox_MAX-M10S (read 2026-11-26: outline wires on layer 20, element placements, package pads).
#    Breakout frame (mm, top view, y UP, origin = bottom-left corner of the 38.10 x 30.48 board):
#      J5 1x08 at x = 1.27, pins 1..8 at y = 24.13 - 2.54 (n - 1)   (GND, 3V3, SAFE, TXO, RXI, PPS, INT, RESET)
#      J3 1x04 at y = 29.21, pins 1..4 at x = 22.86 - 2.54 (k - 1)  (GND, 3V3, SDA, SCL)
#      header drill 1.016, pad 1.88; four 3.302 mm holes at (2.54, 2.54) (35.56, 2.54) (2.54, 27.94) (35.56, 27.94)
#      edge-launch SMA centred at y = 15.24 on the right edge, reaching about 6.1 mm past it (SparkFun's "1.74 in"
#      overall length, hookup guide; derived).
#    The breakout sits component side UP on male headers soldered into J5/J3, plugged into female socket strips here
#    (sockets: one 1x8 and one 1x4, 2.54 mm, about 8.5 mm tall; not separate schematic parts, listed in README).
#    KiCad frame: origin = J5 pin 1, x right, y down:  x = x_b - 1.27,  y = 24.13 - y_b.
#    Symbol pins 1-8 = J5 pins 1-8, symbol pins 9-12 = J3 pins 1-4 (lib/src/mca_io.toml).
#    Courtyard: only around the socket strips and the four standoff holes, so low parts (<= 6 mm, see the
#    User.Comments note) may sit under the breakout. The breakout outline and SMA are drawn on F.Fab.
# =====================================================================================================================
GPS = dict(pitch=2.54, drill=1.0, pad=1.7, hole=3.2, board_w=38.10, board_h=30.48, sma_reach=6.1, sma_half=3.2,
           sma_y=15.24, j5_x=1.27, j5_y1=24.13, j3_y=29.21, j3_x1=22.86,
           holes=((2.54, 2.54), (35.56, 2.54), (2.54, 27.94), (35.56, 27.94)))


def gps_breakout():
    t = GPS
    src = ("SparkFun Eagle board file v10, SparkFun u-blox GNSS MAX-M10S.brd (github sparkfun/SparkFun_u-blox_MAX-M10S), "
           "read 2026-11-26")
    f = FP("mca_io", "SparkFun_GPS-18037_Sockets",
           "SparkFun GPS-18037 MAX-M10S breakout on two 2.54 mm female socket strips (1x8 J5 along its left edge, "
           "1x4 J3 along its top edge, at right angles), component side up. Four NPTH 3.2 mm holes for M3 nylon "
           "standoffs under the breakout's own holes. Low parts only under the breakout (<= 6 mm). " + src,
           "GPS GNSS breakout socket SparkFun MAX-M10S", src,
           "https://github.com/sparkfun/SparkFun_u-blox_MAX-M10S", "SparkFun MAX-M10S breakout on sockets",
           attr="through_hole")
    f.verified = "YES - pad positions from SparkFun's board file v10 (Eagle .brd), 2026-11-26; socket strips not chosen"
    X = lambda xb: xb - t["j5_x"]
    Y = lambda yb: t["j5_y1"] - yb
    p = t["pitch"]
    for n in range(8):
        f.tht(str(n + 1), X(t["j5_x"]), Y(t["j5_y1"] - p * n), t["pad"], t["drill"], "rect" if n == 0 else "circle")
    for k in range(4):
        f.tht(str(9 + k), X(t["j3_x1"] - p * k), Y(t["j3_y"]), t["pad"], t["drill"], "rect" if k == 0 else "circle")
    for hx, hy in t["holes"]:
        f.npth(X(hx), Y(hy), t["hole"])
    # breakout outline and SMA on F.Fab
    bx1, by1, bx2, by2 = X(0), Y(t["board_h"]), X(t["board_w"]), Y(0)
    f.rect("F.Fab", bx1, by1, bx2, by2)
    sy = Y(t["sma_y"])
    f.rect("F.Fab", bx2, sy - t["sma_half"], bx2 + t["sma_reach"], sy + t["sma_half"])
    f.text("F.Fab", "SMA", bx2 + 1.0, sy, 0.8)
    f.text("Cmts.User", "GPS breakout above: parts here <= 6 mm tall", (bx1 + bx2) / 2, (by1 + by2) / 2 + 3.0, 1.0)
    f.text("Cmts.User", "SparkFun MAX-M10S on 8.5 mm sockets", (bx1 + bx2) / 2, (by1 + by2) / 2 + 5.0, 1.0)
    # silk: socket strip outlines
    f.rect("F.SilkS", -1.35, -1.35, 1.35, p * 7 + 1.35)
    f.rect("F.SilkS", X(t["j3_x1"] - 3 * p) - 1.35, Y(t["j3_y"]) - 1.35, X(t["j3_x1"]) + 1.35, Y(t["j3_y"]) + 1.35)
    f.line("F.SilkS", bx1, by1, bx2, by1)
    # courtyards: sockets (body 2.54 wide + 0.5 excess) and the standoff holes (M3 nylon nut/standoff 5.5 mm AF -> d 6.5)
    rects = [(-1.27, -1.27, 1.27, p * 7 + 1.27),
             (X(t["j3_x1"] - 3 * p) - 1.27, Y(t["j3_y"]) - 1.27, X(t["j3_x1"]) + 1.27, Y(t["j3_y"]) + 1.27)]
    for hx, hy in t["holes"]:
        rects.append((X(hx) - 3.25, Y(hy) - 3.25, X(hx) + 3.25, Y(hy) + 3.25))
    rr = lambda v, up: (math.ceil(v * 100 - 1e-6) / 100) if up else (math.floor(v * 100 + 1e-6) / 100)
    merged = []
    for x1, y1, x2, y2 in rects:
        merged.append((rr(x1 - 0.5, 0), rr(y1 - 0.5, 0), rr(x2 + 0.5, 1), rr(y2 + 0.5, 1)))
    # the J5 strip and the two left standoff courtyards touch: merge overlapping boxes into one outline each
    changed = True
    while changed:
        changed = False
        for i in range(len(merged)):
            for j in range(i + 1, len(merged)):
                a, b = merged[i], merged[j]
                if a[0] <= b[2] and b[0] <= a[2] and a[1] <= b[3] and b[1] <= a[3]:
                    merged[i] = (min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3]))
                    del merged[j]
                    changed = True
                    break
            if changed:
                break
    for m in merged:
        f.rect("F.CrtYd", *m)
    f.cy = (min(m[0] for m in merged), min(m[1] for m in merged), max(m[2] for m in merged), max(m[3] for m in merged))
    return f.write(text_size=1.0, fab_ref=((bx1 + bx2) / 2, (by1 + by2) / 2))


# =====================================================================================================================
# 2. Industrial Fiber Optics IF-E93 green LED in its connector-less POF housing.
#    Source: IF-E93 data sheet rev 1/18, page 3, Figure 5 "Case outline" (maker's sheet as hosted at
#    static.datasheets.com/doc/28381051-industrial-fiber-optics-if-e93-ds.pdf; i-fiberoptics.com returned 404),
#    read 2026-11-26 at 400 dpi. Dimensions used (mm, MIN-MAX):
#      leads: square F x H = 0.43-0.58 (diagonal 0.82 max), on a 2.54 circle (G, "REF 5X"), i.e. 2.54 apart
#      positioning feet: D = 1.52-1.63 diameter, W = 5.08 apart, N = 2.54 ahead of the lead row (toward the nut)
#      screw tab: Q = 3.05-3.30 hole, J = 7.62 behind the feet, tab width V = 7.49-7.75
#      housing: length behind the feet X = 10.10-10.68, height C = 9.91-10.41, fibre axis S = 6.98 above the seat,
#      nut/housing width B = 8.64-9.14, overall length nut tip to tab A = 23.24-25.27, lead length K >= 9.0
#      pin 1 cathode, pin 2 anode (bottom view; mirrored here to the top view)
#    Interpretation of letters from a low-resolution scan: the feet/lead/tab spacing (N, W, J) and the overall length
#    (A) are the ones the footprint depends on; check against a real part before ordering the board.
#    KiCad frame (top view): origin between the leads, the nut and fibre point toward -y. Pin 1 (cathode) at +x.
# =====================================================================================================================
IFE = dict(lead_pitch=2.54, lead_drill=1.0, lead_pad=1.8, foot_pitch=5.08, foot_dy=-2.54, foot_drill=1.9,
           tab_dy=5.08, tab_drill=3.0, rear=-2.54 + 10.68, length_max=25.27, nut_half=5.5, body_half=4.6,
           front=-3.6)


def ife93():
    t = IFE
    src = ("Industrial Fiber Optics IF-E93 data sheet rev 1/18, Fig. 5 case outline (copy at static.datasheets.com, "
           "doc 28381051), read 2026-11-26")
    f = FP("mca_io", "IFO_IF-E93_ConnectorLess",
           "Industrial Fiber Optics IF-E93 / IF-E9x connector-less plastic-fibre LED housing, fibre axis parallel to "
           "the board, nut toward -y. Two square leads 2.54 mm apart, two positioning feet (NPTH 1.9) 5.08 apart, "
           "tab hole for an M2.5 screw (NPTH 3.0). Courtyard covers the cinch nut out to the maximum overall length "
           "A = 25.27 mm. " + src,
           "LED fibre optic POF IF-E93 Industrial Fiber Optics", src,
           "https://static.datasheets.com/doc/28381051-industrial-fiber-optics-if-e93-ds.pdf",
           "IF-E93 fibre LED housing", attr="through_hole")
    f.verified = ("PARTLY - hole positions from the maker's Fig. 5 (rev 1/18); letter-to-feature reading of a "
                  "low-resolution scan, check against a real part")
    half = t["lead_pitch"] / 2
    f.tht("1", half, 0, t["lead_pad"], t["lead_drill"], "rect")   # cathode
    f.tht("2", -half, 0, t["lead_pad"], t["lead_drill"])          # anode
    for sx in (-1, 1):
        f.npth(sx * t["foot_pitch"] / 2, t["foot_dy"], t["foot_drill"])
    f.npth(0, t["tab_dy"], t["tab_drill"])
    tip = t["rear"] - t["length_max"]
    # body (housing + tab) and nut on F.Fab
    f.rect("F.Fab", -t["body_half"], t["front"], t["body_half"], t["rear"])
    f.rect("F.Fab", -t["nut_half"] + 0.6, tip, t["nut_half"] - 0.6, t["front"])
    f.line("F.Fab", 0, tip - 2.0, 0, tip)
    f.text("F.Fab", "fibre", 1.2, tip - 1.0, 0.8)
    f.text("F.Fab", "K", half, 1.6, 0.8)
    # silk: housing outline only (the nut is above the board)
    o = SILK_OFF
    f.silk_segment(-t["body_half"] - o, t["front"] - o, t["body_half"] + o, t["front"] - o)
    f.silk_segment(-t["body_half"] - o, t["rear"] + o, t["body_half"] + o, t["rear"] + o)
    f.silk_segment(-t["body_half"] - o, t["front"] - o, -t["body_half"] - o, t["rear"] + o)
    f.silk_segment(t["body_half"] + o, t["front"] - o, t["body_half"] + o, t["rear"] + o)
    f.courtyard(-t["nut_half"], tip, t["nut_half"], t["rear"], 0.25)
    return f.write(text_size=1.0, fab_ref=(0, (t["front"] + t["rear"]) / 2 + 1.5), ref_y=t["rear"] + 1.2)


ALL = [gps_breakout, ife93]

if __name__ == "__main__":
    for fn in ALL:
        print(os.path.relpath(fn(), ROOT))
