"""Which side of an isolation barrier a part sits on (pure Python, unit-tested).

The head's ISO net class (hierarchy.toml netclass patterns: CHASSIS, ISO_*, */ISO_*) is the cable side of the
PoE PD / ISO1432 / SN6505B barrier; remote-head.kicad_dru asks 3 mm from any ISO net to any other net (docs/15
§14 "ISO creepage"). The floor plan keeps parts whose nets are all ISO ("iso") at least ``ISO_GAP`` from parts
with no ISO net ("plain"); parts with both ("barrier": the isolator, the transformers, Y-capacitors) straddle it
and keep the same gap to every other part; their own pad spacing is the package's business and DRC lists it.
"""

from __future__ import annotations

from fnmatch import fnmatchcase

ISO_GAP = 3.2  # courtyard to courtyard: 3 mm creepage rule + 0.2 mm, courtyards enclose the pads


def in_class(net: str, patterns: list[dict], cls: str) -> bool:
    """True if any netclass pattern of class ``cls`` matches the net name (KiCad applies every match)."""
    return any(p["netclass"] == cls and fnmatchcase(net, p["pattern"]) for p in patterns)


def part_tag(nets, patterns: list[dict], iso_class: str = "ISO") -> str:
    """'iso', 'plain' or 'barrier' from the part's connected nets ('' when it has none)."""
    cls = {in_class(n, patterns, iso_class) for n in nets if n and not n.startswith("unconnected-(")}
    if not cls:
        return ""
    if cls == {True}:
        return "iso"
    if cls == {False}:
        return "plain"
    return "barrier"


def tag_gap(a: str, b: str) -> float:
    """Minimum courtyard gap between two parts by barrier side: iso vs plain, and a barrier part against any
    tagged part (which of its pads faces which side is fine placement; the floor plan keeps the full gap)."""
    if {a, b} == {"iso", "plain"}:
        return ISO_GAP
    if "barrier" in (a, b) and a and b:
        return ISO_GAP
    return 0.0
