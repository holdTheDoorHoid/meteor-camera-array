"""Symbol pins against footprint pads (pure Python, unit-tested).

KiCad connects a symbol pin to the footprint pad with the same *number*. A pin with no pad of that number is
silently left unconnected on the board: an error (wrong footprint or wrong symbol). A pad with no pin of that
number gets no net: often deliberate (mounting/shield tabs, a second exposed-pad number), sometimes a mistake.
Pads without a number (NPTH holes, unnumbered mechanical pads) are never connected and are not reported.
"""

from __future__ import annotations

from dataclasses import dataclass, field


def _key(n: str):
    return (0, int(n), "") if n.isdigit() else (1, 0, n)


@dataclass
class Finding:
    footprint: str
    symbol: str
    pins_without_pad: list[str]
    pads_without_pin: list[str]
    refs: list[str] = field(default_factory=list)

    @property
    def is_error(self) -> bool:
        return bool(self.pins_without_pad)


def compare(pins, pads) -> tuple[list[str], list[str]]:
    """(pins without a pad, pads without a pin), each sorted naturally. Empty pad numbers are ignored."""
    pin_set = {p for p in pins if p != ""}
    pad_set = {p for p in pads if p != ""}
    return sorted(pin_set - pad_set, key=_key), sorted(pad_set - pin_set, key=_key)


def check(parts) -> list[Finding]:
    """``parts`` = iterable of (ref, footprint id, symbol id, pin numbers, pad numbers).

    Returns one Finding per (footprint, symbol) combination that has any mismatch, with every reference
    concerned, errors first."""
    found: dict[tuple[str, str], Finding] = {}
    for ref, fpid, sym, pins, pads in parts:
        missing, extra = compare(pins, pads)
        if not missing and not extra:
            continue
        k = (fpid, sym)
        f = found.get(k)
        if f is None:
            f = found[k] = Finding(fpid, sym, missing, extra)
        f.refs.append(ref)
    return sorted(found.values(), key=lambda f: (not f.is_error, f.footprint, f.symbol))
