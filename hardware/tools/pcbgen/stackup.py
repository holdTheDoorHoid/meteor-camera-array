"""Write the physical stackup (and the custom DRC rules file) into the I/O board made by make_board.py.

Copied 2026-11-26 from the owner's wildlife-station tools/pcbgen/stackup.py. Changed: one board (data from
boards.board(): four copper layers since decision 16), REPO is the hardware/ folder, and the custom rules below are
this board's (net-class minimums and separations for routing). System Python,
stdlib only; idempotent (an existing stackup block is replaced).

    python3 tools/pcbgen/stackup.py [--pcb PATH]
"""

from __future__ import annotations

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))  # the hardware/ folder
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(REPO, "tools"))

import boards  # noqa: E402
from schgen import sexpr  # noqa: E402
from schgen.sexpr import S  # noqa: E402

# Custom rules: NOTES-layout-start.md section "Layout rules" explains each one. Net classes come from
# io-board/hierarchy.toml (PWR_HI, PWR, QUIET, SINK). Rules that only make sense for tracks are track-only, so an
# unrouted board passes them and they bite during routing.
DRU = """(version 1)
# Head I/O board custom design rules (two-sided placement, four layers; 2026-11-26). Net classes and their default
# widths are in io-board/hierarchy.toml (written into io-board.kicad_pro); these rules are the MINIMUMS DRC enforces
# and the extra separations. Why each one: io-board/NOTES-placement.md section 7 (routing plan). Track-only rules
# do not bite on an unrouted board; they bite as soon as routing starts.
#
# Layers: F.Cu = parts + signals; In1.Cu = solid ground (one piece, not split); In2.Cu = 12 V areas, V3P3_T, V5A,
# slow signals; B.Cu = small parts (back) + signals.

# KiCad gives a LATER rule priority over an earlier one for the same constraint: general rules first.
# (One rule KiCad cannot parse makes it drop the whole file silently: re-test with a deliberately wrong track after
# every edit; NOTES-placement.md 7 says how.)

# ---- every track: board minimum (also in hierarchy.toml [rules])
(rule "Signal minimum"
  (condition "A.Type == 'track'")
  (constraint track_width (min 0.2mm)))

# ---- 12 V: outdoors, condensation possible -> 0.4 mm from 12 V copper to anything else (IPC-2221 asks 0.1 mm
#      below 30 V); pad gaps inside one package are the package's business (accepted in the build)
(rule "12 V clearance"
  (condition "(A.hasNetclass('PWR_HI') || A.hasNetclass('PWR')) && !B.hasNetclass('PWR_HI') && !B.hasNetclass('PWR') && A.Type == 'track'")
  (constraint clearance (min 0.4mm)))

# ---- main 12 V path: J101 -> F101 -> Q101 -> R102 -> V12 bus -> branch fuses; up to 4.5 A (7.5 A fuse).
#      2.5 mm on 1 oz outer copper is +10 C at 4.5 A (IPC-2221); on the 0.5 oz inner layer use a copper area.
(rule "Main 12 V width (top)"
  (layer "F.Cu")
  (condition "A.hasNetclass('PWR_HI') && A.Type == 'track'")
  (constraint track_width (min 1.5mm) (opt 2.5mm)))
# The back carries NO main 12 V current: the only PWR_HI tracks allowed there are the shunt's Kelvin sense pair
# (R102 inner pad ends -> two vias -> U101 pins 8/9/10, about 0.25 mm) and U101's VBUS pin. Keep them a pair.
(rule "Shunt Kelvin pair (back only)"
  (layer "B.Cu")
  (condition "A.hasNetclass('PWR_HI') && A.Type == 'track'")
  (constraint track_width (min 0.2mm) (max 0.4mm)))
(rule "Main 12 V width (inner: 0.5 oz, twice the width)"
  (layer inner)
  (condition "A.hasNetclass('PWR_HI') && A.Type == 'track'")
  (constraint track_width (min 3.0mm) (opt 5.0mm)))
(rule "Main 12 V vias"
  (condition "A.hasNetclass('PWR_HI') && A.Type == 'via'")
  (constraint via_diameter (min 1.0mm))
  (constraint hole_size (min 0.5mm)))

# ---- 12 V branches (cameras 0.42 A with 1.1 A fuses, heater 0.6 A, switch 1 A, fan, regulators, rain sensor)
# (a net can be in two classes in KiCad 10: V12_IN matches both the PWR_HI and the PWR pattern, so exclude PWR_HI)
(rule "Branch 12 V width"
  (condition "A.hasNetclass('PWR') && !A.hasNetclass('PWR_HI') && A.Type == 'track'")
  (constraint track_width (min 0.6mm) (opt 1.0mm)))

# ---- gate ramps of the camera / heater / fan switches swing 12 V slowly
(rule "Gate ramps"
  (condition "A.hasNetclass('GATE') && A.Type == 'track'")
  (constraint track_width (min 0.25mm) (opt 0.3mm)))

# ---- timing-light sinks (LED_T/E/B/R n, 1.4 uA to 1 mA): 0.6 mm from every other net except ground (the guard
#      ring is ground), and only on the two outer layers next to their parts (no inner-layer runs past 12 V)
(rule "Timing-light sink nodes guarded"
  (condition "A.hasNetclass('SINK') && !B.hasNetclass('SINK') && B.NetName != '' && B.NetName != 'GND' && A.Type == 'track'")
  (constraint clearance (min 0.6mm)))
(rule "Timing-light sinks stay on the outer layers"
  (layer inner)
  (condition "A.hasNetclass('SINK')")
  (constraint disallow track via))

# ---- pulse fan-out (PPS, PPS_BUF, PPS_HUB, PPS_L1, PPS_LED, LED_DRV) and the light meter's quiet 5 V:
#      1 mm from 12 V copper and from the gate ramps; route them over the unbroken ground of In1.Cu
(rule "Quiet nets away from 12 V and gate ramps"
  (condition "A.hasNetclass('QUIET') && (B.hasNetclass('PWR_HI') || B.hasNetclass('PWR') || B.hasNetclass('GATE')) && A.Type == 'track'")
  (constraint clearance (min 1.0mm)))
(rule "Quiet nets width"
  (condition "A.hasNetclass('QUIET') && A.Type == 'track'")
  (constraint track_width (min 0.25mm) (opt 0.3mm)))

"""

MASK_T = 0.01


def stackup_node(cfg: dict) -> list:
    st = cfg["stackup"]
    out = [S("stackup"),
           [S("layer"), "F.SilkS", [S("type"), "Top Silk Screen"]],
           [S("layer"), "F.Paste", [S("type"), "Top Solder Paste"]],
           [S("layer"), "F.Mask", [S("type"), "Top Solder Mask"], [S("thickness"), MASK_T]]]
    for name, kind, t in st["layers"]:
        if kind == "copper":
            out.append([S("layer"), name, [S("type"), "copper"], [S("thickness"), t]])
        else:
            out.append([S("layer"), name, [S("type"), kind], [S("thickness"), t], [S("material"), "FR4"],
                        [S("epsilon_r"), 4.5], [S("loss_tangent"), 0.02]])
    out += [[S("layer"), "B.Mask", [S("type"), "Bottom Solder Mask"], [S("thickness"), MASK_T]],
            [S("layer"), "B.Paste", [S("type"), "Bottom Solder Paste"]],
            [S("layer"), "B.SilkS", [S("type"), "Bottom Silk Screen"]],
            [S("copper_finish"), st["copper_finish"]], [S("dielectric_constraints"), S("no")]]
    return out


def apply(pcb: str | None = None) -> None:
    cfg = boards.board()
    path = pcb or os.path.join(REPO, boards.NAME, f"{boards.NAME}.kicad_pcb")
    with open(path, encoding="utf-8") as fh:
        root = sexpr.parse(fh.read())
    setup = sexpr.find(root, "setup")
    setup[:] = [c for c in setup if not (isinstance(c, list) and c and c[0] == "stackup")]
    setup.insert(1, stackup_node(cfg))
    paper = sexpr.find(root, "paper")
    if paper is not None:
        paper[1:] = ["A4"]
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(sexpr.dumps(root) + "\n")
    dru = os.path.splitext(path)[0] + ".kicad_dru"
    with open(dru, "w", encoding="utf-8") as fh:
        fh.write(DRU)
    print(f"stackup written to {path}; {os.path.basename(dru)} written")


if __name__ == "__main__":
    a = sys.argv[1:]
    apply(a[a.index("--pcb") + 1] if "--pcb" in a else None)
