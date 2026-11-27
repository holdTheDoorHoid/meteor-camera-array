"""Measure the fine-placement goals of the placed head I/O board (no routing needed). Written 2026-11-26.

    python3 -m tools.pcbgen.placecheck io-board        (from the hardware/ folder; tools/build.sh runs it)

Reads the board and writes io-board/build/layout/placement-check.md (and .json). Distances are pad centre to pad
centre in millimetres, straight line unless it says "path" (Manhattan, a fair guess at a routed track). It FAILS
(exit 1) when a measured goal is outside the limit written next to it, so a later change that undoes the fine
placement is caught by the build.
"""
from __future__ import annotations

import json
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
for p in (HERE, os.path.join(REPO, "tools")):
    if p not in sys.path:
        sys.path.insert(0, p)

# goal: (description, limit in mm). Limits are [choice]s that say "next to", not physics.
DECAP_MAX = 8.0  # decoupling capacitor pad to its IC's supply pin (with a via straight into the In1 ground)
SINK_MAX = 12.0  # sink transistor / emitter resistor / trimmer pin to its own light source's cathode
PPS_MAX = 12.0  # first pulse buffer input to the breakout's PPS pin
HOT_MIN = 10.0  # hot part to GPS socket pins and to the sink transistors (README layout rules)
U103_J504_MAX = 15.0
U101_R102_MAX = 10.0
PROP_PS_PER_MM = 6.7  # signal delay on FR4 (about c / 2.1), picoseconds per mm [standard estimate]


def inside(pcb: str, out_md: str) -> int:
    import pcbnew
    import floorplan
    b = pcbnew.LoadBoard(pcb)
    fd = floorplan.io_board()
    fps = {f.GetReference(): f for f in b.GetFootprints()}

    def pad(ref, num):
        for p in fps[ref].Pads():
            if p.GetNumber() == str(num):
                c = p.GetPosition()
                return (pcbnew.ToMM(c.x), pcbnew.ToMM(c.y))
        raise KeyError(f"{ref}.{num}")

    def pads(ref):
        out = []
        for p in fps[ref].Pads():
            if p.GetNumber():
                c = p.GetPosition()
                out.append((p.GetNumber(), (pcbnew.ToMM(c.x), pcbnew.ToMM(c.y)), p.GetNetname()))
        return out

    def side(ref):
        return "back" if fps[ref].IsFlipped() else "top"

    def d(a, b2):
        return math.hypot(a[0] - b2[0], a[1] - b2[1])

    def nearest(ref_a, ref_b, net=None):
        best = None
        for na, pa, neta in pads(ref_a):
            for nb, pb, netb in pads(ref_b):
                if net and (neta != net or netb != net):
                    continue
                v = d(pa, pb)
                best = v if best is None or v < best else best
        return best

    rows, fails = [], []

    def goal(group, what, value, limit, kind="max"):
        ok = value <= limit if kind == "max" else value >= limit
        rows.append((group, what, round(value, 1), f"{'<=' if kind == 'max' else '>='} {limit:g}", "ok" if ok else "FAIL"))
        if not ok:
            fails.append(f"{group}: {what} = {value:.1f} mm (limit {limit:g})")

    # decoupling capacitors at their ICs
    for cap, (ic, pin) in sorted(fd["decap_of"].items()):
        if cap not in fps or ic not in fps:
            continue
        net = None
        for n, p_, nm in pads(ic):
            if n == pin:
                net = nm
        cp = [p_ for n, p_, nm in pads(cap) if nm == net]
        v = min(d(c, pad(ic, pin)) for c in cp) if cp else float("nan")
        limit = 14.0 if ic in ("U401", "J501") or cap in ("C102", "C103") else DECAP_MAX
        goal("decoupling", f"{cap} ({side(cap)}) to {ic} pin {pin} ({side(ic)})", v, limit)
    # timing-light channels: each sink and trimmer next to its own source
    for k in range(1, 6):
        led = f"D4{k}0"
        cath = pad(led, 1)
        goal("timing light", f"Q4{k}0 collector to {led} cathode", d(pad(f"Q4{k}0", 3), cath), SINK_MAX)
        goal("timing light", f"R4{k}1 to Q4{k}0 emitter", nearest(f"R4{k}1", f"Q4{k}0", fps[f"Q4{k}0"].Pads()[1].GetNetname()) or 0, 6.0)
        goal("timing light", f"RV4{k}0 pin 1 (LED_R{k}) to {led} cathode", d(pad(f"RV4{k}0", 1), cath), 25.0)
        goal("timing light", f"TP4{k}0 to {led} cathode", d(pad(f"TP4{k}0", 1), cath), 25.0)
    # pulse fan-out: U305 pin 6 (LED_DRV) to each channel's base resistor; Manhattan path estimate
    drv = pad("U305", 6)
    paths = {}
    for k in range(1, 6):
        r = pad(f"R4{k}0", 1)
        base = pad(f"Q4{k}0", 1)
        paths[k] = abs(drv[0] - r[0]) + abs(drv[1] - r[1]) + abs(r[0] - base[0]) + abs(r[1] - base[1])
    spread_mm = max(paths.values()) - min(paths.values())
    goal("pulse fan-out", "path length spread U305 -> R4n0 -> Q4n0 base, five channels", spread_mm, 40.0)
    # pulse buffers next to the PPS pin
    pps = pad("U401", 6)
    goal("pulse buffers", "U402 input to the breakout's PPS pin", d(pad("U402", 2), pps), PPS_MAX)
    for u in ("U403", "U404", "U405"):
        goal("pulse buffers", f"{u} input to U402 output", d(pad(u, 2), pad("U402", 4)), 12.0)
    # quiet 5 V regulator next to its plug
    goal("quiet 5 V", "U103 output pin to J504 pin 1 (V5A)", d(pad("U103", 1), pad("J504", 1)), U103_J504_MAX)
    # shunt and monitor
    goal("shunt", "U101 IN+ (pin 10) to R102 pad 1", d(pad("U101", 10), pad("R102", 1)), U101_R102_MAX)
    goal("shunt", "U101 IN- (pin 9) to R102 pad 2", d(pad("U101", 9), pad("R102", 2)), U101_R102_MAX)
    # power entry in the order the current flows
    chain = [("J101", 1), ("F101", 1), ("F101", 2), ("Q101", 2), ("Q101", 3), ("D101", 1), ("R102", 1), ("R102", 2)]
    pts = [pad(r, n) for r, n in chain]
    length = sum(abs(a[0] - b2[0]) + abs(a[1] - b2[1]) for a, b2 in zip(pts, pts[1:]))
    goal("power entry", "J101 -> F101 -> Q101 -> D101 -> R102 path", length, 70.0)
    # camera switches beside the 10-way plug, each next to its own output pin
    jpin = {1: 1, 2: 3, 3: 5, 4: 7, 5: 9}
    for n in range(1, 6):
        goal("camera switches", f"Q2{n}0 drain to J210 pin {jpin[n]} (camera C{n})", d(pad(f"Q2{n}0", 3), pad("J210", jpin[n])), 25.0)
    xs = [fps[f"Q2{n}0"].GetPosition().x for n in range(1, 6)]
    goal("camera switches", "switches in channel order C1..C5 left to right (number out of order)",
         float(sum(1 for a, b2 in zip(xs, xs[1:]) if b2 <= a)), 0.0)
    # hot parts away from the GPS sockets and the sinks
    gps_pins = [p_ for n, p_, nm in pads("U401")]
    sinks = [pad(f"Q4{k}0", 3) for k in range(1, 6)]
    for hot in ("Q101", "Q310", "R102", "R103", "R104", "U102", "U103"):
        hp = [p_ for n, p_, nm in pads(hot)]
        goal("hot parts", f"{hot} to the nearest GPS socket pin", min(d(a, g) for a in hp for g in gps_pins), HOT_MIN, "min")
        goal("hot parts", f"{hot} to the nearest sink transistor", min(d(a, s) for a in hp for s in sinks), HOT_MIN, "min")

    # two-sided rules (the same checks populate.py makes when it places): back side, keep-outs, GPS shadow
    import packing
    import twoside
    rules = []
    for ref, f in fps.items():
        fid = f.GetFPIDAsString()
        f.BuildCourtyardCaches()
        cy = f.GetCourtyard(pcbnew.B_CrtYd if f.IsFlipped() else pcbnew.F_CrtYd)
        boxes = [tuple(pcbnew.ToMM(v) for v in (cy.Outline(i).BBox().GetLeft(), cy.Outline(i).BBox().GetTop(),
                                                cy.Outline(i).BBox().GetRight(), cy.Outline(i).BBox().GetBottom()))
                 for i in range(cy.OutlineCount())]
        s = "bottom" if f.IsFlipped() else "top"
        if f.IsFlipped():
            tht_ = any(p.GetAttribute() in (pcbnew.PAD_ATTRIB_PTH, pcbnew.PAD_ATTRIB_NPTH) for p in f.Pads())
            rules += twoside.back_rule_problems(ref, fid, tht_)
        if ref.startswith(("TP", "J", "RV", "F", "D4", "U401", "D103", "JP")) and f.IsFlipped():
            rules.append(f"{ref}: must stay on the top (plugged, adjusted, probed or a fuse)")
        if ref.startswith("H"):
            continue
        for k in fd["keepouts"]:
            if k["side"] in (s, "both") and ref not in k.get("allow", []) and \
                    any(packing.intersect(b2, k["box"]) for b2 in boxes):
                rules.append(f"{ref} ({s}) inside keep-out '{k['label']}'")
        if s == "top" and ref != "U401" and twoside.height_of(fid)[0] > 6.0 and \
                any(packing.intersect(b2, fd["gps"]["box"]) for b2 in boxes):
            rules.append(f"{ref}: taller than 6 mm under the GPS breakout")
    for r in rules:
        fails.append(f"two-sided rule: {r}")
    rows.append(("two-sided rules", "back <= 3 mm and small parts only; serviced parts on top; keep-outs; GPS shadow",
                 len(rules), "= 0", "ok" if not rules else "FAIL"))

    lines = ["# Placement check (fine-placement goals, measured on the board)", "",
             "Generated by tools/pcbgen/placecheck.py. Distances are pad centre to pad centre (mm). The build fails "
             "on any FAIL line.", "",
             "| Group | What | mm | Limit | |", "|---|---|---|---|---|"]
    lines += [f"| {g} | {w} | {v} | {lim} | {ok} |" for g, w, v, lim, ok in rows]
    lines += ["", "## Pulse fan-out path lengths (Manhattan estimate, U305 pin 6 -> R4n0 -> Q4n0 base)", ""]
    for k, v in paths.items():
        lines.append(f"- channel {k}: {v:.1f} mm = {v * PROP_PS_PER_MM / 1000:.2f} ns")
    lines.append(f"- spread {spread_mm:.1f} mm = {spread_mm * PROP_PS_PER_MM / 1000:.2f} ns "
                 f"(at {PROP_PS_PER_MM} ps/mm on FR4)")
    with open(out_md, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")
    with open(os.path.splitext(out_md)[0] + ".json", "w", encoding="utf-8") as fh:
        json.dump({"rows": rows, "fails": fails, "fanout_mm": paths, "spread_mm": spread_mm}, fh, indent=1)
    print("\n".join(lines))
    for f in fails:
        print(f"  PLACEMENT FAIL: {f}")
    return 1 if fails else 0


def main(board: str = "io-board") -> int:
    from schgen import kicad
    pcb = os.path.join(REPO, board, f"{board}.kicad_pcb")
    out = os.path.join(REPO, board, "build", "layout", "placement-check.md")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    return subprocess.run(kicad.py_cmd() + [os.path.abspath(__file__), "--inside", pcb, out], cwd=REPO).returncode


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--inside":
        sys.exit(inside(sys.argv[2], sys.argv[3]))
    sys.exit(main(*(sys.argv[1:2] or [])))
