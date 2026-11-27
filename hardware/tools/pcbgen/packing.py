"""Deterministic rectangle packing for the first floor plan (pure Python, unit-tested).

Everything is an axis-aligned box (x0, y0, x1, y1) in board millimetres, KiCad orientation (y grows down).
Parts are represented by their courtyard boxes. Two levels:

* ``pack_group``: the parts of one schematic group (one titled box of the sheet) are packed into a compact block,
  the largest part (normally the group's IC) first in the block's corner, the rest bottom-left-fill around it.
* ``place_blocks``: blocks are put into a region in order, first fit, avoiding obstacles (parts already on the
  board, reserved areas, hole keep-outs). The region's ``origin`` says which corner packing starts from, so a
  region on the connector edge fills from that edge inward.

A block that does not fit whole is broken into its parts, each placed first-fit; whatever still does not fit is
returned unplaced so the caller can spill it into a neighbouring region and say so.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field

Box = tuple[float, float, float, float]
EPS = 1e-6


@dataclass
class Item:
    key: str
    w: float
    h: float
    order: tuple = ()  # tie-break order (spec position)
    tag: str = ""  # side of an isolation barrier ("iso", "plain", "barrier"); see barrier.py


@dataclass
class Block:
    key: str
    w: float
    h: float
    items: list[tuple[str, float, float]] = field(default_factory=list)  # (item key, dx, dy) of each item's box
    sizes: dict[str, tuple[float, float]] = field(default_factory=dict)
    tag: str = ""


def area(b: Box) -> float:
    return max(0.0, b[2] - b[0]) * max(0.0, b[3] - b[1])


def overlaps(a: Box, b: Box, gap: float = 0.0) -> bool:
    """True if a and b are closer than ``gap`` (touching at exactly ``gap`` is allowed)."""
    return (a[0] < b[2] + gap - EPS and b[0] < a[2] + gap - EPS and
            a[1] < b[3] + gap - EPS and b[1] < a[3] + gap - EPS)


def inside(a: Box, c: Box) -> bool:
    return a[0] >= c[0] - EPS and a[1] >= c[1] - EPS and a[2] <= c[2] + EPS and a[3] <= c[3] + EPS


def intersect(a: Box, b: Box) -> Box | None:
    x0, y0, x1, y1 = max(a[0], b[0]), max(a[1], b[1]), min(a[2], b[2]), min(a[3], b[3])
    return (x0, y0, x1, y1) if x1 > x0 + EPS and y1 > y0 + EPS else None


# ------------------------------------------------------------------ first-fit core


def first_fit(w: float, h: float, container: Box, placed: list[Box], gap: float,
              obstacles: list[Box] = (), obstacle_gap: float | None = None, tag: str = "",
              placed_tags: list[str] | None = None, obstacle_tags: list[str] | None = None,
              tag_gap=None) -> Box | None:
    """Lowest-then-leftmost position (in container coordinates, y down) for a w x h box.

    Candidates are the container corner and the right/bottom edges of everything already placed or blocked,
    which is enough for bottom-left fill to find a position whenever one exists on that lattice."""
    og = gap if obstacle_gap is None else obstacle_gap
    ptags = placed_tags or [""] * len(placed)
    otags = obstacle_tags or [""] * len(obstacles)

    def g_for(base: float, other: str) -> float:
        return max(base, tag_gap(tag, other)) if tag_gap else base

    pl = [(b, g_for(gap, t)) for b, t in zip(placed, ptags)]
    ob = [(b, g_for(og, t)) for b, t in zip(obstacles, otags)]
    cx0, cy0, cx1, cy1 = container
    if w > cx1 - cx0 + EPS or h > cy1 - cy0 + EPS:
        return None
    xs = {cx0}
    ys = {cy0}
    for b, g in pl + ob:
        xs.add(b[2] + g)
        ys.add(b[3] + g)
    xs = sorted(x for x in xs if cx0 - EPS <= x and x + w <= cx1 + EPS)
    ys = sorted(y for y in ys if cy0 - EPS <= y and y + h <= cy1 + EPS)
    near = pl + [(b, g) for b, g in ob if intersect((b[0] - g, b[1] - g, b[2] + g, b[3] + g), container)]
    for y in ys:
        row = [(b, g) for b, g in near if b[1] < y + h + g and b[3] + g > y]
        for x in xs:
            r = (x, y, x + w, y + h)
            if any(overlaps(r, b, g) for b, g in row):
                continue
            return r
    return None


# ------------------------------------------------------------------ orientation of a region

def to_local(b: Box, region: Box, origin: str) -> Box:
    """Map a board box into region-local coordinates where packing always starts at the top-left."""
    x0, y0, x1, y1 = b
    rx0, ry0, rx1, ry1 = region
    if "right" in origin:
        x0, x1 = rx0 + rx1 - x1, rx0 + rx1 - x0
    if "bottom" in origin:
        y0, y1 = ry0 + ry1 - y1, ry0 + ry1 - y0
    return (x0, y0, x1, y1)


from_local = to_local  # the mapping is its own inverse


# ------------------------------------------------------------------ level 1: a group into a block


def pack_group(key: str, items: list[Item], max_w: float, gap: float, tag_gap=None) -> Block:
    """Pack one group's parts into a block no wider than max_w (if the widest part allows).

    The largest part goes first (top-left); the others follow in descending height, then spec order, filled
    bottom-left into a container whose width aims at a roughly square block."""
    if not items:
        return Block(key, 0.0, 0.0)
    its = sorted(items, key=lambda i: (-(i.w * i.h), i.order, i.key))
    anchor, rest = its[0], sorted(its[1:], key=lambda i: (-i.h, -i.w, i.order, i.key))
    total = sum((i.w + gap) * (i.h + gap) for i in its)
    widest = max(i.w for i in its)
    target = min(max(widest, math.sqrt(total * 1.3)), max(max_w, widest))
    cont = (0.0, 0.0, target, 1e9)
    placed: list[Box] = []
    tags: list[str] = []
    out: list[tuple[str, float, float]] = []
    for it in [anchor] + rest:
        # cannot fail: the container has no height limit
        r = first_fit(it.w, it.h, cont, placed, gap, tag=it.tag, placed_tags=tags, tag_gap=tag_gap)
        placed.append(r)
        tags.append(it.tag)
        out.append((it.key, r[0], r[1]))
    return Block(key, max(b[2] for b in placed), max(b[3] for b in placed), out, {i.key: (i.w, i.h) for i in its},
                 its[0].tag)


# ------------------------------------------------------------------ level 2: blocks into a region


@dataclass
class Placement:
    boxes: dict[str, Box]  # item key -> placed board box
    unplaced: list[str]  # item keys that did not fit
    split_blocks: list[str]  # blocks that had to be broken into single parts


def _local_obstacles(obstacles, tags, region, origin):
    tags = tags or [""] * len(obstacles)
    out_b, out_t = [], []
    for o, t in zip(obstacles, tags):
        lo = to_local(o, region, origin)
        if intersect((lo[0] - 5, lo[1] - 5, lo[2] + 5, lo[3] + 5), region):
            out_b.append(lo)
            out_t.append(t)
    return out_b, out_t


def place_blocks(blocks: list[Block], region: Box, obstacles: list[Box], origin: str = "top-left",
                 block_gap: float = 1.0, part_gap: float = 0.25, obstacle_gap: float = 0.25,
                 obstacle_tags: list[str] | None = None, tag_gap=None) -> Placement:
    """Place blocks in order into ``region`` (board coordinates), avoiding ``obstacles``.

    ``tag_gap(a, b)`` gives a larger minimum gap between differently tagged things (an isolation barrier);
    a block's tag applies to all its parts. Returns board boxes per item; ``obstacles`` is not modified."""
    lob, lot = _local_obstacles(obstacles, obstacle_tags, region, origin)
    pb: list[Box] = []  # placed blocks
    pbt: list[str] = []
    pp: list[Box] = []  # parts placed singly (from split blocks)
    ppt: list[str] = []
    boxes: dict[str, Box] = {}
    unplaced: list[str] = []
    split: list[str] = []
    for b in blocks:
        if not b.items:
            continue
        r = first_fit(b.w, b.h, region, pb + pp, block_gap, lob, obstacle_gap, b.tag, pbt + ppt, lot, tag_gap)
        if r is not None:
            pb.append(r)
            pbt.append(b.tag)
            for k, dx, dy in b.items:
                w, h = b.sizes[k]
                boxes[k] = from_local((r[0] + dx, r[1] + dy, r[0] + dx + w, r[1] + dy + h), region, origin)
            continue
        split.append(b.key)
        for k, _, _ in sorted(b.items, key=lambda t: -(b.sizes[t[0]][0] * b.sizes[t[0]][1])):
            w, h = b.sizes[k]
            r = first_fit(w, h, region, pp, part_gap, lob + pb, max(obstacle_gap, part_gap), b.tag, ppt, lot + pbt,
                          tag_gap)
            if r is None:
                unplaced.append(k)
                continue
            pp.append(r)
            ppt.append(b.tag)
            boxes[k] = from_local(r, region, origin)
    return Placement(boxes, unplaced, split)


def place_items(items: list[Item], region: Box, obstacles: list[Box], gap: float = 0.25,
                origin: str = "top-left", obstacle_tags: list[str] | None = None, tag_gap=None) -> Placement:
    """Single parts, largest first, into a region (used for spill and edge-first parts)."""
    lob, lot = _local_obstacles(obstacles, obstacle_tags, region, origin)
    placed: list[Box] = []
    tags: list[str] = []
    boxes: dict[str, Box] = {}
    unplaced: list[str] = []
    for it in sorted(items, key=lambda i: (-(i.w * i.h), i.order, i.key)):
        r = first_fit(it.w, it.h, region, placed, gap, lob, gap, it.tag, tags, lot, tag_gap)
        if r is None:
            unplaced.append(it.key)
            continue
        placed.append(r)
        tags.append(it.tag)
        boxes[it.key] = from_local(r, region, origin)
    return Placement(boxes, unplaced, [])


def overlapping_pairs(boxes: dict[str, Box], gap: float = 0.0) -> list[tuple[str, str]]:
    """All pairs of boxes closer than gap (sweep on x)."""
    items = sorted(boxes.items(), key=lambda kv: kv[1][0])
    out = []
    active: list[tuple[str, Box]] = []
    for k, b in items:
        active = [(k2, b2) for k2, b2 in active if b2[2] + gap > b[0] + EPS]
        for k2, b2 in active:
            if overlaps(b, b2, gap):
                out.append((k2, k))
        active.append((k, b))
    return out
