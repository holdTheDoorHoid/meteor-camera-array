"""pcbnew-side helpers for populate.py.

Copied 2026-11-26 from the owner's wildlife-station tools/pcbgen/kicad_io.py. Added: per-outline courtyard boxes
(``crtyd_parts`` in geometry(), ``fp_boxes()``) for a footprint whose courtyard is several separate outlines (the GPS
breakout on sockets: parts may sit between them), and the group name. Original first line:
pcbnew-side helpers for populate.py (runs only inside KiCad's Python: flatpak run --command=python3 org.kicad.KiCad).

Everything that needs the pcbnew module lives here; the decisions (what goes where, what is checked) live in the
pure-Python modules beside it so they can be unit-tested with the system Python.
"""

from __future__ import annotations

import glob
import os

import pcbnew

STOCK_CANDIDATES = (
    os.environ.get("MCA_KICAD_FOOTPRINT_DIR", ""),
    "/app/extensions/Library/footprints",
    "/var/lib/flatpak/runtime/org.kicad.KiCad.Library.Footprints/x86_64/stable/active/files/footprints",
    os.path.expanduser("~/.local/share/flatpak/runtime/org.kicad.KiCad.Library.Footprints/x86_64/stable/active/files/footprints"),
    "/usr/share/kicad/footprints",
)

GROUP_NAME = "mca_floorplan"  # PCB group that owns the floor-plan region drawings this tool redraws


def mm(v: float) -> int:
    return pcbnew.FromMM(v)


def to_mm(v: int) -> float:
    return pcbnew.ToMM(v)


def stock_dir() -> str:
    for c in STOCK_CANDIDATES:
        if c and os.path.isdir(c):
            return c
    raise SystemExit("KiCad stock footprint library not found (set MCA_KICAD_FOOTPRINT_DIR)")


class FootprintLibs:
    """Resolve 'Lib:Name' against the project libraries (hardware/lib/*.pretty) first, then the stock library,
    the same order the generated fp-lib-table gives KiCad (project nicknames never collide with stock ones)."""

    def __init__(self, lib_dir: str):
        self.project = {os.path.splitext(os.path.basename(p))[0]: p for p in glob.glob(os.path.join(lib_dir, "*.pretty"))}
        self.stock = stock_dir()
        self._cache: dict[str, object] = {}

    def path(self, fpid: str) -> str | None:
        if ":" not in fpid:
            return None
        lib, name = fpid.split(":", 1)
        d = self.project.get(lib) or os.path.join(self.stock, lib + ".pretty")
        f = os.path.join(d, name + ".kicad_mod")
        return f if os.path.exists(f) else None

    def load(self, fpid: str):
        """A fresh FOOTPRINT (a copy of the cached library footprint) or None when the file does not exist."""
        if fpid not in self._cache:
            p = self.path(fpid)
            fp = None
            if p:
                lib, name = fpid.split(":", 1)
                fp = pcbnew.FootprintLoad(os.path.dirname(p), name)
                if fp is not None:
                    fp.SetFPID(pcbnew.LIB_ID(lib, name))
            self._cache[fpid] = fp
        src = self._cache[fpid]
        # Duplicate() gives the copy (and its pads and graphics) fresh UUIDs; the copy constructor would not
        return None if src is None else src.Duplicate(False).Cast()


def geometry(fp) -> dict:
    """Pads and courtyard of a footprint at its current orientation, relative to its origin (mm).

    crtyd: F.CrtYd bounding box, or None when the footprint has no front courtyard (then the pad box is used by
    the caller and the part is listed). edge: x of a vertical 'PCB Edge' line on User.Drawings (edge-launch
    connectors in the stock library draw one), relative to the origin at orientation 0."""
    pos = fp.GetPosition()
    fp.BuildCourtyardCaches()
    cy = fp.GetCourtyard(pcbnew.F_CrtYd)
    crtyd = None
    parts = []
    if cy.OutlineCount():
        bb = cy.BBox()
        crtyd = (to_mm(bb.GetLeft() - pos.x), to_mm(bb.GetTop() - pos.y), to_mm(bb.GetRight() - pos.x),
                 to_mm(bb.GetBottom() - pos.y))
        for i in range(cy.OutlineCount()):
            b = cy.Outline(i).BBox()
            parts.append((to_mm(b.GetLeft() - pos.x), to_mm(b.GetTop() - pos.y), to_mm(b.GetRight() - pos.x),
                          to_mm(b.GetBottom() - pos.y)))
    pads = []
    for p in fp.Pads():
        bb = p.GetBoundingBox()
        pads.append({"num": p.GetNumber(), "box": (to_mm(bb.GetLeft() - pos.x), to_mm(bb.GetTop() - pos.y),
                                                   to_mm(bb.GetRight() - pos.x), to_mm(bb.GetBottom() - pos.y)),
                     "npth": p.GetAttribute() == pcbnew.PAD_ATTRIB_NPTH})
    edge = None  # (axis, value): the footprint's own board-edge line, if it draws one
    texts = [it for it in fp.GraphicalItems() if it.GetClass() == "PCB_TEXT" and it.GetLayer() == pcbnew.Dwgs_User]
    if any("edge" in t.GetText().lower() for t in texts):
        for it in fp.GraphicalItems():
            if it.GetClass() == "PCB_SHAPE" and it.GetLayer() == pcbnew.Dwgs_User and it.GetShape() == pcbnew.SHAPE_T_SEGMENT:
                s, e = it.GetStart(), it.GetEnd()
                if s.x == e.x:
                    edge = ("x", to_mm(s.x - pos.x))
                    break
                if s.y == e.y:
                    edge = ("y", to_mm(s.y - pos.y))
                    break
    keepout = None  # bounding box of the footprint's own rule areas (e.g. an isolation keep-out)
    for z in fp.Zones():
        if z.GetIsRuleArea():
            bb = z.GetBoundingBox()
            b = (to_mm(bb.GetLeft() - pos.x), to_mm(bb.GetTop() - pos.y), to_mm(bb.GetRight() - pos.x),
                 to_mm(bb.GetBottom() - pos.y))
            keepout = b if keepout is None else (min(keepout[0], b[0]), min(keepout[1], b[1]),
                                                  max(keepout[2], b[2]), max(keepout[3], b[3]))
    return {"crtyd": crtyd, "crtyd_parts": parts, "pads": pads, "edge": edge, "keepout": keepout}


def geometry_sided(fp, rot: float, side: str) -> dict:
    """Two-sided placement (2026-11-26): set the orientation, flip the footprint to the back if ``side`` is
    "bottom", and return its courtyard box (on that side's courtyard layer), its separate courtyard outlines, and
    every pad (number, centre, box, through-hole or not), all relative to the footprint origin. The footprint keeps
    this orientation/flip: move it afterwards with SetPosition only."""
    fp.SetOrientationDegrees(rot)
    scratch = None
    if side == "bottom" and not fp.IsFlipped():
        if fp.GetBoard() is None:  # pcbnew crashes flipping a footprint that belongs to no board
            scratch = _scratch_board()
            scratch.Add(fp)
        fp.Flip(fp.GetPosition(), pcbnew.FLIP_DIRECTION_LEFT_RIGHT)
    pos = fp.GetPosition()
    fp.BuildCourtyardCaches()
    cy = fp.GetCourtyard(pcbnew.B_CrtYd if fp.IsFlipped() else pcbnew.F_CrtYd)
    rel = lambda bb: (to_mm(bb.GetLeft() - pos.x), to_mm(bb.GetTop() - pos.y), to_mm(bb.GetRight() - pos.x),
                      to_mm(bb.GetBottom() - pos.y))
    crtyd, parts = None, []
    if cy.OutlineCount():
        crtyd = rel(cy.BBox())
        parts = [rel(cy.Outline(i).BBox()) for i in range(cy.OutlineCount())]
    pads = []
    for p in fp.Pads():
        c = p.GetPosition()
        pads.append({"num": p.GetNumber(), "xy": (to_mm(c.x - pos.x), to_mm(c.y - pos.y)),
                     "box": rel(p.GetBoundingBox()),
                     "tht": p.GetAttribute() in (pcbnew.PAD_ATTRIB_PTH, pcbnew.PAD_ATTRIB_NPTH)})
    if crtyd is None:
        xs = [p["box"] for p in pads]
        crtyd = (min(b[0] for b in xs) - 0.25, min(b[1] for b in xs) - 0.25, max(b[2] for b in xs) + 0.25,
                 max(b[3] for b in xs) + 0.25)
        parts = [crtyd]
    out = {"crtyd": crtyd, "crtyd_parts": parts, "pads": pads, "flipped": fp.IsFlipped(),
           "tht": any(p["tht"] for p in pads)}
    if scratch is not None:
        _KEEP.append(fp)  # left on the scratch board: removing it again upsets SWIG's type table in pcbnew 10
    return out


_KEEP = []


_SCRATCH = []


def _scratch_board():
    if not _SCRATCH:
        _SCRATCH.append(pcbnew.BOARD())
    return _SCRATCH[0]


def board_footprints(board) -> dict:
    out = {}
    for fp in board.GetFootprints():
        out[fp.GetReference()] = fp
    return out


def fp_box(fp, with_keepout: bool = False) -> tuple[float, float, float, float]:
    """Absolute F.CrtYd box of a footprint on the board (pad box if it has none); with_keepout also covers the
    footprint's own rule areas."""
    fp.BuildCourtyardCaches()
    cy = fp.GetCourtyard(pcbnew.F_CrtYd if not fp.IsFlipped() else pcbnew.B_CrtYd)
    if cy.OutlineCount():
        bb = cy.BBox()
    else:
        bb = None
        for p in fp.Pads():
            b = p.GetBoundingBox()
            if bb is None:
                bb = b
            else:
                bb.Merge(b)
        if bb is None:
            bb = fp.GetBoundingBox(False)
    box = (to_mm(bb.GetLeft()), to_mm(bb.GetTop()), to_mm(bb.GetRight()), to_mm(bb.GetBottom()))
    return box if not with_keepout else union_keepout(fp, box)


def fp_boxes(fp) -> list:
    """Absolute boxes of each separate F.CrtYd outline (one entry for an ordinary footprint)."""
    fp.BuildCourtyardCaches()
    cy = fp.GetCourtyard(pcbnew.F_CrtYd if not fp.IsFlipped() else pcbnew.B_CrtYd)
    if cy.OutlineCount() <= 1:
        return [fp_box(fp, with_keepout=True)]
    out = []
    for i in range(cy.OutlineCount()):
        b = cy.Outline(i).BBox()
        out.append((to_mm(b.GetLeft()), to_mm(b.GetTop()), to_mm(b.GetRight()), to_mm(b.GetBottom())))
    return out


def union_keepout(fp, box):
    """Grow a box by the footprint's own rule areas (nothing else may be placed in them)."""
    for z in fp.Zones():
        if z.GetIsRuleArea():
            bb = z.GetBoundingBox()
            box = (min(box[0], to_mm(bb.GetLeft())), min(box[1], to_mm(bb.GetTop())),
                   max(box[2], to_mm(bb.GetRight())), max(box[3], to_mm(bb.GetBottom())))
    return box


def get_net(board, nets: dict, name: str):
    n = nets.get(name)
    if n is None:
        n = board.FindNet(name)
        if n is None:
            n = pcbnew.NETINFO_ITEM(board, name)
            board.Add(n)
        nets[name] = n
    return n


def set_identity(fp, comp, sheetfile: str) -> None:
    """Reference, value, symbol link and attributes, as F8 sets them."""
    fp.SetReference(comp.ref)
    fp.SetValue(comp.value)
    fp.SetPath(pcbnew.KIID_PATH(comp.path))
    fp.SetSheetname(comp.sheet_names)
    fp.SetSheetfile(sheetfile)
    fp.SetDNP(bool(comp.dnp))
    fp.SetExcludedFromBOM(bool(comp.exclude_from_bom))
    for name, value in comp.fields.items():
        if name in ("Footprint", "Reference", "Value"):
            continue
        fp.SetField(name, value)
        f = fp.GetField(name)
        f.SetVisible(False)
        f.SetLayer(pcbnew.B_Fab if fp.IsFlipped() else pcbnew.F_Fab)


def set_nets(board, nets: dict, fp, pin_nets: dict[str, str]) -> int:
    n = 0
    for pad in fp.Pads():
        num = pad.GetNumber()
        net = pin_nets.get(num) if num else None
        if net:
            pad.SetNet(get_net(board, nets, net))
            n += 1
        else:
            pad.SetNetCode(0)
    return n


def place(fp, x: float, y: float, rot: float) -> None:
    fp.SetOrientationDegrees(rot)
    fp.SetPosition(pcbnew.VECTOR2I(mm(x), mm(y)))


# ----------------------------------------------------------------- floor-plan drawings

def _seg(board, layer, x1, y1, x2, y2, width):
    s = pcbnew.PCB_SHAPE(board)
    s.SetShape(pcbnew.SHAPE_T_SEGMENT)
    s.SetStart(pcbnew.VECTOR2I(mm(x1), mm(y1)))
    s.SetEnd(pcbnew.VECTOR2I(mm(x2), mm(y2)))
    s.SetLayer(layer)
    s.SetWidth(mm(width))
    board.Add(s)
    return s


def _text(board, layer, s, x, y, size):
    t = pcbnew.PCB_TEXT(board)
    t.SetText(s)
    t.SetPosition(pcbnew.VECTOR2I(mm(x), mm(y)))
    t.SetLayer(layer)
    t.SetTextSize(pcbnew.VECTOR2I(mm(size), mm(size)))
    t.SetTextThickness(mm(max(0.1, size * 0.15)))
    t.SetHorizJustify(pcbnew.GR_TEXT_H_ALIGN_LEFT)
    t.SetVertJustify(pcbnew.GR_TEXT_V_ALIGN_TOP)
    board.Add(t)
    return t


def add_texts(board, texts: list[dict]) -> None:
    """Board texts the floor plan asks for (e.g. the fibre channel labels on F.SilkS), kept in the floor-plan
    group so the next run replaces them. Each: text, x, y, layer (pcbnew attribute name), size."""
    grp = None
    for g in board.Groups():
        if g.GetName() == GROUP_NAME:
            grp = g
    for t in texts:
        lay = getattr(pcbnew, t.get("layer", "F_SilkS"))
        item = _text(board, lay, t["text"], t["x"], t["y"], t.get("size", 1.2))
        item.SetHorizJustify(pcbnew.GR_TEXT_H_ALIGN_CENTER)
        item.SetVertJustify(pcbnew.GR_TEXT_V_ALIGN_CENTER)
        if grp is not None:
            grp.AddItem(item)


def redraw_regions(board, regions: list[dict], first_run_cleanup: bool) -> None:
    """Replace the floor-plan region drawings (User.Drawings) with the current region data.

    The drawings are kept in a PCB group named GROUP_NAME so later runs remove exactly what this tool drew.
    On the first run (no such group yet) the ungrouped User.Drawings rectangles and labels that make_board.py
    drew from the earlier docs/15 estimates are removed (they are superseded by the refined regions)."""
    layer = pcbnew.Dwgs_User
    grp = None
    for g in board.Groups():
        if g.GetName() == GROUP_NAME:
            grp = g
    if grp is not None:
        # keep the group object itself (deleting it from Python corrupts SWIG's state); empty it instead
        for it in list(grp.GetItems()):
            grp.RemoveItem(it)
            board.Delete(it)
        for d in list(board.GetDrawings()):  # earlier layers' leftovers (cleanup of ungrouped region drawings)
            if d.GetLayer() in (layer, pcbnew.Cmts_User, pcbnew.Eco1_User) and d.GetParentGroup() is None \
                    and first_run_cleanup:
                board.Delete(d)
    else:
        if first_run_cleanup:
            for d in list(board.GetDrawings()):
                if d.GetLayer() == layer and d.GetParentGroup() is None:
                    board.Delete(d)
        grp = pcbnew.PCB_GROUP(board)
        grp.SetName(GROUP_NAME)
        board.Add(grp)
    for r in regions:
        x1, y1, x2, y2 = r["box"]
        lay = getattr(pcbnew, r["layer"]) if r.get("layer") else layer
        for a in ((x1, y1, x2, y1), (x2, y1, x2, y2), (x2, y2, x1, y2), (x1, y2, x1, y1)):
            grp.AddItem(_seg(board, lay, *a, r.get("width", 0.2)))
        if r.get("label"):
            t = _text(board, lay, r["label"], x1 + 0.4, y1 + 0.4, r.get("text", 1.5))
            if r.get("mirror"):  # read from the back (the back drawing is plotted mirrored)
                t.SetMirrored(True)  # mirrored text runs leftward from a left-aligned anchor: anchor at the right edge
                t.SetHorizJustify(pcbnew.GR_TEXT_H_ALIGN_LEFT)
                t.SetPosition(pcbnew.VECTOR2I(mm(x2 - 0.4), mm(y1 + 0.4)))
            grp.AddItem(t)
