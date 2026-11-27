"""Floor-plan data for the head I/O board (tools/pcbgen/populate.py): fixed parts, zones, which side each part is on.

Layout start (2026-11-26) wrote a one-sided trial floor plan (``io_board_trial``, kept for tools/pcbgen/explore.py).
The real placement (``io_board``, same day, after decision 16) is TWO-SIDED on 95 x 97 mm, four copper layers.
The helpers rotate_box, rotate_edge_line, anchor_position, region_for and validate are copied unchanged from the
owner's wildlife-station tools/pcbgen/floorplan.py. Change placement here, not in the tool.

KiCad millimetres, y DOWN, seen from the component side (= the board on the tray seen from behind, enclosure-and-
wiring 4). Board x 0..95 is tray x 10..105; board y 0..97 is tray z -44.5..-141.5 (tray_z = -44.5 - y).

  top edge    y = 0   cable alley: J210 cameras (10-way), J310 cut-out/heaters/fan, J103 switch 12 V, J102 HUB 12 V
  left edge   x = 0   cable alley / HUB side: J101 12 V in (top), J503 outside sensors, J502 inside sensors,
                      J504 light meter (bottom); J501 (40-pin) stands just inboard of them
  bottom edge y = 97  the five fibres leave here: sources set back 44 mm, fibres run down over the board and curve
                      forward round the edge into an open notch in the tray's bottom strip (NOTES-placement.md 3)
  right edge  x = 95  flush with the tray edge

Vocabulary: anchor = a part with a fixed position (``edge`` + ``along``, or ``at`` = footprint origin), ``side`` =
"top" or "bottom"; zone = a box unanchored parts are packed into; keep-out = a box nothing (or only ``allow`` parts)
may enter, per side; ``back_target`` = the point a back-side part is put next to (else: next to the pins it
connects to, tools/pcbgen/twoside.py).
"""

from __future__ import annotations

TARGET_W, TARGET_H = 95.0, 85.0  # interfaces.md 10.4 target: does NOT hold every part on one side (NOTES-layout-start)
# Outline of the board file: the smallest 95 mm-wide outline on which populate.py places every part on the top side
# (fit experiments 2026-11-26, final floor plan: 95 x 85 leaves 91 of 304 parts unplaced, 95 x 105 leaves 11,
# 95 x 108 places all 304).
IO_W, IO_H = 95.0, 97.0  # decision 16 (interfaces.md 11.3): two-sided, four layers

HOLE_INSET = 4.0  # M3 hole centres 4 mm from both edges [choice]
EDGE_MARGIN = 1.0  # courtyard to outline for packed parts [choice: hand assembly, and 0.5 mm copper-to-edge rule]
HOLE_KEEPOUT = 1.0  # extra around the M3 pad courtyard (screw head / nylon washer about 6-7 mm) [estimate]

# Parts that may NOT go under the GPS breakout (taller than 6 mm, or need access): by footprint library prefix
TALL_PREFIXES = ("Potentiometer_THT", "Capacitor_THT", "Connector_", "Fuse:Fuseholder", "TestPoint:", "mca_io:",
                 "Package_TO_SOT_SMD:TO-252", "MountingHole")


def io_board_trial(W: float = 95.0, H: float = 108.0) -> dict:
    """The one-sided placement trial of layout start (kept for tools/pcbgen/explore.py fit experiments)."""
    hi = HOLE_INSET
    holes = {"H1": (hi, hi), "H2": (W - hi, hi), "H3": (hi, H - hi), "H4": (W - hi, H - hi)}
    hole_clear = hi + 3.45 + HOLE_KEEPOUT  # courtyard radius of MountingHole_3.2mm_M3_Pad_Via is 3.45 mm
    led_strip = 12.4  # in-board depth of an IF-E93 (front face to the rear of its tab, + courtyard)
    led_pitch = 13.0  # nut 9-11 mm + room for fingers to turn it [choice]
    top_band = 11.9  # right-angle Micro-Fit courtyard depth 10.91 + 1 mm
    # GPS breakout (footprint origin = its J5 pin 1): outline x -1.27..36.83 (+ SMA to 42.93), y -6.35..24.13
    gps_x = W - 1.0 - 42.93
    gps_y = H - led_strip - 1.0 - 24.13
    # columns
    x_plugs = 11.0  # left-edge plug depth (Micro-Fit right-angle 10.91)
    x_hdr0 = 23.8  # J501 courtyard left edge
    x_hdr1 = x_hdr0 + 10.9
    x_pow1 = gps_x - 1.27 - 1.0  # power column ends where the GPS breakout starts
    y_mid = gps_y - 6.35 - 1.0  # top of the GPS breakout

    # top-edge plugs: spread evenly between the two top hole keep-outs
    top = [("J102", 10.66), ("J103", 10.66), ("J210", 20.16), ("J310", 14.16)]
    span0, span1 = hole_clear, W - hole_clear
    gap = (span1 - span0 - sum(w for _, w in top)) / (len(top) + 1)
    x = span0 + gap
    anchors = []
    for ref, w in top:
        anchors.append({"ref": ref, "edge": "top", "along": x + w / 2, "rot": 0,
                        "why": "right-angle latching plug on the alley edge, mating face out of the top edge"})
        x += w + gap
    # left-edge plugs: J101 just below the top band, then the sensor plugs down to the bottom hole keep-out
    left = [("J101", 6.4), ("J503", 17.16), ("J502", 16.66), ("J504", 16.66)]
    y0, y1 = top_band + 0.5, H - hole_clear
    gap = (y1 - y0 - sum(w for _, w in left)) / (len(left) - 1)
    y = y0
    for ref, w in left:
        anchors.append({"ref": ref, "edge": "left", "along": y + w / 2, "rot": 90,
                        "why": "right-angle plug on the alley/HUB edge, mating face out of the left edge"})
        y += w + gap
    # J501: vertical 2x20 box header just inboard of the left plugs, below the top band; ribbon goes left to the HUB
    anchors.append({"ref": "J501", "at": (x_hdr0 + 4.68, top_band + 1.0 + 5.6), "rot": 0,
                    "why": "40-way box header parallel to the left edge, 13 mm inboard (the edge itself holds the "
                           "sensor plugs); key slot toward the left edge so the ribbon leaves toward the HUB"})
    # GPS breakout: right-hand side, above the LED strip; SMA toward the right edge
    anchors.append({"ref": "U401", "at": (gps_x, gps_y), "rot": 0, "multi_courtyard": True,
                    "why": "breakout on sockets; only the sockets and standoffs have courtyards, low parts go under it"})
    # five fibre LEDs on the bottom edge, front face of the housing on the edge, nut over the tray's spare strip
    n = 5
    span = (n - 1) * led_pitch
    xc = (hole_clear + (W - hole_clear)) / 2 + 3.0
    for k in range(n):
        anchors.append({"ref": f"D4{k + 1}0", "at": (xc - span / 2 + k * led_pitch, H - 3.6), "rot": 180,
                        "overhang": True,
                        "why": "IF-E93 with the housing's front face on the bottom edge; the cinch nut (to 13.5 mm "
                               "past the face) hangs over the tray's spare strip"})

    # order matters: leftovers spill region by region in this order, so the timing-light sinks get first call on
    # the space under the GPS breakout (short sink nets), then the rest
    regions = [
        {"id": "drivers", "label": "04 timing-light sinks + 25-turn trimmers",
         "box": (x_hdr1 + 1.0, y_mid, x_pow1, H - led_strip), "origin": "bottom-left", "spill": ["under_gps", "leds", "power"]},
        {"id": "conn", "label": "05 connectors: series R, clamps, pull-ups, rain-line buffers",
         "box": (x_plugs, top_band, x_hdr0 - 0.5, H - 1.0), "origin": "top-left", "spill": ["under_gps", "leds", "drivers", "power"]},
        {"id": "power", "label": "01 power entry, monitor, branch fuses, regulators",
         "box": (x_hdr1 + 1.0, top_band, x_pow1 + 8.0, y_mid), "origin": "top-left", "spill": ["under_gps", "cams", "drivers", "leds"]},
        {"id": "cams", "label": "02 camera switches + start-up sequencer",
         "box": (x_pow1 + 8.0, top_band, W - 22.0, y_mid), "origin": "top-left", "spill": ["heat", "power", "under_gps"]},
        {"id": "heat", "label": "03 heater, fan, watchdog",
         "box": (W - 22.0, top_band, W, y_mid), "origin": "top-right", "spill": ["under_gps", "cams", "power"]},
        {"id": "under_gps", "label": "under the GPS breakout: parts <= 6 mm only (pulse buffers, logic)",
         "box": (gps_x + 1.5, y_mid + 1.0, W - 1.0, H - led_strip - 1.0), "origin": "top-left", "low_only": True,
         "spill": []},
        {"id": "leds", "label": "five fibre LEDs (IF-E93), nuts over the spare strip",
         "box": (x_hdr1 + 1.0, H - led_strip, W - hole_clear, H), "origin": "bottom-left", "spill": []},
    ]
    return {
        "board": "io-board",
        "size": (W, H),
        "holes": holes,
        "edge_margin": EDGE_MARGIN,
        "hole_keepout": HOLE_KEEPOUT,
        "rf_regions": [],
        "regions": regions,
        "sheet_region": {"01_power": "power", "02_cameras": "cams", "03_heat_fan_wdog": "heat",
                         "04_timing": "under_gps", "05_connectors": "conn"},
        "instance_region": {},
        "group_region": {("04_timing", "led"): "drivers", ("04_timing", "tp4"): "drivers",
                         ("05_connectors", "tp5"): "conn"},
        "ref_region": {"R001": "conn", "C001": "conn"},  # GND-chassis bond next to the power entry and H1
        "edge_first": [],
        "tall_fallback": "drivers",  # where a tall part assigned to a low-only region goes instead
        "anchors": anchors,
        "reserved": [],
    }


def rotate_box(b, rot: float):
    """Rotate a footprint-relative box about the footprint origin by KiCad's orientation (degrees, CCW as seen
    on screen with y down): 90 maps (x, y) -> (y, -x)."""
    x0, y0, x1, y1 = b
    r = int(round(rot)) % 360
    if r == 0:
        return b
    if r == 90:
        return (y0, -x1, y1, -x0)
    if r == 180:
        return (-x1, -y1, -x0, -y0)
    if r == 270:
        return (-y1, x0, -y0, x1)
    raise ValueError(f"rotation {rot} not supported (multiples of 90 only)")


def rotate_edge_line(value: float, rot: float, axis: str = "x") -> tuple[str, float]:
    r = int(round(rot)) % 360
    if axis == "x":
        return {0: ("x", value), 90: ("y", -value), 180: ("x", -value), 270: ("y", value)}[r]
    return {0: ("y", value), 90: ("x", value), 180: ("y", -value), 270: ("x", -value)}[r]


def anchor_position(anchor: dict, crtyd_rot, edge_line, board_w: float, board_h: float) -> tuple[float, float]:
    """Origin position of an edge-anchored footprint (unchanged from wildlife-station): courtyard flush with the
    inside of the edge (plus ``inset``), centred on ``along``."""
    e = anchor["edge"]
    inset = anchor.get("inset", 0.0)
    cx = (crtyd_rot[0] + crtyd_rot[2]) / 2
    cy = (crtyd_rot[1] + crtyd_rot[3]) / 2
    a = anchor["along"]
    if e in ("bottom", "top"):
        x = a - cx
        if edge_line and edge_line[0] == "y":
            y = (board_h if e == "bottom" else 0.0) - edge_line[1]
        elif e == "bottom":
            y = board_h - inset - crtyd_rot[3]
        else:
            y = inset - crtyd_rot[1]
        return x, y
    y = a - cy
    if edge_line and edge_line[0] == "x":
        x = (board_w if e == "right" else 0.0) - edge_line[1]
    elif e == "right":
        x = board_w - inset - crtyd_rot[2]
    else:
        x = inset - crtyd_rot[0]
    return x, y


def region_for(fp: dict, sheet: str, instance: str, group: str, ref: str) -> str | None:
    """Region id a part belongs to: ref override, then (sheet, group), then instance, then sheet."""
    if ref in fp.get("ref_region", {}):
        return fp["ref_region"][ref]
    if (sheet, group) in fp.get("group_region", {}):
        return fp["group_region"][(sheet, group)]
    if instance in fp.get("instance_region", {}):
        return fp["instance_region"][instance]
    return fp.get("sheet_region", {}).get(sheet)


def validate(fp: dict) -> list[str]:
    """Data sanity: ids unique, spills and mappings name existing regions, boxes inside the board."""
    errs = []
    ids = [r["id"] for r in fp["regions"]]
    if len(set(ids)) != len(ids):
        errs.append("duplicate region id")
    known = set(ids)
    w, h = fp["size"]
    for r in fp["regions"]:
        x0, y0, x1, y1 = r["box"]
        if not (0 <= x0 < x1 <= w and 0 <= y0 < y1 <= h):
            errs.append(f"region {r['id']} box {r['box']} not inside the {w} x {h} board")
        for s in r.get("spill", []):
            if s not in known:
                errs.append(f"region {r['id']} spills into unknown region {s}")
    for table in ("sheet_region", "instance_region", "group_region", "ref_region"):
        for k, v in fp.get(table, {}).items():
            if v not in known:
                errs.append(f"{table}[{k}] -> unknown region {v}")
    refs = [a["ref"] for a in fp.get("anchors", [])]
    if len(set(refs)) != len(refs):
        errs.append("anchor listed twice")
    return errs


def _fp_for_size():
    """Floor plan populate.py uses: the real two-sided board, or the one-sided trial floor plan scaled to the
    outline MCA_BOARD_SIZE (fit experiments, tools/pcbgen/explore.py)."""
    import os
    v = os.environ.get("MCA_BOARD_SIZE")
    if v:
        w, h = (float(t) for t in v.split(","))
        return io_board_trial(w, h)
    return io_board()


FLOORPLANS = {"io-board": None}  # populate.py calls _fp_for_size() so MCA_BOARD_SIZE is honoured


# ====================================================================================================================
# The real placement: two-sided, 95 x 97 mm (decision 16). Every number below is a placement choice made here
# [choice] unless it says where it comes from. Courtyards (rotation 0, relative to the footprint origin) are measured
# from the footprints (KiCad 10 stock library and tools/fpgen) and copied here so positions can be worked out in
# plain Python; populate.py checks every placed courtyard again on the real board.
# ====================================================================================================================

CRT = {  # rotation-0 courtyard boxes, relative to the footprint origin (mm)
    "TO-252-2": (-6.43, -3.54, 4.75, 3.54),
    "Keystone_3568": (-3.33, -1.97, 13.26, 5.37),
    "CP_D10": (-2.79, -5.29, 7.79, 5.29),
    "R_2512": (-4.04, -1.98, 4.04, 1.98),
    "SOIC-8-EP": (-3.75, -2.75, 3.75, 2.75),
    "Nano2": (-5.61, -2.81, 5.61, 2.81),
    "F1812": (-3.18, -2.0, 3.18, 2.0),
    "3296W": (-7.61, -2.71, 2.52, 2.71),
    "IF-E93": (-5.79, -17.43, 5.79, 8.44),
    "GPS": (-2.48, -7.56, 38.09, 25.39),
    "IDC40": (-3.73, -5.64, 6.26, 53.91),
    "LED0805": (-1.9, -1.0, 1.9, 1.0),
    "SJ": (-1.7, -1.3, 1.7, 1.3),
    "TP": (-1.3, -1.3, 1.3, 1.3),
    "TPK": (-2.05, -2.05, 2.05, 2.05),
}

GAP = 0.5  # courtyard to courtyard: room for an iron tip on a hand-assembled board (populate.PART_GAP)
LANE_HALF = 1.6  # half-width of the strip kept clear under each fibre: 2.2 mm fibre + 0.5 mm either side [choice]
FIBRE_R = 25.0  # mm, minimum bend radius of 2.2 mm plastic fibre (owner, from the fibre makers' typical figure)
FIBRE_STRAIGHT = 15.0  # mm of straight fibre after the source's nut before any bend (owner's rule)
FIBRE_AXIS_H = 6.98  # fibre axis above the board's top face: IF-E93 sheet rev 1/18, dimension S
FIBRE_D = 2.2  # jacket diameter


def at_for(key: str, rot: float, x0: float, y0: float) -> tuple[float, float]:
    """Footprint origin that puts the rotated courtyard's top-left corner at (x0, y0)."""
    b = rotate_box(CRT[key], rot)
    return (round(x0 - b[0], 3), round(y0 - b[1], 3))


def crt_abs(key: str, rot: float, at: tuple[float, float]):
    b = rotate_box(CRT[key], rot)
    return (at[0] + b[0], at[1] + b[1], at[0] + b[2], at[1] + b[3])


def fibre_geometry(board_h: float, nut_tip_y: float, board_t: float = 1.6, standoff: float = 6.0,
                   tray_t: float = 3.0, strip: float = 13.5) -> dict:
    """Where a fibre leaving a source pointing toward +y (down the board) crosses the tray, for a bend of FIBRE_R
    that starts FIBRE_STRAIGHT after the nut tip. Distances along the board's y axis; heights above the tray's rear
    face. ``strip`` = tray beyond the board's bottom edge (head-layout.scad: board bottom z -141.5, tray edge -155)."""
    r = FIBRE_R
    d0 = standoff + board_t + FIBRE_AXIS_H  # fibre axis above the tray's rear face
    y_bend = nut_tip_y + FIBRE_STRAIGHT
    c = board_h - y_bend  # bend length still over the board
    th_edge = math.asin(min(1.0, c / r))
    h_edge = FIBRE_AXIS_H - r * (1 - math.cos(th_edge)) - FIBRE_D / 2  # fibre underside above the board at its edge
    t_rear = math.sqrt(r * r - (r - d0) ** 2)  # travel from the bend start to the tray's rear face
    t_front = math.sqrt(r * r - (r - d0 - tray_t) ** 2) if d0 + tray_t < r else r
    return {
        "axis_above_tray": round(d0, 2), "bend_start_y": round(y_bend, 2), "bend_over_board": round(c, 2),
        "underside_at_edge": round(h_edge, 2),
        "cross_rear_y": round(y_bend + t_rear, 2), "cross_front_y": round(y_bend + t_front, 2),
        "forward_y": round(y_bend + r, 2), "past_edge_rear": round(y_bend + t_rear - board_h, 2),
        "past_edge_front": round(y_bend + t_front - board_h, 2), "tray_beyond_edge": strip,
    }


def io_board(W: float = IO_W, H: float = IO_H) -> dict:
    """The two-sided placement of the head I/O board (decision 16)."""
    if (W, H) != (IO_W, IO_H):
        raise ValueError("the two-sided floor plan is drawn for 95 x 97 mm only; use io_board_trial() for experiments")
    hi = HOLE_INSET
    holes = {"H1": (hi, hi), "H2": (W - hi, hi), "H3": (hi, H - hi), "H4": (W - hi, H - hi)}
    hk = 3.45 + HOLE_KEEPOUT  # half-size of the keep-out box round each M3 hole, both sides (standoff/screw head)
    hole_boxes = [(x - hk, y - hk, x + hk, y + hk) for x, y in holes.values()]
    anchors: list[dict] = []

    def A(ref, at, rot=0, side="top", why=""):
        anchors.append({"ref": ref, "at": at, "rot": rot, "side": side, "why": why})

    # ---------------------------------------------------------------- plugs on the two alley edges (contract 11.3)
    dual_depth, single_depth = 13.76, 11.0  # courtyard depth of the dual-row / single-row right-angle Micro-Fit
    top = [("J210", 20.25, 9.0), ("J310", 14.25, None), ("J103", 10.75, 64.05), ("J102", 10.75, None)]
    x = None
    for ref, w, x0 in top:
        x = x0 if x0 is not None else x
        anchors.append({"ref": ref, "edge": "top", "along": x + w / 2, "rot": 0, "side": "top",
                        "why": "right-angle latching plug, mating face out of the top (alley) edge"})
        x += w + GAP
    y_top_dual = dual_depth + GAP  # below J210/J310
    # J101: Mini-Fit Jr right-angle, 22.34 mm deep, just below J210, next to H1 (the earth-bonding hole)
    anchors.append({"ref": "J101", "edge": "left", "along": y_top_dual + 3.25, "rot": 90, "side": "top",
                    "why": "12 V input, mating face out of the left edge, next to H1 (bonding point) and F101"})
    y0 = y_top_dual + 6.5 + GAP
    y1 = H - hi - hk  # top of H3's keep-out
    left = [("J503", 17.24), ("J502", 16.76), ("J504", 16.76)]
    g = (y1 - y0 - sum(w for _, w in left)) / (len(left) - 1)
    y = y0
    for ref, w in left:
        anchors.append({"ref": ref, "edge": "left", "along": y + w / 2, "rot": 90, "side": "top",
                        "why": "right-angle plug, mating face out of the left edge"})
        y += w + g
    # J501: 40-way box header just inboard of the left plugs (J503 is the deepest, 13.75 mm), below J101
    j501_x0, j501_y0 = dual_depth + GAP, y_top_dual + 6.5 + 1.44
    j501 = at_for("IDC40", 0, j501_x0, j501_y0)
    A("J501", j501, 0, why="40-way header parallel to the left edge, key toward the HUB; its pins are the far wall "
                           "of the connector-protection parts on the back")
    j501_box = crt_abs("IDC40", 0, j501)

    # ---------------------------------------------------------------- GPS breakout: top right, turned 180 degrees
    gps = at_for("GPS", 180, W - 1.0 - (38.09 + 2.48), single_depth + GAP)
    A("U401", gps, 180, why="GPS breakout on sockets, turned so its socket strips are on its right and bottom edges, "
                            "away from the hot power parts; SMA points left, the antenna lead turns up into the alley")
    gps_box = crt_abs("GPS", 180, gps)

    # ---------------------------------------------------------------- five fibre light sources, set back, nuts down
    pitch = 13.0  # nut 9-11 mm + room to turn it (layout start)
    src_x0 = j501_box[2] + GAP - CRT["IF-E93"][0]  # first source's origin x: its courtyard just right of J501
    src_rear = gps_box[3] + GAP  # sources' rear courtyard edge, just below the GPS breakout
    src_y = round(src_rear + 8.44, 3)
    src_xs = [round(src_x0 + pitch * k, 3) for k in range(5)]
    for k, xk in enumerate(src_xs):
        A(f"D4{k + 1}0", (xk, src_y), 180,
          why="IF-E93 with its nut pointing down the board; the fibre runs 15 mm straight, then bends forward over "
              "the bottom edge into the tray notch (NOTES-placement.md 3)")
    nut_tip = src_y + 17.13  # IF-E93 overall length A max 25.27 from the rear (fpgen)
    nut_crt = src_y + 17.43
    fib = fibre_geometry(H, nut_tip)
    lanes = [(xk - LANE_HALF, nut_crt, xk + LANE_HALF, H) for xk in src_xs]
    # trimmer of channel k right of its fibre, pin 1 (the microamp node) nearest the source; test point beside it
    for k, xk in enumerate(src_xs):
        rv = at_for("3296W", 90, xk + LANE_HALF + GAP, nut_crt + GAP)
        A(f"RV4{k + 1}0", rv, 90, why="25-turn trimmer of this channel beside its own fibre, adjusted from above")
        tpx = crt_abs("3296W", 90, rv)[2] + GAP + 1.3
        A(f"TP4{k + 1}0", (round(tpx, 3), round(nut_crt + GAP + 1.3, 3)), 0, why="LED_T test point beside its trimmer")

    # ---------------------------------------------------------------- power entry, in the order the current flows
    # J101 (left edge) -> F101 -> Q101 (reverse-polarity FET) -> D101 TVS (back) and C101 -> R102 shunt -> V12
    f101 = at_for("Keystone_3568", 0, 22.84, y_top_dual)
    A("F101", f101, 0, why="main 7.5 A fuse right after J101's pins")
    fb = crt_abs("Keystone_3568", 0, f101)
    q101 = at_for("TO-252-2", 0, 29.57, fb[3] + GAP)
    A("Q101", q101, 0, why="reverse-polarity FET, its tab (drain, V12_F) under F101's output pins")
    qb = crt_abs("TO-252-2", 0, q101)
    c101 = at_for("CP_D10", 0, j501_box[2] + GAP, qb[3] + GAP)
    A("C101", c101, 0, why="bulk 470 uF on V12_P beside Q101's source pin")
    cb = crt_abs("CP_D10", 0, c101)
    r102 = at_for("R_2512", 90, cb[2] + GAP, qb[3] + GAP)
    A("R102", r102, 90, why="12 mOhm shunt after Q101 and C101; INA226 (U101) under it on the back for a Kelvin pair")
    rb = crt_abs("R_2512", 90, r102)
    px = qb[2] + GAP  # right-hand column of the power area
    r103 = at_for("R_2512", 0, px, qb[1])
    A("R103", r103, 0, why="pre-drop resistor of the 3.3 V regulator, > 10 mm from the GPS sockets")
    u102 = at_for("SOIC-8-EP", 0, px, crt_abs("R_2512", 0, r103)[3] + GAP)
    A("U102", u102, 0, why="V3P3_T regulator on a copper area, > 10 mm from the GPS sockets and the sinks")
    ub = crt_abs("SOIC-8-EP", 0, u102)
    d103 = at_for("LED0805", 0, px, ub[3] + GAP)
    A("D103", d103, 0, why="power-good light (cover with tape if it shows to a camera)")
    A("JP101", at_for("SJ", 0, crt_abs("LED0805", 0, d103)[2] + GAP, ub[3] + GAP), 0, why="cut to disable D103")
    f104 = at_for("Nano2", 0, px, gps_box[3] - 5.62)
    A("F104", f104, 0, why="0.5 A fuse of this board's own branch (regulators, rain sensor, V_LED)")
    # heater switch next to its plug J310, in the top band where nothing else fits; far from the GPS sockets
    q310 = at_for("TO-252-2", 0, 45.0, 1.0)
    A("Q310", q310, 0, why="heater switch beside J310; its copper spreads under the top band")
    q310_box = crt_abs("TO-252-2", 0, q310)
    # under the GPS breakout (top side, nothing taller than 6 mm, nothing that is adjusted or probed):
    # the four branch fuses (lift the breakout off its sockets to change one) and the eight self-resetting fuses
    gx0 = 61.48
    for k, ref in enumerate(["F310", "F320", "F103", "F102"]):
        A(ref, at_for("Nano2", 90, gx0 + k * 6.12, gps_box[1] + GAP), 90,
          why="branch fuse under the GPS breakout (lift the breakout to change it); fed from the V12 bus beside it")
    ptc_rows = [gps_box[1] + GAP + 11.22 + GAP + r * (4.0 + GAP) for r in range(3)]
    ptc_x = [62.0, 70.1, 78.2]
    ptcs = ["F210", "F220", "F230", "F240", "F250", "F501", "F502", "F503"]
    for k, ref in enumerate(ptcs):
        A(ref, at_for("F1812", 0, ptc_x[k % 3], ptc_rows[k // 3]), 0,
          why="self-resetting fuse under the GPS breakout (never serviced; 1812 parts are about 1.9 mm tall)")
    # quiet 5 V for the light meter: below J501, beside its plug J504, far from the 12 V switches
    u103 = at_for("SOIC-8-EP", 0, 11.5, j501_box[3] + GAP)
    A("U103", u103, 0, why="V5A regulator next to the light-meter plug J504, away from every switching edge")
    A("R104", at_for("R_2512", 0, 11.5, crt_abs("SOIC-8-EP", 0, u103)[3] + GAP), 0, why="V5A pre-drop resistor")

    # ---------------------------------------------------------------- keep-outs and zones
    nut_boxes = [(xk - 5.79, src_y - 8.44, xk + 5.79, nut_crt) for xk in src_xs]
    keepouts = [{"side": "both", "box": b, "label": "M3 standoff"} for b in hole_boxes]
    keepouts += [{"side": "top", "box": b, "label": f"fibre {k + 1}: nothing under the fibre"}
                 for k, b in enumerate(lanes)]
    keepouts.append({"side": "top", "box": gps_box, "label": "under the GPS breakout: fuses only",
                     "allow": ["U401", "F102", "F103", "F310", "F320"] + ptcs})
    # on the back: GPS nylon screw heads, the sources' M2.5 nuts, the shunt's Kelvin pair, the timing-light sinks
    gps_holes = [(1.27, -3.81), (1.27, 21.59), (34.29, -3.81), (34.29, 21.59)]
    for hx, hy in gps_holes:
        cx, cy = gps[0] - hx, gps[1] - hy  # 180 degrees
        keepouts.append({"side": "bottom", "box": (cx - 3.5, cy - 3.5, cx + 3.5, cy + 3.5),
                         "label": "GPS nylon screw"})
    for xk in src_xs:
        keepouts.append({"side": "bottom", "box": (xk - 3.0, src_y - 5.08 - 3.0, xk + 3.0, src_y - 5.08 + 3.0),
                         "label": "M2.5 nut"})
    keepouts.append({"side": "bottom", "box": (rb[0], rb[1], rb[2] + 1.0, rb[3]),
                     "label": "Kelvin vias"})
    sink_zone = (src_x0 - 5.79, src_rear, W - 1.0, nut_crt + 11.2)
    timing_back = [f"Q4{k}0" for k in range(1, 6)] + [f"R4{k}{j}" for k in range(1, 6) for j in (0, 1)] + \
                  ["U305", "C308", "C111", "R105"]
    keepouts.append({"side": "bottom", "box": sink_zone, "allow": timing_back,
                     "label": "timing-light sinks only"})
    # top zones that unanchored parts (test points) are packed into, in this order of preference per sheet
    zones = {
        "power": (22.84, y_top_dual, gps_box[0] - GAP, gps_box[3]),
        "power_top": (44.5, q310_box[3] + GAP, gps_box[0] - GAP, y_top_dual),
        "band": (q310_box[2] + GAP, 1.0, 64.05 - GAP, single_depth),
        "left_low": (11.5, j501_box[3] + GAP, src_x0 - 5.79 - GAP, H - 1.0),
        "strips_hi": (src_x0 - 5.79, nut_crt + GAP, W - 1.0, nut_crt + 11.2),
        "strips_lo": (src_x0 - 5.79, nut_crt + 11.2, W - 1.0, H - 1.0),
    }
    tp_zones = {"01_power": ["power", "power_top", "left_low"], "02_cameras": ["power", "power_top", "band",
                                                                              "strips_lo"],
                "03_heat_fan_wdog": ["band", "power_top", "power", "strips_lo"],
                "04_timing": ["strips_hi", "strips_lo"], "05_connectors": ["left_low", "strips_lo", "power"]}
    # back-side parts put next to a named point instead of "next to the pins they connect to"
    def pin_of_j5(n):  # J5 pin n of the breakout at 180 degrees
        return (gps[0], gps[1] - 2.54 * (n - 1))
    back_targets = {
        "U101": (rb[2] + 1.0 + 3.6, (rb[1] + rb[3]) / 2),
        "U402": (gps[0] - 4.5, pin_of_j5(6)[1]), "U403": (gps[0] - 9.0, pin_of_j5(6)[1] - 4.0),
        "U404": (gps[0] - 9.0, pin_of_j5(6)[1] + 4.0), "U405": (gps[0] - 13.0, pin_of_j5(6)[1]),
        "U406": (gps[0] - 4.5, pin_of_j5(4)[1] + 2.0), "U407": (gps[0] - 4.5, pin_of_j5(5)[1] + 6.0),
        "U305": (src_xs[2], nut_crt - 4.0),
        "U201": (34.0, 40.0), "U202": (44.0, 40.0), "U203": (40.0, 47.0), "U204": (48.0, 47.0),
        "U205": (52.0, 40.0),
        "U301": (64.0, 22.0), "U302": (72.0, 22.0), "U303": (66.0, 32.0), "U304": (74.0, 32.0),
        "U501": (26.0, 30.0), "U502": (26.0, 36.0),
        "R001": (11.0, 11.5), "C001": (11.0, 8.0),
    }
    # power entry on the back in the order the current flows: TVS and ceramics at Q101's source pin, the gate parts
    # at its gate pin
    q_pin1 = (q101[0] - 5.04, q101[1] - 2.28)
    q_pin3 = (q101[0] - 5.04, q101[1] + 2.28)
    back_targets.update({"D101": (q_pin3[0] + 3.0, q_pin3[1] + 1.0), "R101": (q_pin1[0] - 1.0, q_pin1[1] - 2.0),
                         "D102": (q_pin1[0] + 3.5, q_pin1[1] - 2.0)})
    # camera switches on the back in ONE row along the alley edge, C1 to C5 from left to right, in the strip between
    # the edge and the pins of J210/J310 (only 7 mm deep: one row fits), dodging the plugs' locating pegs
    back_targets.update({"Q210": (10.7, 4.6), "Q220": (19.1, 4.6), "Q230": (27.0, 4.6), "Q240": (31.6, 4.6),
                         "Q250": (41.4, 4.6)})
    for k, xk in enumerate(src_xs):
        back_targets[f"Q4{k + 1}0"] = (xk - 2.2, src_y + 5.6)
        back_targets[f"R4{k + 1}1"] = (xk + 2.6, src_y + 9.6)
        back_targets[f"R4{k + 1}0"] = (xk - 2.6, src_y + 9.6)
    back_targets["C111"] = (src_xs[2] + 6.5, src_y)
    back_targets["R105"] = (src_xs[2] + 6.5, src_y + 4.0)
    # decoupling capacitors directly under (or beside) their IC's supply pin
    decap_of = {"C104": ("U101", "6"), "C105": ("U102", "8"), "C106": ("U102", "1"), "C107": ("U102", "2"),
                "C108": ("U103", "8"), "C109": ("U103", "1"), "C110": ("U103", "2"),
                "C201": ("U201", "14"), "C202": ("U202", "14"), "C203": ("U203", "14"), "C204": ("U204", "16"),
                "C205": ("U205", "14"), "C303": ("U301", "5"), "C304": ("U302", "16"), "C305": ("U304", "8"),
                "C307": ("U303", "14"), "C308": ("U305", "14"), "C403": ("U402", "5"), "C404": ("U403", "5"),
                "C405": ("U404", "5"), "C406": ("U405", "5"), "C407": ("U407", "5"), "C408": ("U406", "5"),
                "C401": ("U401", "2"), "C402": ("U401", "10"), "C501": ("J501", "1"), "C502": ("J501", "17"),
                "C503": ("U501", "5"), "C504": ("U502", "5"), "C102": ("Q101", "3"), "C103": ("Q101", "3")}
    return {
        "board": "io-board", "two_sided": True, "size": (W, H), "holes": holes,
        "edge_margin": EDGE_MARGIN, "hole_keepout": HOLE_KEEPOUT,
        "anchors": anchors, "keepouts": keepouts, "zones": zones, "tp_zones": tp_zones,
        "back_targets": back_targets, "decap_of": decap_of,
        "rails": ["GND", "CHASSIS", "V3P3_T", "HUB_3V3", "V12", "V12_IO", "V5A", "V_LED", "/01_power/V12_P"],
        # notch in the tray's bottom strip for the five fibres, in TRAY coordinates (x0, z_low, x1, z_high): fibre
        # centres +-(1.1 mm fibre + 2.5 mm placement tolerance) across; from the tray edge (z -155) up to 4.5 mm
        # above where the fibres' upper side crosses the tray's rear face
        "notch": (round(10.0 + src_xs[0] - 3.6, 1), -155.0, round(10.0 + src_xs[-1] + 3.6, 1),
                  round(-44.5 - H - fib["past_edge_rear"] + 1.25 + 4.5, 1)),
        "texts": [{"text": f"T{k + 1}", "x": xk, "y": round((src_y + 3.6 + nut_crt) / 2, 2), "size": 1.5}
                  for k, xk in enumerate(src_xs)],
        "fibre": {"xs": src_xs, "source_y": src_y, "nut_tip_y": round(nut_tip, 2), "lanes": lanes,
                  "geometry": fib, "pitch": pitch},
        "gps": {"at": gps, "rot": 180, "box": gps_box},
        "report_regions": [
            {"id": "band", "label": "alley edge: four plugs, heater switch", "box": (0.0, 0.0, W, y_top_dual)},
            {"id": "left", "label": "left edge: plugs J101/J503/J502/J504 and the 40-pin header",
             "box": (0.0, y_top_dual, j501_box[2], j501_box[3])},
            {"id": "power", "label": "power entry, shunt, 3.3 V regulator, fuse F104", "box": zones["power"]},
            {"id": "gps", "label": "GPS breakout and what is under it", "box": gps_box},
            {"id": "sources", "label": "five fibre light sources (bodies and nuts)",
             "box": (src_x0 - 5.79, src_rear, W, nut_crt)},
            {"id": "fibres", "label": "fibre zone: trimmers, test points between the fibres",
             "box": (src_x0 - 5.79, nut_crt, W, H)},
            {"id": "corner", "label": "bottom-left: quiet 5 V regulator", "box": (0.0, j501_box[3], src_x0 - 5.79, H)},
        ],
        "regions": [{"id": k, "label": k, "box": v} for k, v in zones.items()],  # drawn on User.Drawings
        "reserved": [],
    }


import math  # noqa: E402  (used by fibre_geometry)
