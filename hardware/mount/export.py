#!/usr/bin/env python3
"""Export flat patterns (DXF + SVG, true size) and the assembly pictures.

For each plate part:
  flat/<part>.dxf   layers: CUT (outline and holes), BEND (bend lines), ENGRAVE (scale, numbers, marks)
  flat/<part>.svg   same, true millimetres: cut in black, bend lines red dashed, engraving blue
The cut outline comes from OpenSCAD (projection() of the flat part, view="flat");
the bend lines from the flat-pattern data OpenSCAD echoes (view="dump").
Each DXF is then read back into OpenSCAD (layer CUT) and its size compared.
Standard library only.  Run:  python3 export.py [--no-pictures]
"""
import os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCAD = os.path.join(HERE, "mount.scad")
WORK = os.path.join(HERE, "work")
FLAT = os.path.join(HERE, "flat")
PICS = os.path.join(HERE, "pictures")
OS = ["flatpak", "run", "--filesystem=" + os.path.dirname(os.path.dirname(HERE)), "org.openscad.OpenSCAD"]
PARTS = ["boxplate", "trunnion_r", "trunnion_l", "cheek_r", "cheek_l", "saddle", "clamp", "wallsaddle",
         "clip", "shield", "arm", "post", "platform"]
ENGRAVED = {"trunnion_r", "trunnion_l", "cheek_r", "cheek_l", "saddle"}
MIRRORED = {"trunnion_r", "cheek_l"}            # must match flat_mirror() in mount.scad
BASE = {"trunnion_l": "trunnion_r", "cheek_l": "cheek_r"}

def scad(out, defs, src=SCAD):
    cmd = OS + ["-o", out]
    for d in defs:
        cmd += ["-D", d]
    r = subprocess.run(cmd + [src], capture_output=True, text=True)
    bad = [l for l in r.stderr.splitlines() if "WARNING" in l or "ERROR" in l]
    if r.returncode != 0 or bad:
        print("OpenSCAD trouble for", out, *bad[:5], sep="\n  ")
    return r

def dxf_entities(path, layer):
    txt = open(path).read().split("\n")
    pairs = [(txt[i].strip(), txt[i+1].strip()) for i in range(0, len(txt) - 1, 2)]
    ents, cur, inside = [], None, False
    for code, val in pairs:
        if code == "2" and val == "ENTITIES":
            inside = True; continue
        if not inside:
            continue
        if code == "0":
            if cur:
                ents.append(cur)
            cur = None if val in ("ENDSEC", "EOF") else [(code, val)]
            if val == "ENDSEC":
                inside = False
            continue
        if cur is not None:
            cur.append((code, layer if code == "8" else val))
    return ents

def bbox_of_entities(ents):
    xs, ys = [], []
    for e in ents:
        for c, v in e:
            if c in ("10", "11"): xs.append(float(v))
            if c in ("20", "21"): ys.append(float(v))
    return min(xs), max(xs), min(ys), max(ys)

def read_flats():
    dump = os.path.join(WORK, "dump.echo")
    scad(dump, ['view="dump"'])
    flats = {}
    for line in open(dump):
        m = re.match(r'ECHO: "FLAT\|(.*)"\s*$', line.strip())
        if m:
            f = m.group(1).split("|")
            flats[f[0]] = eval(f[4])
    return flats

def main(pictures=True):
    os.makedirs(WORK, exist_ok=True); os.makedirs(FLAT, exist_ok=True); os.makedirs(PICS, exist_ok=True)
    bends = read_flats()
    report = []
    for p in PARTS:
        cut_dxf = os.path.join(WORK, p + "-cut.dxf"); cut_svg = os.path.join(WORK, p + "-cut.svg")
        scad(cut_dxf, ['view="flat"', f'part="{p}"']); scad(cut_svg, ['view="flat"', f'part="{p}"'])
        eng_ents, eng_svg = [], None
        if p in ENGRAVED:
            e_dxf = os.path.join(WORK, p + "-eng.dxf"); eng_svg = os.path.join(WORK, p + "-eng.svg")
            scad(e_dxf, ['view="engrave"', f'part="{p}"']); scad(eng_svg, ['view="engrave"', f'part="{p}"'])
            eng_ents = dxf_entities(e_dxf, "ENGRAVE")
        cut_ents = dxf_entities(cut_dxf, "CUT")
        sgn = -1 if p in MIRRORED else 1
        blines = [((b[0][0], sgn*b[0][1]), (b[1][0], sgn*b[1][1]), b[2]) for b in bends[BASE.get(p, p)]]
        # --- DXF with three layers
        lines = ["0", "SECTION", "2", "TABLES", "0", "TABLE", "2", "LAYER", "70", "3"]
        for name, col in (("CUT", 7), ("BEND", 1), ("ENGRAVE", 5)):
            lines += ["0", "LAYER", "2", name, "70", "0", "62", str(col), "6", "DASHED" if name == "BEND" else "CONTINUOUS"]
        lines += ["0", "ENDTAB", "0", "ENDSEC", "0", "SECTION", "2", "ENTITIES"]
        for e in cut_ents + eng_ents:
            lines += [x for cv in e for x in cv]
        for a, b, ang in blines:
            lines += ["0", "LINE", "8", "BEND", "10", f"{a[0]:.3f}", "20", f"{a[1]:.3f}", "11", f"{b[0]:.3f}", "21", f"{b[1]:.3f}"]
        lines += ["0", "ENDSEC", "0", "EOF"]
        out_dxf = os.path.join(FLAT, p + ".dxf")
        open(out_dxf, "w").write("\n".join(lines) + "\n")
        # --- SVG: true size, y flipped like OpenSCAD's own export
        x0, x1, y0, y1 = bbox_of_entities(cut_ents)
        pad = 5
        vb = (x0 - pad, -(y1 + pad), (x1 - x0) + 2*pad, (y1 - y0) + 2*pad)
        def paths(svgfile):
            return re.findall(r'<path d="(.*?)"', open(svgfile).read(), re.S) if svgfile else []
        body = [f'<path d="{d}" fill="none" stroke="black" stroke-width="0.25"/>' for d in paths(cut_svg)]
        body += [f'<path d="{d}" fill="blue" stroke="none"/>' for d in paths(eng_svg)]
        for a, b, ang in blines:
            body.append(f'<line x1="{a[0]:.3f}" y1="{-a[1]:.3f}" x2="{b[0]:.3f}" y2="{-b[1]:.3f}" stroke="red" '
                        f'stroke-width="0.35" stroke-dasharray="4,2"/>')
            maj = 1 if sum(1 if bb[2] > 0 else -1 for bb in blines) >= 0 else -1
            up = "away from you (this face outside)" if ang * maj > 0 else "toward you (this face inside)"
            body.append(f'<text x="{a[0] + 1.5:.2f}" y="{-(a[1] + b[1])/2:.2f}" font-size="3.5" fill="red" '
                        f'font-family="sans-serif">bend {abs(ang):g} {up}</text>')
        note = (f'{p}: true size, millimetres. Black = cut, red dashed = bend line (centre of the bend), '
                f'blue = engrave. Seen from the face outside the bends.')
        body.append(f'<text x="{vb[0] + 1:.1f}" y="{vb[1] + 3.5:.1f}" font-size="3" font-family="sans-serif">{note}</text>')
        svg = (f'<?xml version="1.0" standalone="no"?>\n<svg width="{vb[2]:.2f}mm" height="{vb[3]:.2f}mm" '
               f'viewBox="{vb[0]:.3f} {vb[1]:.3f} {vb[2]:.3f} {vb[3]:.3f}" xmlns="http://www.w3.org/2000/svg" version="1.1">\n'
               + "\n".join(body) + "\n</svg>\n")
        out_svg = os.path.join(FLAT, p + ".svg")
        open(out_svg, "w").write(svg)
        # --- verify: read the merged DXF back into OpenSCAD, CUT layer only, and compare its size
        vscad = os.path.join(WORK, "verify.scad")
        open(vscad, "w").write(f'import("{out_dxf}", layer = "CUT");\n')
        vsvg = os.path.join(WORK, p + "-verify.svg")
        scad(vsvg, [], src=vscad)
        m = re.search(r'viewBox="([-\d.]+) ([-\d.]+) ([-\d.]+) ([-\d.]+)"', open(vsvg).read()) if os.path.exists(vsvg) else None
        rb = (float(m.group(3)), float(m.group(4))) if m else None
        n_cut = len(cut_ents); n_eng = len(eng_ents)
        report.append((p, os.path.getsize(out_dxf), os.path.getsize(out_svg), n_cut, len(blines), n_eng,
                       x1 - x0, y1 - y0, rb))
    with open(os.path.join(FLAT, "flat-files-check.txt"), "w") as fh:
        fh.write("part, dxf bytes, svg bytes, cut lines, bend lines, engrave lines, width mm, height mm, "
                 "size when the DXF is read back into OpenSCAD (whole mm)\n")
        for r in report:
            fh.write(", ".join(str(x if not isinstance(x, float) else round(x, 1)) for x in r) + "\n")
            print(r)
    if pictures:
        views = [("assembly-40-front-left.png", 40, "0,0,0,62,0,215,0", "true"),
                 ("assembly-40-rear-right.png", 40, "0,0,0,60,0,35,0", "false"),
                 ("assembly-40-side.png", 40, "0,0,0,90,0,270,0", "false"),
                 ("assembly-40-views.png", 40, "0,0,0,80,0,250,0", "true"),
                 ("assembly-20-side.png", 20, "0,0,0,90,0,270,0", "false"),
                 ("assembly-70-side.png", 70, "0,0,0,90,0,270,0", "false"),
                 ("assembly-70-rear-right.png", 70, "0,0,0,60,0,35,0", "false")]
        for fn, el, cam, sv in views:
            defs = [f"elev={el}", f"show_views={sv if 'views' in fn else 'false'}"]
            cmd_extra = ["--imgsize=1200,1000", "--autocenter", "--viewall", f"--camera={cam}"]
            r = subprocess.run(OS + ["-o", os.path.join(PICS, fn)] + cmd_extra +
                               sum([["-D", d] for d in defs], []) + [SCAD], capture_output=True, text=True)
            print(fn, r.returncode)

if __name__ == "__main__":
    main(pictures="--no-pictures" not in sys.argv)
