"""Read a KiCad netlist (``kicad-cli sch export netlist --format kicadsexpr``) into plain Python data.

Standard library only (runs under the system Python and inside KiCad's Python). This is the same file the
build's netlist round trip compares with the specs (tools/schgen/netcheck.py), so the PCB gets exactly the parts,
nets and symbol links that KiCad's own "Update PCB from Schematic" (F8) would use.
"""

from __future__ import annotations

import os
import sys
from dataclasses import dataclass, field

_TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if _TOOLS not in sys.path:
    sys.path.insert(0, _TOOLS)
from schgen import sexpr  # noqa: E402
from schgen.sexpr import find, find_all  # noqa: E402


@dataclass
class Component:
    ref: str
    value: str
    footprint: str  # "Lib:Name" as in the symbol's Footprint field
    lib: str  # symbol library nickname
    part: str  # symbol name
    dnp: bool
    exclude_from_bom: bool
    exclude_from_board: bool
    sheet_names: str  # "/CH1/" ; "/" for the root
    sheet_tstamps: str  # "/<sheet instance uuid>/" ; "/" for the root
    tstamps: list[str]  # symbol uuid(s); one per unit for multi-unit parts (first = the one KiCad links)
    fields: dict[str, str] = field(default_factory=dict)
    sheetfile: str = ""

    @property
    def path(self) -> str:
        """The footprint's KIID path, as KiCad writes it when it adds the part with F8."""
        return f"{self.sheet_tstamps}{self.tstamps[0]}"

    @property
    def instance(self) -> str:
        """Sheet instance name ('' for the root)."""
        return self.sheet_names.strip("/").split("/")[-1] if self.sheet_names.strip("/") else ""

    @property
    def sym_id(self) -> str:
        return f"{self.lib}:{self.part}"


@dataclass
class Netlist:
    components: dict[str, Component]
    libpart_pins: dict[str, list[str]]  # "lib:part" -> pin numbers of the symbol (all units)
    nets: dict[str, list[tuple[str, str]]]  # net name -> [(ref, pin)]

    def pin_nets(self) -> dict[str, dict[str, str]]:
        out: dict[str, dict[str, str]] = {}
        for name, nodes in self.nets.items():
            for ref, pin in nodes:
                out.setdefault(ref, {})[pin] = name
        return out

    def component_pins(self, ref: str) -> list[str]:
        c = self.components[ref]
        return self.libpart_pins.get(c.sym_id, [])


def is_unconnected(net: str) -> bool:
    """KiCad names the single-pin net of every unconnected/NC pin 'unconnected-(REF-PIN-PadN)'."""
    return net.startswith("unconnected-(")


def _text(node, key: str, default: str = "") -> str:
    n = find(node, key)
    return n[1] if n is not None and len(n) > 1 else default


def parse(text: str) -> Netlist:
    root = sexpr.parse(text)
    comps: dict[str, Component] = {}
    for c in find_all(find(root, "components"), "comp"):
        props = {}
        for p in find_all(c, "property"):
            props[_text(p, "name")] = _text(p, "value")
        fields = {}
        fl = find(c, "fields")
        if fl is not None:
            for f in find_all(fl, "field"):
                nm = find(f, "name")[1]
                fields[nm] = f[2] if len(f) > 2 else ""
        ls = find(c, "libsource")
        sp = find(c, "sheetpath")
        ts = find(c, "tstamps")
        comps[_text(c, "ref")] = Component(
            ref=_text(c, "ref"), value=_text(c, "value"), footprint=_text(c, "footprint"),
            lib=_text(ls, "lib"), part=_text(ls, "part"),
            dnp="dnp" in props, exclude_from_bom="exclude_from_bom" in props,
            exclude_from_board="exclude_from_board" in props,
            sheet_names=_text(sp, "names", "/"), sheet_tstamps=_text(sp, "tstamps", "/"),
            tstamps=[str(t) for t in ts[1:]], fields=fields, sheetfile=props.get("Sheetfile", ""),
        )
    pins: dict[str, list[str]] = {}
    lp_root = find(root, "libparts")
    for lp in find_all(lp_root, "libpart") if lp_root is not None else []:
        key = f"{_text(lp, 'lib')}:{_text(lp, 'part')}"
        pl = find(lp, "pins")
        pins[key] = [_text(p, "num") for p in find_all(pl, "pin")] if pl is not None else []
    nets: dict[str, list[tuple[str, str]]] = {}
    for n in find_all(find(root, "nets"), "net"):
        nets[_text(n, "name")] = [(_text(nd, "ref"), _text(nd, "pin")) for nd in find_all(n, "node")]
    return Netlist(comps, pins, nets)


def load(path: str) -> Netlist:
    with open(path, encoding="utf-8") as fh:
        return parse(fh.read())
