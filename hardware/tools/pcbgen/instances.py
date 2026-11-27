"""Expand the sheet specs over their sheet instances: reference -> where the part lives in the schematic.

The netlist carries the parts, nets and symbol links; it does not carry the spec's ``group`` (the titled box a
part is drawn in), which the floor plan packs by. This module expands every spec part over the instances of its
sheet with the instance's reference offset (``ref_step``), exactly as tools/schgen/writer.py numbers them.
"""

from __future__ import annotations

import os
import sys
from dataclasses import dataclass

_TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if _TOOLS not in sys.path:
    sys.path.insert(0, _TOOLS)
from schgen.writer import offset_ref  # noqa: E402


@dataclass(frozen=True)
class PartInfo:
    ref: str  # instance reference (offset applied)
    base_ref: str  # reference in the spec
    sheet: str  # sheet family (file stem), "" for the root
    instance: str  # sheet instance name, "" for the root
    index: int  # 0-based instance index
    group: str
    group_order: int  # position of the group in the spec
    part_order: int  # position of the part in the spec
    footprint_todo: bool
    dnp: bool


def expand(sheets: list[tuple[str, list[str], int, object]], root_spec=None) -> dict[str, list[PartInfo]]:
    """``sheets`` = [(sheet name, instance names, ref_step, spec.Sheet or None)] in page order.

    Returns ref -> [PartInfo]; a list because a multi-unit part may be drawn on several sheets (split units).
    """
    out: dict[str, list[PartInfo]] = {}

    def add(sheet, inst, idx, step, sp):
        gorder = {g.id: k for k, g in enumerate(sp.groups)}
        for k, p in enumerate(sp.parts):
            ref = offset_ref(p.ref, idx * step)
            out.setdefault(ref, []).append(PartInfo(ref, p.ref, sheet, inst, idx, p.group, gorder.get(p.group, 0), k,
                                                    p.footprint_todo, p.dnp))

    if root_spec is not None:
        add("", "", 0, 0, root_spec)
    for name, insts, step, sp in sheets:
        if sp is None:
            continue
        for i, inst in enumerate(insts):
            add(name, inst, i, step, sp)
    return out


def from_hierarchy(hier) -> dict[str, list[PartInfo]]:
    return expand([(e.name, e.instances, e.ref_step, e.spec) for e in hier.sheets], hier.root_spec)


def pick(infos: list[PartInfo], instance: str) -> PartInfo:
    """The entry for the sheet instance the netlist reports (split parts: the netlist names one sheet)."""
    for i in infos:
        if i.instance == instance:
            return i
    return infos[0]
