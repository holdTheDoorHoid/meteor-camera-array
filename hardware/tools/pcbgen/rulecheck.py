"""Prove the board's custom design rules (io-board.kicad_dru) are alive. Written 2026-11-26.

    python3 -m tools.pcbgen.rulecheck io-board        (from the hardware/ folder; tools/build.sh runs it)

Why: KiCad silently ignores the WHOLE custom rules file when one rule in it cannot be parsed (found 2026-11-26: the
layout-start sink rule used ``B.Net != 0`` and no custom rule had ever run). An unrouted board passes DRC either way,
so the normal DRC cannot tell. This copies the board, its project and its rules into io-board/build/rulecheck/,
draws a few deliberately wrong tracks on the copy, runs DRC, and fails unless each rule catches its wrong track (and
the one allowed case stays allowed). The real board is never touched.
"""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(REPO, "tools"))

# (net suffix, layer, x1, y1, x2, y2, width): drawn on the copy; each is wrong in exactly one way
TRACKS = [
    # inside the fibre lanes (x = source x, y 86..90): nothing is placed there on either side by design
    ("LED_T1", "In1_Cu", 30.5, 86.0, 30.5, 90.0, 0.25),   # sink node on an inner layer
    ("V12_IN", "F_Cu", 43.5, 86.0, 43.5, 90.0, 0.5),      # main 12 V thinner than 1.5 mm on the top
    ("V12_IN", "B_Cu", 43.5, 86.0, 43.5, 90.0, 0.3),      # thin main-path net on the back: ALLOWED (Kelvin pair)
    ("PPS", "B_Cu", 56.0, 86.0, 56.0, 90.0, 0.3),         # pulse net ...
    ("V12_RAIN", "B_Cu", 57.0, 86.0, 57.0, 90.0, 0.6),    # ... 0.55 mm from a 12 V branch
    ("LED_E2", "F_Cu", 69.0, 86.0, 69.0, 90.0, 0.25),     # sink node ...
    ("V3P3_T", "F_Cu", 69.7, 86.0, 69.7, 90.0, 0.25),     # ... 0.45 mm from another net
    ("V12_RAIN", "F_Cu", 82.5, 86.0, 82.5, 90.0, 0.4),    # branch 12 V thinner than 0.6 mm
]
EXPECT = {  # rule name -> must appear in the DRC report of the copy
    "Timing-light sinks stay on the outer layers": "items_not_allowed",
    "Main 12 V width (top)": "track_width",
    "Quiet nets away from 12 V and gate ramps": "clearance",
    "Timing-light sink nodes guarded": "clearance",
    "Branch 12 V width": "track_width",
}


def inside(pcb: str) -> int:
    import pcbnew
    b = pcbnew.LoadBoard(pcb)
    nets = {str(n): ni for n, ni in b.GetNetsByName().items()}
    for suffix, layer, x1, y1, x2, y2, w in TRACKS:
        net = next(ni for n, ni in nets.items() if n == suffix or n.endswith("/" + suffix))
        t = pcbnew.PCB_TRACK(b)
        t.SetStart(pcbnew.VECTOR2I(pcbnew.FromMM(x1), pcbnew.FromMM(y1)))
        t.SetEnd(pcbnew.VECTOR2I(pcbnew.FromMM(x2), pcbnew.FromMM(y2)))
        t.SetWidth(pcbnew.FromMM(w))
        t.SetLayer(getattr(pcbnew, layer))
        t.SetNet(net)
        b.Add(t)
    b.Save(pcb)
    sys.stdout.flush()
    os._exit(0)


def main(board: str = "io-board") -> int:
    from schgen import kicad
    src = os.path.join(REPO, board)
    d = os.path.join(src, "build", "rulecheck")
    os.makedirs(d, exist_ok=True)
    for ext in (".kicad_pcb", ".kicad_pro", ".kicad_dru"):
        shutil.copy(os.path.join(src, board + ext), os.path.join(d, "rc" + ext))
    pcb = os.path.join(d, "rc.kicad_pcb")
    subprocess.run(kicad.py_cmd() + [os.path.abspath(__file__), "--inside", pcb], cwd=REPO, capture_output=True)
    # saving from pcbnew rewrites the project file with default net classes: put the real one back before DRC
    shutil.copy(os.path.join(src, board + ".kicad_pro"), os.path.join(d, "rc.kicad_pro"))
    out = os.path.join(d, "drc.json")
    kicad.run(["pcb", "drc", "--format", "json", "--severity-all", "--units", "mm", "-o", out, pcb], check=False)
    with open(out, encoding="utf-8") as fh:
        vs = json.load(fh)["violations"]
    ok = True
    for rule, typ in EXPECT.items():
        hit = any(v["type"] == typ and f"rule '{rule}'" in v["description"] for v in vs)
        print(f"  rule '{rule}': {'catches its wrong track' if hit else 'DOES NOT FIRE'}")
        ok &= hit
    thin_back = [v for v in vs if v["type"] == "track_width" and any("V12_IN] on B.Cu" in i["description"]
                                                                     for i in v["items"])]
    print(f"  thin main-path track on the back (shunt Kelvin pair): {'allowed' if not thin_back else 'FLAGGED'}")
    ok &= not thin_back
    if not ok:
        print("  RULE CHECK FAILED: io-board.kicad_dru is not doing what NOTES-placement.md says (a rule KiCad cannot "
              "parse silently disables the whole file)")
    return 0 if ok else 1


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--inside":
        sys.exit(inside(sys.argv[2]))
    sys.exit(main(*(sys.argv[1:2] or [])))
