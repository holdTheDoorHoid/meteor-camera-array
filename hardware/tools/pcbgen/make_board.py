"""Create the starting .kicad_pcb for a board with the pcbnew Python API (KiCad 10).

Run inside KiCad's Python (tools/build.sh does this only when the board file does not exist yet):

    flatpak run --command=python3 org.kicad.KiCad tools/pcbgen/make_board.py io-board [--force] [--out PATH]

Copied 2026-11-26 from the owner's wildlife-station tools/pcbgen/make_board.py. Changed: board data from boards.board()
(one board, size from MCA_BOARD_SIZE or floorplan.py), REPO is the hardware/ folder, --out writes a scratch board for
fit experiments, title block text, no edge marks / chassis rail.

What it makes: copper layer count and names, board thickness, outline with corner radii, mounting-hole
footprints linked to their schematic symbols (H1..), connector-edge reference marks and floor-plan
regions as documentation graphics (Dwgs.User / Cmts.User), title block. No other footprints: those
arrive later through "Update PCB from Schematic". The stackup table itself is written afterwards by
tools/pcbgen/stackup.py (the pcbnew API does not expose BOARD_STACKUP to Python).

Board data comes from tools/pcbgen/boards.py (shared with the stackup writer).
"""

from __future__ import annotations

import os
import sys
import uuid

import pcbnew

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import boards  # noqa: E402

REPO = os.path.dirname(os.path.dirname(HERE))  # the hardware/ folder
FP_DIR = os.environ.get(
    "WS_KICAD_FOOTPRINT_DIR",
    "/var/lib/flatpak/runtime/org.kicad.KiCad.Library.Footprints/x86_64/stable/active/files/footprints",
)
for cand in (FP_DIR, "/app/extensions/Library/footprints",
             os.path.expanduser("~/.local/share/flatpak/runtime/org.kicad.KiCad.Library.Footprints/x86_64/stable/active/files/footprints"),
             "/app/share/kicad/footprints", "/usr/share/kicad/footprints"):
    if os.path.isdir(cand):
        FP_DIR = cand
        break

NS = uuid.UUID("6f1f7a52-6c0b-4a57-9d43-1c5b0f6d2a10")  # same namespace as tools/schgen/writer.py


def uid(*parts: str) -> str:
    return str(uuid.uuid5(NS, "/".join(parts)))


def mm(v: float) -> int:
    return pcbnew.FromMM(v)


def pt(x: float, y: float):
    return pcbnew.VECTOR2I(mm(x), mm(y))


def seg(board, layer, x1, y1, x2, y2, width=0.1):
    s = pcbnew.PCB_SHAPE(board)
    s.SetShape(pcbnew.SHAPE_T_SEGMENT)
    s.SetStart(pt(x1, y1))
    s.SetEnd(pt(x2, y2))
    s.SetLayer(layer)
    s.SetWidth(mm(width))
    board.Add(s)


def arc(board, layer, start, mid, end, width=0.1):
    s = pcbnew.PCB_SHAPE(board)
    s.SetShape(pcbnew.SHAPE_T_ARC)
    s.SetArcGeometry(pt(*start), pt(*mid), pt(*end))
    s.SetLayer(layer)
    s.SetWidth(mm(width))
    board.Add(s)


def rect(board, layer, x1, y1, x2, y2, width=0.15):
    seg(board, layer, x1, y1, x2, y1, width)
    seg(board, layer, x2, y1, x2, y2, width)
    seg(board, layer, x2, y2, x1, y2, width)
    seg(board, layer, x1, y2, x1, y1, width)


def text(board, layer, s, x, y, size=1.5, angle=0.0):
    t = pcbnew.PCB_TEXT(board)
    t.SetText(s)
    t.SetPosition(pt(x, y))
    t.SetLayer(layer)
    t.SetTextSize(pcbnew.VECTOR2I(mm(size), mm(size)))
    t.SetTextThickness(mm(size * 0.15))
    if angle:
        t.SetTextAngleDegrees(angle)
    t.SetHorizJustify(pcbnew.GR_TEXT_H_ALIGN_LEFT)
    board.Add(t)


def outline(board, w, h, r):
    e = pcbnew.Edge_Cuts
    seg(board, e, r, 0, w - r, 0)
    seg(board, e, w, r, w, h - r)
    seg(board, e, w - r, h, r, h)
    seg(board, e, 0, h - r, 0, r)
    k = r * (1 - 0.7071067811865476)
    arc(board, e, (w - r, 0), (w - k, k), (w, r))
    arc(board, e, (w, h - r), (w - k, h - k), (w - r, h))
    arc(board, e, (r, h), (k, h - k), (0, h - r))
    arc(board, e, (0, r), (k, k), (r, 0))


def add_hole(board, cfg, hole, nets):
    lib, name = hole["footprint"].split(":", 1)
    fp = pcbnew.FootprintLoad(os.path.join(FP_DIR, lib + ".pretty"), name)
    if fp is None:
        raise SystemExit(f"footprint {hole['footprint']} not found under {FP_DIR}")
    fp.SetFPID(pcbnew.LIB_ID(lib, name))  # keep the library nickname so it matches the symbol's Footprint field
    fp.SetExcludedFromBOM(False)
    fp.SetReference(hole["ref"])
    fp.SetValue(hole["value"])
    fp.SetPosition(pt(hole["x"], hole["y"]))
    # link to the schematic symbol on the root sheet (deterministic uuid from tools/schgen)
    sym_uuid = uid("00_root", "sym", hole["ref"])
    fp.SetPath(pcbnew.KIID_PATH(f"/{sym_uuid}"))
    if hole.get("net"):
        net = nets.get(hole["net"])
        if net is None:
            net = pcbnew.NETINFO_ITEM(board, hole["net"])
            board.Add(net)
            nets[hole["net"]] = net
        for pad in fp.Pads():
            pad.SetNet(net)
    fp.Reference().SetVisible(False)  # 4 mm from the edge: silk would clip; ref stays on the fab drawing
    board.Add(fp)


def build(name: str, force: bool, out: str | None = None) -> str:
    cfg = boards.board(name)
    path = out or os.path.join(REPO, name, f"{name}.kicad_pcb")
    if os.path.exists(path) and not force:
        print(f"{path} exists; not overwritten (use --force to start the board again)")
        return path
    board = pcbnew.BOARD()
    board.SetCopperLayerCount(cfg["copper_layers"])
    enabled = board.GetEnabledLayers()
    for lid, _ in cfg["layer_names"]:
        enabled.AddLayer(getattr(pcbnew, lid))
    for extra in ("Dwgs_User", "Cmts_User", "Eco1_User", "Eco2_User", "User_1"):
        enabled.AddLayer(getattr(pcbnew, extra))
    board.SetEnabledLayers(enabled)
    for lid, (lname, ltype) in cfg["layer_names"]:
        layer = getattr(pcbnew, lid)
        board.SetLayerName(layer, lname)
        board.SetLayerType(layer, getattr(pcbnew, ltype))

    ds = board.GetDesignSettings()
    ds.SetBoardThickness(mm(cfg["thickness"]))
    ds.m_SolderMaskExpansion = mm(0.05)

    tb = board.GetTitleBlock()
    tb.SetTitle(cfg["title"])
    tb.SetRevision("A-draft")
    tb.SetDate("2026-11-26")
    tb.SetComment(2, f"{cfg['copper_layers']} copper layers; parts on both sides" if cfg["copper_layers"] == 4 else "")
    tb.SetCompany("Meteor camera array - nothing built")
    tb.SetComment(0, "Generated by tools/pcbgen/make_board.py; floor plan in tools/pcbgen/floorplan.py")
    tb.SetComment(1, "No footprints placed yet except mounting holes; tools/pcbgen/populate.py places the rest")

    w, h = cfg["size"]
    outline(board, w, h, cfg["corner_radius"])
    nets = {}
    for hole in cfg["holes"]:
        add_hole(board, cfg, hole, nets)

    dw, cm = pcbnew.Dwgs_User, pcbnew.Cmts_User
    for reg in cfg.get("regions", []):
        rect(board, dw, *reg["box"])
        text(board, dw, reg["label"], reg["box"][0] + 1.5, reg["box"][1] + 2.5, size=1.5)
    for mark in cfg.get("edge_marks", []):
        x1, x2, label = mark  # connector edge is the bottom edge (y = h)
        seg(board, cm, x1, h, x1, h - 6.0, 0.15)
        seg(board, cm, x2, h, x2, h - 6.0, 0.15)
        seg(board, cm, x1, h - 3.0, x2, h - 3.0, 0.1)
        text(board, cm, label, x1, h - 8.5, size=1.2, angle=0)
    if cfg.get("edge_marks"):
        text(board, cm, "CONNECTOR EDGE (y_doc = 0): order per docs/15 §5", 140.0, h - 12.0, size=1.5)
    for note in cfg.get("notes", []):
        text(board, cm, note[2], note[0], note[1], size=1.5)
    if cfg.get("chassis_rail"):
        x1, y1, x2, y2 = cfg["chassis_rail"]
        rect(board, cm, x1, y1, x2, y2, 0.1)
        text(board, cm, "chassis rail: 4-5 mm Cu on L1+L8, stitched 3-5 mm (15 §6) - draw as zone at placement",
             x1 + 60, y2 + 2.0, size=1.0)

    board.Save(path)
    print(f"wrote {path}")
    return path


if __name__ == "__main__":
    argv = sys.argv[1:]
    out = None
    if "--out" in argv:
        k = argv.index("--out")
        out = argv[k + 1]
        del argv[k:k + 2]
    args = [a for a in argv if not a.startswith("--")]
    force = "--force" in argv or out is not None
    for n in args or list(boards.BOARDS):
        build(n, force, out)
