"""Exports of the placed I/O board for people without KiCad, and for the mechanical model.

    python3 -m tools.pcbgen.exports io-board        (from the hardware/ folder; tools/build.sh runs it)

Writes into hardware/io-board/exports/:
  io-board-placement-front.pdf/.svg  front (component side, as seen from behind on the tray): outline, every top part's
                                     outline with its reference, courtyards, zones and keep-outs
  io-board-placement-back.pdf/.svg   the back, MIRRORED so it reads as seen from the back (the tray side): the small
                                     parts on the back with their references and the back keep-outs
  io-board-3d-top.png / -3d-bottom.png  KiCad 3D renders (parts without a 3D model show as bare pads: the GPS
                                     breakout and the IF-E93 sources)
  io-board.step                      STEP of the board with the stock 3D models KiCad has
  io-board-mech.csv                  outline, holes, every part (board AND tray coordinates, side, height), the
                                     fibre exits and the tray notch, for updating hardware/layout/head-layout.scad
Written at layout start (2026-11-26); front/back drawings, tray coordinates and the fibre rows added the same day
with the two-sided placement.
"""
from __future__ import annotations

import csv
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(REPO, "tools"))
sys.path.insert(0, HERE)

# where the board sits on the tray (hardware/layout/head-layout.scad: "I/O board + GPS" x 10..105, z -141.5..-44.5,
# seen from behind; tray rear face at Y = -69, parts stand off it toward -Y)
TRAY_X0, TRAY_Z_TOP = 10.0, -44.5
STANDOFF = 6.0  # M3 standoffs under the board (tools/pcbgen/twoside.py STANDOFF_H)
BOARD_T = 1.6


def tray_xz(x: float, y: float) -> tuple[float, float]:
    return (round(TRAY_X0 + x, 2), round(TRAY_Z_TOP - y, 2))


def kcli(args):
    from schgen import kicad
    return kicad.run(args, check=False)


def inside(pcb: str, out_csv: str) -> int:
    import pcbnew
    import floorplan
    import twoside
    b = pcbnew.LoadBoard(pcb)
    fd = floorplan.io_board()
    bb = b.GetBoardEdgesBoundingBox()
    cols = ["kind", "ref", "value", "footprint", "side", "x", "y", "rot", "x0", "y0", "x1", "y1", "tray_x", "tray_z",
            "tray_x0", "tray_z0", "tray_x1", "tray_z1", "height", "above_tray_low", "above_tray_high", "height_source",
            "exit", "note"]

    def row(**kw):
        r = {k: "" for k in cols}
        r.update(kw)
        if r["x0"] != "":
            tx0, tz0 = tray_xz(r["x0"], r["y1"])
            tx1, tz1 = tray_xz(r["x1"], r["y0"])
            r.update(tray_x0=tx0, tray_z0=tz0, tray_x1=tx1, tray_z1=tz1)
        if r["x"] != "":
            r["tray_x"], r["tray_z"] = tray_xz(r["x"], r["y"])
        return r

    mm = pcbnew.ToMM
    rows = [row(kind="outline", x=0, y=0, x0=round(mm(bb.GetLeft()), 2), y0=round(mm(bb.GetTop()), 2),
                x1=round(mm(bb.GetRight()), 2), y1=round(mm(bb.GetBottom()), 2), height=BOARD_T,
                above_tray_low=STANDOFF, above_tray_high=STANDOFF + BOARD_T, height_source="board thickness",
                note="board coordinates: origin top-left, x right, y down, seen from the component side = from behind "
                     "on the tray. tray_x = 10 + x, tray_z = -44.5 - y (head-layout.scad). above_tray = distance from "
                     "the tray's rear face (Y -69) toward the back of the box")]
    for fp in sorted(b.GetFootprints(), key=lambda f: f.GetReference()):
        fid = fp.GetFPIDAsString()
        pos = fp.GetPosition()
        fp.BuildCourtyardCaches()
        back = fp.IsFlipped()
        cy = fp.GetCourtyard(pcbnew.B_CrtYd if back else pcbnew.F_CrtYd)
        cb = cy.BBox() if cy.OutlineCount() else fp.GetBoundingBox(False)
        ref = fp.GetReference()
        h, src = twoside.height_of(fid)
        if ref.startswith("H") and fid.startswith("MountingHole"):
            kind, side, lo, hi = "hole", "both", 0.0, STANDOFF + BOARD_T
            src = "M3 hole, 6 mm standoff under it" + ("; H1 = earth-bonding point (run-32 lug)" if ref == "H1" else "")
        elif back:
            kind, side, lo, hi = "part", "back", round(STANDOFF - h, 2), STANDOFF
        else:
            kind, side, lo, hi = "part", "top", STANDOFF + BOARD_T, round(STANDOFF + BOARD_T + h, 2)
        note, ex = "", ""
        if ref.startswith("J"):
            note = "plug; mating face out of the " + ("top (alley) edge" if fp.GetOrientationDegrees() == 0 else
                                                       "left edge")
        if fid.startswith("mca_io:IFO"):
            note = "fibre light source; nut tip = where the fibre leaves"
            ex = "board +y (down the board) = tray -z (toward the tray's bottom edge)"
        if fid.startswith("mca_io:SparkFun"):
            note = "GPS breakout on sockets (box = sockets and standoffs); body in row U401-breakout"
        rows.append(row(kind=kind, ref=ref, value=fp.GetValue(), footprint=fid, side=side,
                        x=round(mm(pos.x), 2), y=round(mm(pos.y), 2), rot=round(fp.GetOrientationDegrees(), 1),
                        x0=round(mm(cb.GetLeft()), 2), y0=round(mm(cb.GetTop()), 2), x1=round(mm(cb.GetRight()), 2),
                        y1=round(mm(cb.GetBottom()), 2), height=h, above_tray_low=lo, above_tray_high=hi,
                        height_source=src, exit=ex, note=note))
    # GPS breakout body (turned 180 degrees): outline x -36.83..1.27, y -24.13..6.35 from its origin; SMA to -x
    g = fd["gps"]
    gx, gy = g["at"]
    rows.append(row(kind="body", ref="U401-breakout", value="SparkFun GPS-18037 board + SMA", side="top",
                    x=gx, y=gy, rot=180, x0=round(gx - 36.83 - 6.1, 2), y0=round(gy - 24.13, 2), x1=round(gx + 1.27, 2),
                    y1=round(gy + 6.35, 2), height=16.0, above_tray_low=round(STANDOFF + BOARD_T + 11.0, 2),
                    above_tray_high=round(STANDOFF + BOARD_T + 16.0, 2),
                    height_source="estimate: breakout underside about 11 mm above the board, top of module/SMA 16 mm",
                    exit="SMA points board -x (tray -x); use a right-angle SMA plug turning the lead up (board -y) "
                         "into the cable alley", note="the SMA overhangs 6.1 mm left of the breakout"))
    # fibres: where each leaves its source, where it starts to bend, where it crosses the tray
    fg = fd["fibre"]["geometry"]
    for k, xk in enumerate(fd["fibre"]["xs"]):
        ty = fd["fibre"]["nut_tip_y"]
        rows.append(row(kind="fibre", ref=f"T{k + 1}", value=f"fibre of D4{k + 1}0", side="top", x=xk, y=ty,
                        x0=round(xk - 1.1, 2), y0=ty, x1=round(xk + 1.1, 2), y1=fg["cross_front_y"],
                        height=2.2, above_tray_low=round(fg["axis_above_tray"] - 1.1, 2),
                        above_tray_high=round(fg["axis_above_tray"] + 1.1, 2),
                        height_source="IF-E93 fibre axis 6.98 mm above the board (sheet, dimension S)",
                        exit=f"leaves the nut at y {ty} heading +y; straight to y {fg['bend_start_y']}; bends "
                             f"(R 25) toward the tray; crosses the tray's rear face at y {fg['cross_rear_y']} "
                             f"(tray z {tray_xz(xk, fg['cross_rear_y'])[1]}) and heads forward (+Y, to the nose) "
                             f"by y {fg['forward_y']}",
                        note=f"underside {fg['underside_at_edge']} mm above the board where it passes the bottom edge"))
    n = fd["notch"]
    rows.append(row(kind="tray-notch", ref="NOTCH", value="slot for the five fibres, open to the tray's bottom edge",
                    side="tray", x0=round(n[0] - TRAY_X0, 2), y0=round(TRAY_Z_TOP - n[3], 2),
                    x1=round(n[2] - TRAY_X0, 2), y1=round(TRAY_Z_TOP - n[1], 2),
                    note=f"tray x {n[0]}..{n[2]}, z {n[1]}..{n[3]} (the tray edge is z -155); in board coordinates it "
                         "lies beyond the board's bottom edge"))
    with open(out_csv, "w", newline="", encoding="utf-8") as fh:
        w = csv.DictWriter(fh, fieldnames=cols)
        w.writeheader()
        w.writerows(rows)
    print(f"wrote {out_csv}: {len(rows)} rows")
    return 0


def main(board: str = "io-board") -> int:
    from schgen import kicad
    bdir = os.path.join(REPO, board)
    pcb = os.path.join(bdir, f"{board}.kicad_pcb")
    out = os.path.join(bdir, "exports")
    os.makedirs(out, exist_ok=True)
    for old in ("io-board-placement.pdf", "io-board-placement.svg"):  # layout-start names
        if os.path.exists(os.path.join(out, old)):
            os.remove(os.path.join(out, old))
    views = {"front": ("Edge.Cuts,F.Fab,F.Courtyard,F.SilkS,User.Drawings", []),
             "back": ("Edge.Cuts,B.Fab,B.Courtyard,User.Eco1", ["--mirror"])}
    rc = 0
    for name, (layers, extra) in views.items():
        r = kcli(["pcb", "export", "pdf", "--output", os.path.join(out, f"{board}-placement-{name}.pdf"), "--layers",
                  layers, "--mode-single", "--scale", "0", "--drill-shape-opt", "0", "--sketch-pads-on-fab-layers",
                  *extra, pcb])
        rc |= r.returncode
        r = kcli(["pcb", "export", "svg", "--output", os.path.join(out, f"{board}-placement-{name}.svg"), "--layers",
                  layers, "--mode-single", "--page-size-mode", "2", "--exclude-drawing-sheet", "--drill-shape-opt",
                  "0", "--sketch-pads-on-fab-layers", *extra, pcb])
        rc |= r.returncode
    for side in ("top", "bottom"):
        r = kcli(["pcb", "render", "--output", os.path.join(out, f"{board}-3d-{side}.png"), "--side", side,
                  "--width", "1600", "--height", "1300", "--quality", "basic", "--zoom", "1.0", pcb])
        if r.returncode:
            print(f"  3D render {side} failed (kept going): {r.stderr.strip()[:300]}")
    r = kcli(["pcb", "export", "step", "--output", os.path.join(out, f"{board}.step"), "--subst-models",
              "--force", pcb])
    if r.returncode:
        print(f"  STEP export failed (kept going): {r.stderr.strip()[:300]}")
    r = subprocess.run(kicad.py_cmd() + [os.path.abspath(__file__), "--inside", pcb,
                                         os.path.join(out, f"{board}-mech.csv")], cwd=REPO)
    rc |= r.returncode
    for f in sorted(os.listdir(out)):
        print(f"  export: {os.path.join(board, 'exports', f)} ({os.path.getsize(os.path.join(out, f)) // 1024} kB)")
    return rc


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--inside":
        sys.exit(inside(sys.argv[2], sys.argv[3]))
    sys.exit(main(*(sys.argv[1:2] or [])))
