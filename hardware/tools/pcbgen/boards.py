"""Board definition for the head I/O board, shared by make_board.py (KiCad's Python) and stackup.py (system Python).

Written for the meteor camera array at layout start (2026-11-26), in the shape of the owner's wildlife-station
tools/pcbgen/boards.py; changed the same day for decision 16 (95 x 97 mm, parts on both sides, FOUR copper layers).
Coordinates are KiCad millimetres, y DOWN, seen from the component side, which is the board as it sits on the tray
seen from behind (enclosure-and-wiring section 4):
  top edge (y = 0)    faces the cable alley        -> plugs
  left edge (x = 0)   faces the HUB / cable alley  -> plugs
  bottom edge (y = H) faces the tray's bottom strip -> the five fibres leave over it (into a notch in the tray)
  right edge (x = W)  is flush with the tray edge
The size can be overridden for fit experiments with the environment variable MCA_BOARD_SIZE="W,H" (mm); those
scratch boards keep the earlier two-layer stack.
"""

import os

import floorplan  # noqa: E402  (tools/pcbgen is on sys.path wherever boards is imported)

NAME = "io-board"


def size() -> tuple[float, float]:
    v = os.environ.get("MCA_BOARD_SIZE")
    if v:
        w, h = (float(t) for t in v.split(","))
        return w, h
    return floorplan.IO_W, floorplan.IO_H


def board(name: str = NAME) -> dict:
    w, h = size()
    experiment = bool(os.environ.get("MCA_BOARD_SIZE"))
    fp = floorplan.io_board_trial(w, h) if experiment else floorplan.io_board(w, h)
    if experiment:
        return _two_layer(w, h, fp)
    return {
        "title": f"Meteor camera array - head I/O board - {w:g} x {h:g} mm, 4 layers, parts on both sides",
        "size": (w, h),
        "corner_radius": 2.0,
        "copper_layers": 4,
        "thickness": 1.6,
        # L1 parts + signals, L2 solid ground, L3 power areas + slow signals, L4 parts (back) + signals
        # (NOTES-placement.md, layer plan)
        "layer_names": [
            ("F_Cu", ("F.Cu", "LT_SIGNAL")),
            ("In1_Cu", ("In1.Cu", "LT_POWER")),
            ("In2_Cu", ("In2.Cu", "LT_MIXED")),
            ("B_Cu", ("B.Cu", "LT_SIGNAL")),
        ],
        "holes": [{"ref": r, "x": x, "y": y, "footprint": "MountingHole:MountingHole_3.2mm_M3_Pad_Via",
                   "value": "M3 + bond lug" if r == "H1" else "M3", "net": "CHASSIS"}
                  for r, (x, y) in fp["holes"].items()],
        "regions": [],
        "edge_marks": [],
        "notes": [],
        # 4-layer 1.6 mm FR4 as most prototype fabs build it [choice, typical; confirm with the chosen fab]:
        # 1 oz outer copper, 0.5 oz inner, 7628 prepreg 0.21 mm each side of a 1.065 mm core
        "stackup": {
            "copper_finish": "ENIG",
            "layers": [
                ("F.Cu", "copper", 0.035),
                ("dielectric 1", "prepreg", 0.2104),
                ("In1.Cu", "copper", 0.0152),
                ("dielectric 2", "core", 1.065),
                ("In2.Cu", "copper", 0.0152),
                ("dielectric 3", "prepreg", 0.2104),
                ("B.Cu", "copper", 0.035),
            ],
        },
    }


def _two_layer(w: float, h: float, fp: dict) -> dict:
    """Scratch boards of the fit experiments (tools/pcbgen/explore.py): the layout-start two-layer stack."""
    return {
        "title": f"Meteor camera array - head I/O board - {w:g} x {h:g} mm, 2 layers (fit experiment)",
        "size": (w, h),
        "corner_radius": 2.0,
        "copper_layers": 2,
        "thickness": 1.6,
        "layer_names": [
            ("F_Cu", ("F.Cu", "LT_SIGNAL")),
            ("B_Cu", ("B.Cu", "LT_MIXED")),
        ],
        "holes": [{"ref": r, "x": x, "y": y, "footprint": "MountingHole:MountingHole_3.2mm_M3_Pad_Via",
                   "value": "M3 + bond lug" if r == "H1" else "M3", "net": "CHASSIS"}
                  for r, (x, y) in fp["holes"].items()],
        "regions": [{"label": r["label"], "box": r["box"]} for r in fp["regions"]],
        "edge_marks": [],
        "notes": [],
        # 2-layer 1.6 mm FR4, 1 oz (35 um) outer copper, the default at most prototype fabs [choice]
        "stackup": {
            "copper_finish": "ENIG",
            "layers": [
                ("F.Cu", "copper", 0.035),
                ("dielectric 1", "core", 1.51),
                ("B.Cu", "copper", 0.035),
            ],
        },
    }


BOARDS = {NAME: None}  # resolved lazily by board(), so MCA_BOARD_SIZE is read at run time
