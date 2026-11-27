"""Fit report: does each region (and each board) hold the parts assigned to it? Pure Python, unit-tested.

Utilisation = summed courtyard area of the parts assigned to a region / the region's usable area (its box inside
the edge keep-clear, minus reserved boxes and mounting-hole keep-outs). Courtyard area already includes the
IPC courtyard margin, but not routing space. Rough guide used in the report [rule of thumb, not a standard]:
<= 45 % comfortable, 45-65 % tight but routable with care, > 65 % likely needs the bottom side or more area.
"""

from __future__ import annotations

import re

from packing import Box, area, intersect  # noqa: F401  (populate.py puts tools/pcbgen on sys.path)

COMFORTABLE, TIGHT = 0.45, 0.65

_PASSIVE = re.compile(r"^(R|C|L)_(0201|0402|0603|0805)_|^R_Array_Convex_4x0402")
_SMALL_IC_LIBS = ("Package_TO_SOT_SMD", "Package_SON", "Package_DFN_QFN", "Package_SO", "Package_CSP",
                  "Package_BGA", "Diode_SMD", "Crystal", "Oscillator", "Inductor_SMD", "ws_rf", "ws_power")
SMALL_IC_MAX_AREA = 20.0  # mm² of courtyard (SOT-23-6 ~ 13, TSSOP-8 ~ 22, SOIC-8 ~ 27)


def bottom_eligible(fpid: str, crtyd_area: float, in_rf_region: bool) -> bool:
    """May this part move to L8? docs/15 §13: L8 carries passives and small ICs only (second reflow); §2.1: no RF
    on L8, so nothing in an RF strip or cell region moves; §12: production test points belong on L8."""
    if in_rf_region or ":" not in fpid:
        return False
    lib, name = fpid.split(":", 1)
    if lib in ("Resistor_SMD", "Capacitor_SMD", "Inductor_SMD") and _PASSIVE.match(name):
        return True
    if lib == "TestPoint":
        return True
    return lib in _SMALL_IC_LIBS and crtyd_area <= SMALL_IC_MAX_AREA


def usable_area(region: Box, board_inner: Box, obstacles: list[Box]) -> float:
    """Area of the region inside the board keep-clear, minus obstacle boxes (overlaps between obstacles are
    counted once by rasterising on a 0.5 mm grid)."""
    r = intersect(region, board_inner)
    if r is None:
        return 0.0
    obs = [o for o in (intersect(o, r) for o in obstacles) if o is not None]
    if not obs:
        return area(r)
    step = 0.5
    nx = max(1, int(round((r[2] - r[0]) / step)))
    ny = max(1, int(round((r[3] - r[1]) / step)))
    free = 0
    for j in range(ny):
        y = r[1] + (j + 0.5) * step
        row = [o for o in obs if o[1] <= y < o[3]]
        for i in range(nx):
            x = r[0] + (i + 0.5) * step
            if not any(o[0] <= x < o[2] for o in row):
                free += 1
    return free * step * step


def verdict(util: float) -> str:
    if util <= COMFORTABLE:
        return "comfortable"
    if util <= TIGHT:
        return "tight"
    return "overfull"


def region_rows(regions: list[dict], parts: list[dict], board_inner: Box, obstacles: list[Box]) -> list[dict]:
    """``parts``: dicts with region, area, bottom_ok, placed_region (where it actually landed), skipped."""
    rows = []
    for r in regions:
        mine = [p for p in parts if p["region"] == r["id"]]
        placed = [p for p in mine if not p.get("skipped")]
        usable = usable_area(r["box"], board_inner, obstacles)
        a = sum(p["area"] for p in placed)
        movable = sum(p["area"] for p in placed if p["bottom_ok"])
        rows.append({
            "id": r["id"], "label": r["label"], "box": r["box"], "usable_mm2": round(usable, 1),
            "parts": len(placed), "skipped": len(mine) - len(placed), "courtyard_mm2": round(a, 1),
            "util": round(a / usable, 3) if usable else None,
            "bottom_movable_mm2": round(movable, 1),
            "util_top_after_move": round((a - movable) / usable, 3) if usable else None,
            "spilled_out": sorted(p["ref"] for p in placed if p.get("placed_region") not in (None, r["id"])),
            "verdict": verdict(a / usable) if usable else ("empty" if not placed else "no usable area"),
        })
    return rows
