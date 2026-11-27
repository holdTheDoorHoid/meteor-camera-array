"""Two-sided placement helpers (pure Python, unit-tested; no KiCad needed).

Written 2026-11-26 for the head I/O board's real placement (decision 16: 95 x 97 mm, small parts on the back, four
copper layers). populate.py uses it when the floor plan says ``two_sided``:

* ``side_of``: which side a footprint goes on. Only small passives and small ICs go on the back; everything a person
  plugs, adjusts or probes, every fuse, every hot part and everything tall stays on the top.
* ``height_of``: the height of a part above its side of the board, with where the figure comes from (also used by
  exports.py). The back faces the aluminium tray, so nothing on the back may be taller than ``BACK_MAX_H``.
* ``place_near``: put one rectangle as close as possible to a target point without touching any obstacle (with a
  gap), inside an allowed box and outside forbidden boxes. This is how the back side is filled: each small part goes
  next to the pins it connects to (decoupling capacitors under their IC, series resistors at the header pin, ...).
* ``net_target``: the point a part should be near, from the pads of the nets it shares with parts already placed
  (supply rails and ground are left out, they connect everywhere).

Everything is an axis-aligned box (x0, y0, x1, y1) in board millimetres, KiCad orientation (y down, seen from the top).
"""

from __future__ import annotations

import math

from packing import EPS, Box, overlaps  # noqa: F401  (populate.py puts tools/pcbgen on sys.path)

BACK_MAX_H = 3.0  # mm: owner's rule for the back side (it faces the tray; see STANDOFF_H)
STANDOFF_H = 6.0  # mm: M3 hex standoffs under the board [choice]; back parts <= 3 mm leave >= 3 mm to the tray

# Height above the board (mm) and the source of the figure. "read" = maker's sheet named; "nominal" = the package
# family's usual maximum; "estimate" = judgement. Mated plugs stand in front of the edge, not higher, unless said.
HEIGHTS = {
    "mca_io:SparkFun_GPS-18037_Sockets": (16.0, "estimate: 8.5 mm socket + 2.5 mm header spacer + 1.6 mm breakout "
                                                "+ SMA/module about 3.5 mm"),
    "mca_io:IFO_IF-E93_ConnectorLess": (10.41, "read: IF-E93 sheet rev 1/18, dimension C max"),
    "Capacitor_THT:CP_Radial_D10.0mm_P5.00mm": (17.5, "read: Panasonic FR, L 16 + 1.5 mm tolerance"),
    "Fuse:Fuseholder_Blade_Mini_Keystone_3568": (16.2, "estimate: holder 7.37 mm (Keystone M65 p42) + MINI fuse "
                                                       "housing 8.8 mm (Littelfuse)"),
    "Fuse:Fuseholder_Littelfuse_Nano2_154x": (3.81, "read: Littelfuse 154 sheet 09/16/20"),
    "Potentiometer_THT:Potentiometer_Bourns_3296W_Vertical": (10.03, "read: Bourns 3296 rev 10/05"),
    "Connector_IDC:IDC-Header_2x20_P2.54mm_Vertical": (9.1, "read: Wurth 61204021621 (mated IDC socket and ribbon "
                                                            "about 15 mm, estimate)"),
    "Connector_Molex:Molex_Mini-Fit_Jr_5569-02A2_2x01_P4.20mm_Horizontal": (13.0, "estimate: drawing not reachable"),
    "Connector_Molex:Molex_Micro-Fit_3.0_43650-0200_1x02_P3.00mm_Horizontal": (8.0, "estimate: drawing not reachable"),
    "Connector_Molex:Molex_Micro-Fit_3.0_43650-0400_1x04_P3.00mm_Horizontal": (8.0, "estimate: drawing not reachable"),
    "Connector_Molex:Molex_Micro-Fit_3.0_43045-0600_2x03_P3.00mm_Horizontal": (11.0, "estimate: drawing not reachable"),
    "Connector_Molex:Molex_Micro-Fit_3.0_43045-0800_2x04_P3.00mm_Horizontal": (11.0, "estimate: drawing not reachable"),
    "Connector_Molex:Molex_Micro-Fit_3.0_43045-1000_2x05_P3.00mm_Horizontal": (11.0, "estimate: drawing not reachable"),
    "TestPoint:TestPoint_Keystone_5005-5009_Compact": (7.0, "estimate"),
    "TestPoint:TestPoint_Pad_D1.5mm": (0.05, "copper pad only"),
    "Package_TO_SOT_SMD:TO-252-2": (2.4, "nominal (JEDEC TO-252 max 2.39)"),
    "Diode_SMD:D_SMA": (2.44, "nominal (JEDEC DO-214AC max 2.44)"),
    "Diode_SMD:D_SOD-123": (1.35, "nominal"),
    "Package_TO_SOT_SMD:SOT-23": (1.12, "nominal (JEDEC TO-236 max 1.12)"),
    "Package_TO_SOT_SMD:SOT-23-5": (1.45, "nominal (SOT-23-5 max 1.45)"),
    "Package_TO_SOT_SMD:SOT-23-6": (1.45, "nominal"),
    "Package_SO:SOIC-14_3.9x8.7mm_P1.27mm": (1.75, "nominal (JEDEC MS-012 max 1.75)"),
    "Package_SO:SOIC-16_3.9x9.9mm_P1.27mm": (1.75, "nominal (JEDEC MS-012 max 1.75)"),
    "Package_SO:SOIC-8-1EP_3.9x4.9mm_P1.27mm_EP2.29x3mm": (1.75, "nominal"),
    "Package_SO:SSOP-8_2.95x2.8mm_P0.65mm": (1.3, "nominal (TI DCT max 1.3)"),
    "Package_SO:TSSOP-10_3x3mm_P0.5mm": (1.1, "nominal (MSOP-10 max 1.1)"),
    "Capacitor_SMD:C_0805_2012Metric_Pad1.18x1.45mm_HandSolder": (1.45, "nominal (0805 MLCC up to 1.45)"),
    "Capacitor_SMD:C_1206_3216Metric_Pad1.33x1.80mm_HandSolder": (1.8, "nominal (1206 MLCC up to 1.8)"),
    "Capacitor_SMD:C_1210_3225Metric_Pad1.33x2.70mm_HandSolder": (2.7, "read: Murata GRM32E 2.5 +- 0.2 mm"),
    "Resistor_SMD:R_0805_2012Metric_Pad1.20x1.40mm_HandSolder": (0.65, "nominal"),
    "Resistor_SMD:R_1206_3216Metric_Pad1.30x1.75mm_HandSolder": (0.7, "nominal"),
    "Resistor_SMD:R_2512_6332Metric_Pad1.40x3.35mm_HandSolder": (0.75, "nominal"),
    "Fuse:Fuse_1812_4532Metric_Pad1.30x3.40mm_HandSolder": (1.9, "nominal (Bourns MF-MSMF max about 1.9, estimate)"),
    "LED_SMD:LED_0805_2012Metric_Pad1.15x1.40mm_HandSolder": (1.2, "nominal"),
    "Jumper:SolderJumper-2_P1.3mm_Bridged_RoundedPad1.0x1.5mm": (0.05, "copper pad only"),
    "MountingHole:MountingHole_3.2mm_M3_Pad_Via": (0.0, "hole"),
}
SMD_DEFAULT = (1.8, "package nominal (SMD, at most SOIC 1.75 mm)")

# Footprint libraries/names that may go on the back: small passives and small ICs (owner's rule, decision 16 task)
_BACK_OK = (
    "Resistor_SMD:R_0805", "Resistor_SMD:R_1206", "Capacitor_SMD:C_0805", "Capacitor_SMD:C_1206",
    "Capacitor_SMD:C_1210", "Package_TO_SOT_SMD:SOT-23", "Package_SO:SOIC-14", "Package_SO:SOIC-16",
    "Package_SO:SSOP-8", "Package_SO:TSSOP-10", "Diode_SMD:D_SOD-123", "Diode_SMD:D_SMA",
)
# ... except these, which a person looks at or works on, or which are hot (they stay on the top with copper area)
TOP_ALWAYS = {"D103", "JP101"}


def height_of(fpid: str) -> tuple[float, str]:
    return HEIGHTS.get(fpid, SMD_DEFAULT)


def side_of(ref: str, fpid: str, override: dict | None = None) -> str:
    """'top' or 'bottom'. ``override`` (ref -> side) from the floor plan wins."""
    if override and ref in override:
        return override[ref]
    if ref in TOP_ALWAYS:
        return "top"
    return "bottom" if fpid.startswith(_BACK_OK) else "top"


def back_rule_problems(ref: str, fpid: str, is_tht: bool) -> list[str]:
    """Reasons a part must not be on the back (empty list = allowed)."""
    out = []
    if is_tht:
        out.append(f"{ref}: through-hole part on the back")
    h, _ = height_of(fpid)
    if h > BACK_MAX_H + EPS:
        out.append(f"{ref}: {h} mm tall on the back (limit {BACK_MAX_H} mm)")
    if not fpid.startswith(_BACK_OK) or ref in TOP_ALWAYS:
        out.append(f"{ref}: {fpid.split(':')[-1]} is not a small passive or small IC")
    return out


# ------------------------------------------------------------------ nearest free position

def _blocked(r: Box, obstacles: list[tuple[Box, float]]) -> bool:
    for b, g in obstacles:
        if overlaps(r, b, g):
            return True
    return False


def place_near(w: float, h: float, target: tuple[float, float], obstacles: list[Box], gap: float,
               allowed: Box, forbidden: list[Box] = (), radius: float = 30.0,
               obstacle_gaps: list[float] | None = None) -> Box | None:
    """Box of size w x h whose centre is as close as possible to ``target``, inside ``allowed``, at least ``gap``
    (or the obstacle's own gap) from every obstacle, and not overlapping any ``forbidden`` box (zero gap).

    Searched in growing rings (6, 12, 25, 50 ... mm up to ``radius``). Candidates in a ring: the box centred on the
    target, boxes touching (at the gap) the edges of the obstacles near enough to matter and the edges of the
    allowed box, and a 1 mm grid round the target; sorted by distance, the first free one wins. Deterministic."""
    ax0, ay0, ax1, ay1 = allowed
    if w > ax1 - ax0 + EPS or h > ay1 - ay0 + EPS:
        return None
    og = obstacle_gaps or [gap] * len(obstacles)
    allp = list(zip(obstacles, og)) + [(b, 0.0) for b in forbidden]
    # an unreachable target (outside the allowed box) is pulled to its nearest point inside
    tx = min(max(target[0], ax0 + w / 2), ax1 - w / 2)
    ty = min(max(target[1], ay0 + h / 2), ay1 - h / 2)
    rings = [r for r in (6.0, 12.0, 25.0, 50.0, 100.0) if r < radius] + [radius]
    for rad in rings:
        lim = rad + max(w, h)
        near = [(b, g) for b, g in allp
                if b[2] + g > tx - lim and b[0] - g < tx + lim and b[3] + g > ty - lim and b[1] - g < ty + lim
                and b[2] + g > ax0 and b[0] - g < ax1 and b[3] + g > ay0 and b[1] - g < ay1]
        xs = {tx - w / 2, ax0, ax1 - w}
        ys = {ty - h / 2, ay0, ay1 - h}
        for b, g in near:
            xs.update((b[2] + g, b[0] - g - w))
            ys.update((b[3] + g, b[1] - g - h))
        k = int(min(rad, 12.0))
        for i in range(-k, k + 1):
            xs.add(tx - w / 2 + i)
            ys.add(ty - h / 2 + i)
        xs = [x for x in xs if ax0 - EPS <= x <= ax1 - w + EPS and abs(x + w / 2 - tx) <= rad]
        ys = [y for y in ys if ay0 - EPS <= y <= ay1 - h + EPS and abs(y + h / 2 - ty) <= rad]
        cands = sorted(((x + w / 2 - tx) ** 2 + (y + h / 2 - ty) ** 2, x, y) for x in xs for y in ys)
        r2 = rad * rad
        for d2, x, y in cands:
            if d2 > r2:
                break
            r = (x, y, x + w, y + h)
            if _blocked(r, near):
                continue
            return r
    return None


# ------------------------------------------------------------------ where a part wants to be

def net_target(ref: str, pin_nets: dict[str, dict[str, str]], pad_pos: dict[tuple[str, str], tuple[float, float]],
               rails: set[str], placed: set[str]) -> tuple[float, float] | None:
    """Mean position of the pads (on placed parts) of every non-rail net this part has. None if it has none."""
    pts = []
    for pin, net in pin_nets.get(ref, {}).items():
        if net in rails or net.startswith("unconnected-("):
            continue
        for (r, p), xy in pad_pos.items():
            if r != ref and r in placed and pin_nets.get(r, {}).get(p) == net:
                pts.append(xy)
    if not pts:
        return None
    return (sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts))


def connections_to_placed(ref: str, pin_nets: dict[str, dict[str, str]], rails: set[str], placed: set[str],
                          net_parts: dict[str, set[str]]) -> int:
    n = 0
    for net in pin_nets.get(ref, {}).values():
        if net in rails:
            continue
        n += len((net_parts.get(net, set()) & placed) - {ref})
    return n


def dist_point_box(p: tuple[float, float], b: Box) -> float:
    dx = max(b[0] - p[0], 0.0, p[0] - b[2])
    dy = max(b[1] - p[1], 0.0, p[1] - b[3])
    return math.hypot(dx, dy)


def box_distance(a: Box, b: Box) -> float:
    dx = max(b[0] - a[2], 0.0, a[0] - b[2])
    dy = max(b[1] - a[3], 0.0, a[1] - b[3])
    return math.hypot(dx, dy)
