"""Put every part onto a board with its nets, floor-planned by block, and report whether it fits.

    python3 -m tools.pcbgen.populate io-board                # from the hardware/ folder
    python3 -m tools.pcbgen.populate io-board --replace      # also move parts already on the board
    options: --no-drc  --no-render  --size W,H  --pcb PATH  --exclude REF,REF
             (--size/--pcb/--exclude are for fit experiments on a scratch board: see NOTES-layout-start.md)

Copied 2026-11-26 from the owner's wildlife-station tools/pcbgen/populate.py. Changed for the meteor camera array:
paths (hardware/<board>/, reports in hardware/<board>/build/layout/), one board, hand-assembly gaps (0.5 mm
between courtyards, 1.5 mm between blocks), anchors with several courtyard outlines (the GPS breakout: low parts
may sit between its sockets), anchors allowed to overhang the outline (the LED nuts), regions marked ``low_only``
(nothing taller than 6 mm under the GPS breakout; tall footprints are never packed or spilled there and a check
fails the run if one lands there), and the experiment switches above. The rest of the logic is unchanged.

Two-sided mode (2026-11-26, decision 16): when the floor plan says ``two_sided`` (floorplan.io_board(), the real
95 x 97 mm board), ``inside_two_sided()`` re-places EVERY part: fixed parts from the floor plan, the through-hole
test loops, then the back part by part next to what it connects to (twoside.py), then the test pads into their
zones; then per-side checks and the two-sided fit report. The one-sided steps below are kept for the fit
experiments of tools/pcbgen/explore.py (trial floor plan).

Run explicitly, never from tools/build.sh. Steps:

1. Export the schematic netlist with kicad-cli (the same export the build's round trip compares with the specs)
   to build/<board>/layout/<board>.net. Parts, values, DNP, footprints, symbol links (sheet path + symbol UUID)
   and nets come from it; the specs add only each part's schematic group (packing order).
2. Re-run itself inside KiCad's Python (pcbnew) to: check symbol pins against footprint pads; skip parts whose
   footprint file does not exist yet; keep every footprint already on the board where it is (unless --replace),
   refreshing its value, DNP, symbol link and pad nets; place the new ones by the floor plan in floorplan.py;
   redraw the floor-plan regions; save; check overlaps, off-board parts and the net reconciliation; write the
   fit report.
3. Back in the system Python: kicad-cli DRC with the build's accepted-type list (tools/schgen/build.py), and
   renders to hardware/<board>/pdf/.

Reports: build/<board>/layout/populate.json and fit-report.md.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS = os.path.dirname(HERE)
REPO = os.path.dirname(TOOLS)  # the hardware/ folder
for _p in (HERE, TOOLS):
    if _p not in sys.path:
        sys.path.insert(0, _p)

import barrier  # noqa: E402
import floorplan  # noqa: E402
import instances  # noqa: E402
import netlist  # noqa: E402
import packing  # noqa: E402
import padcheck  # noqa: E402

BOARDS = ["io-board"]
PART_GAP = 0.5  # courtyard to courtyard inside a group: room for an iron tip on a hand-assembled board [choice]
BLOCK_GAP = 1.5  # between group blocks [choice]


def natural(ref: str):
    i = len(ref)
    while i and ref[i - 1].isdigit():
        i -= 1
    return (ref[:i], int(ref[i:]) if ref[i:] else 0)


def out_dir(board: str) -> str:
    d = os.environ.get("MCA_LAYOUT_OUT") or os.path.join(REPO, board, "build", "layout")
    os.makedirs(d, exist_ok=True)
    return d


# ====================================================================== inside KiCad's Python


def _inflate(b, d):
    return (b[0] - d, b[1] - d, b[2] + d, b[3] + d)


def inside_kicad(board_name: str, net_path: str, replace: bool, allow_missing: bool = False) -> int:
    import pcbnew  # noqa: F401
    import fitreport
    import kicad_io
    from schgen import project

    t0 = time.time()
    fpd = floorplan._fp_for_size()
    if fpd.get("two_sided"):
        return inside_two_sided(board_name, net_path, fpd, allow_missing)
    errs = floorplan.validate(fpd)
    if errs:
        print("floor-plan data errors:\n  " + "\n  ".join(errs))
        return 2
    W, H = fpd["size"]
    bdir = os.path.join(REPO, board_name)
    hier = project.load_hierarchy(os.path.join(bdir, "hierarchy.toml"))
    nl = netlist.load(net_path)
    infos = instances.from_hierarchy(hier)
    pin_nets = nl.pin_nets()
    libs = kicad_io.FootprintLibs(hier.lib_dir)
    pcb_path = os.environ.get("MCA_PCB_PATH") or os.path.join(bdir, f"{board_name}.kicad_pcb")
    excluded_refs = {r for r in os.environ.get("MCA_EXCLUDE", "").split(",") if r}
    board = pcbnew.LoadBoard(pcb_path)
    on_board = kicad_io.board_footprints(board)
    regions = {r["id"]: r for r in fpd["regions"]}
    rf_regions = set(fpd.get("rf_regions", []))
    anchors = {a["ref"]: a for a in fpd.get("anchors", [])}
    sheet_order = {e.name: k for k, e in enumerate(hier.sheets)}

    skipped, excluded, pad_rows, missing_info = [], [], [], []
    keep, new, refreshed, fp_changed = {}, {}, [], []
    removed_for_replace = 0
    for ref in sorted(nl.components, key=natural):
        c = nl.components[ref]
        if c.exclude_from_board or ref in excluded_refs:
            excluded.append(ref)
            if ref in on_board:
                board.Delete(on_board.pop(ref))
            continue
        info = instances.pick(infos[ref], c.instance) if ref in infos else None
        if info is None:
            missing_info.append(ref)
        existing = on_board.get(ref)
        lib_fp = libs.load(c.footprint)
        root_part = info is not None and info.sheet == ""
        if existing is not None and existing.GetFPIDAsString() != c.footprint:
            fp_changed.append((ref, existing.GetFPIDAsString(), c.footprint))
        if existing is not None and (not replace or root_part or lib_fp is None):
            keep[ref] = existing
            pad_rows.append((ref, existing.GetFPIDAsString(), c.sym_id, nl.component_pins(ref),
                             [p.GetNumber() for p in existing.Pads()]))
            continue
        if lib_fp is None:
            skipped.append({"ref": ref, "footprint": c.footprint, "value": c.value,
                            "footprint_todo": bool(info and info.footprint_todo),
                            "sheet": info.instance if info else c.instance})
            continue
        if existing is not None:  # --replace: re-create at a new position
            board.Delete(existing)
            removed_for_replace += 1
        new[ref] = lib_fp
        pad_rows.append((ref, c.footprint, c.sym_id, nl.component_pins(ref), [p.GetNumber() for p in lib_fp.Pads()]))

    # ---- refresh identity and nets of what stays (F8 would do the same)
    nets_cache: dict = {}
    for ref, fp in keep.items():
        kicad_io.set_identity(fp, nl.components[ref], nl.components[ref].sheetfile)
        kicad_io.set_nets(board, nets_cache, fp, pin_nets.get(ref, {}))
        refreshed.append(ref)

    findings = padcheck.check(pad_rows)
    pins_without_pad = {(r, p) for f in findings for r in f.refs for p in f.pins_without_pad}

    # ---- geometry of the new parts at their placement rotation
    geo = {}
    for ref, fp in new.items():
        rot = anchors.get(ref, {}).get("rot", 0)
        edge = kicad_io.geometry(fp)["edge"]  # the board-edge line is read at orientation 0
        fp.SetOrientationDegrees(rot)
        g = kicad_io.geometry(fp)
        g["edge"] = edge
        if g["crtyd"] is None:
            xs = [p["box"] for p in g["pads"]]
            g["crtyd"] = (min(b[0] for b in xs) - 0.25, min(b[1] for b in xs) - 0.25,
                          max(b[2] for b in xs) + 0.25, max(b[3] for b in xs) + 0.25) if xs else (-0.5, -0.5, 0.5, 0.5)
            g["no_courtyard"] = True
        g["courtyard_only"] = g["crtyd"]
        if g["keepout"]:  # the packing box also covers the footprint's own keep-out rule areas
            k, c = g["keepout"], g["crtyd"]
            g["crtyd"] = (min(k[0], c[0]), min(k[1], c[1]), max(k[2], c[2]), max(k[3], c[3]))
        g["rot"] = rot
        geo[ref] = g

    # ---- isolation-barrier side of every part (head: ISO net class); boards without one get "plain"/"" only
    def tag_of(ref):
        return barrier.part_tag(pin_nets.get(ref, {}).values(), hier.netclass_patterns)

    # under-breakout regions are low-only only while the breakout is on the board (an --exclude U401 experiment
    # turns them into ordinary regions)
    gps_off = any(a.get("multi_courtyard") and a["ref"] in excluded_refs for a in fpd.get("anchors", []))
    low_regions = [] if gps_off else [r for r in fpd["regions"] if r.get("low_only")]
    if gps_off:
        for r in fpd["regions"]:
            r.pop("low_only", None)
    tall = {ref for ref in nl.components
            if nl.components[ref].footprint.startswith(floorplan.TALL_PREFIXES)}

    # ---- obstacles: parts staying on the board, hole keep-outs, reserved boxes
    margin = fpd["edge_margin"]
    inner = (margin, margin, W - margin, H - margin)
    obstacles: list = []
    obstacle_tags: list = []
    kept_boxes = {}
    for ref, fp in keep.items():
        b = kicad_io.fp_box(fp, with_keepout=True)
        kept_boxes[ref] = b
        if fp.GetReference().startswith("H") and ref in infos and infos[ref][0].sheet == "":
            obstacles.append(_inflate(b, fpd["hole_keepout"]))
            obstacle_tags.append(tag_of(ref))
        else:
            for bb in kicad_io.fp_boxes(fp):
                obstacles.append(bb)
                obstacle_tags.append(tag_of(ref))
    reserved = fpd.get("reserved", [])
    for r in reserved:
        obstacles.append(r["box"])
        obstacle_tags.append("")

    # ---- anchors first
    placed: dict[str, tuple] = {}  # ref -> (x, y, rot, box, region where it landed)
    overhang_ok = set()
    multi: dict[str, list] = {}  # anchors whose separate courtyard outlines are the obstacles (not their bbox)
    for ref, a in anchors.items():
        if a.get("multi_courtyard") and ref in keep:
            multi[ref] = kicad_io.fp_boxes(keep[ref])
    for ref, a in anchors.items():
        if ref not in new:
            continue
        g = geo[ref]
        if "at" in a:
            x, y = a["at"]
        else:
            el = floorplan.rotate_edge_line(g["edge"][1], g["rot"], g["edge"][0]) if g["edge"] else None
            x, y = floorplan.anchor_position(a, g["crtyd"], el, W, H)
            overhang_ok.add(ref)
        c = g["crtyd"]
        box = (x + c[0], y + c[1], x + c[2], y + c[3])
        placed[ref] = (x, y, g["rot"], box, "anchor")
        if a.get("overhang"):
            overhang_ok.add(ref)
        if a.get("multi_courtyard"):
            multi[ref] = [(x + p[0], y + p[1], x + p[2], y + p[3]) for p in g["crtyd_parts"]]
            obstacles.extend(multi[ref])
            obstacle_tags.extend([tag_of(ref)] * len(multi[ref]))
        elif "at" not in a or not any(ref in r.get("for_refs", []) for r in reserved):
            obstacles.append(box)
            obstacle_tags.append(tag_of(ref))

    # ---- assign the rest to regions, group them into blocks
    part_region: dict[str, str | None] = {}
    for ref in nl.components:
        info = instances.pick(infos[ref], nl.components[ref].instance) if ref in infos else None
        part_region[ref] = (floorplan.region_for(fpd, info.sheet, info.instance, info.group, ref)
                            if info and info.sheet else None)
        if ref in tall and part_region[ref] in {r["id"] for r in low_regions}:
            part_region[ref] = (regions[part_region[ref]].get("spill") or [None])[0] or fpd.get("tall_fallback")
    unassigned = sorted((r for r in new if part_region.get(r) is None and r not in placed), key=natural)

    blocks_by_region: dict[str, list] = {}
    edge_first_by_region: dict[str, list] = {}
    edge_first = set(fpd.get("edge_first", []))
    groups: dict[tuple, list] = {}
    for ref in new:
        if ref in placed or part_region.get(ref) is None:
            continue
        info = instances.pick(infos[ref], nl.components[ref].instance)
        c = geo[ref]["crtyd"]
        it = packing.Item(ref, c[2] - c[0], c[3] - c[1], (info.part_order,), tag_of(ref))
        reg = part_region[ref]
        if ref in edge_first:
            edge_first_by_region.setdefault(reg, []).append(it)
            continue
        key = (reg, sheet_order.get(info.sheet, 999), info.index, info.group_order, info.instance, info.group, it.tag)
        groups.setdefault(key, []).append(it)
    for key in sorted(groups):
        reg = key[0]
        rb = packing.intersect(regions[reg]["box"], inner) or regions[reg]["box"]
        blk = packing.pack_group(f"{key[4]}/{key[5]}" + (f"[{key[6]}]" if key[6] else ""), groups[key],
                                 rb[2] - rb[0], PART_GAP, barrier.tag_gap)
        blocks_by_region.setdefault(reg, []).append(blk)

    def occupied():
        """Everything a new part must avoid, with its barrier tag."""
        return (obstacles + [p[3] for k, p in placed.items() if k not in multi],
                obstacle_tags + [tag_of(k) for k in placed if k not in multi])

    spill_log = []
    leftovers: dict[str, list] = {}
    for r in fpd["regions"]:
        rid = r["id"]
        rb = packing.intersect(r["box"], inner)
        if rb is None:
            continue
        ef = edge_first_by_region.get(rid, [])
        if ef:
            obs, otags = occupied()
            res = packing.place_items(ef, rb, obs, PART_GAP, r["origin"], otags, barrier.tag_gap)
            for k, b in res.boxes.items():
                placed[k] = (None, None, geo[k]["rot"], b, rid)
            leftovers.setdefault(rid, []).extend(i for i in ef if i.key in res.unplaced)
        blks = blocks_by_region.get(rid, [])
        if not blks:
            continue
        obs, otags = occupied()
        res = packing.place_blocks(blks, rb, obs, r["origin"], BLOCK_GAP, PART_GAP, PART_GAP, otags, barrier.tag_gap)
        for k, b in res.boxes.items():
            placed[k] = (None, None, geo[k]["rot"], b, rid)
        sizes = {k: v for blk in blks for k, v in blk.sizes.items()}
        leftovers.setdefault(rid, []).extend(packing.Item(k, *sizes[k], (), tag_of(k)) for k in res.unplaced)
        if res.split_blocks:
            spill_log.append({"region": rid, "split_blocks": res.split_blocks})

    # ---- spill: neighbours in order, then anywhere on the board
    for rid, items in leftovers.items():
        todo = list(items)
        for target in regions[rid].get("spill", []) + ["<board>"]:
            if not todo:
                break
            tb = inner if target == "<board>" else packing.intersect(regions[target]["box"], inner)
            if tb is None:
                continue
            low_target = target != "<board>" and regions[target].get("low_only")
            cand = [i for i in todo if not (low_target and i.key in tall)]
            if not cand:
                continue
            origin = "top-left" if target == "<board>" else regions[target]["origin"]
            obs, otags = occupied()
            res = packing.place_items([i for i in cand if i.key not in tall], tb, obs, PART_GAP, origin, otags,
                                      barrier.tag_gap)
            # tall parts never land under the GPS breakout: its region is an obstacle for them
            obs2 = obs + [r["box"] for r in low_regions] + list(res.boxes.values())
            res2 = packing.place_items([i for i in cand if i.key in tall], tb, obs2, PART_GAP, origin,
                                       otags + [""] * (len(obs2) - len(otags)), barrier.tag_gap)
            res.boxes.update(res2.boxes)
            for k, b in res.boxes.items():
                placed[k] = (None, None, geo[k]["rot"], b, target)
            if res.boxes:
                spill_log.append({"from": rid, "to": target, "refs": sorted(res.boxes, key=natural)})
            todo = [i for i in todo if i.key not in res.boxes]
        if todo:
            spill_log.append({"from": rid, "to": None, "refs": sorted((i.key for i in todo), key=natural)})
    if unassigned:
        items = [packing.Item(r, geo[r]["crtyd"][2] - geo[r]["crtyd"][0], geo[r]["crtyd"][3] - geo[r]["crtyd"][1],
                              (), tag_of(r)) for r in unassigned]
        obs, otags = occupied()
        res = packing.place_items(items, inner, obs, PART_GAP, "top-left", otags, barrier.tag_gap)
        for k, b in res.boxes.items():
            placed[k] = (None, None, geo[k]["rot"], b, "<board>")
        spill_log.append({"from": "<no region>", "to": "<board>", "refs": sorted(res.boxes, key=natural)})

    unplaced = sorted((r for r in new if r not in placed), key=natural)

    # ---- apply
    n_pads = 0
    for ref, fp in new.items():
        if ref not in placed:
            continue
        x, y, rot, box, _ = placed[ref]
        c = geo[ref]["crtyd"]
        if x is None:
            x, y = box[0] - c[0], box[1] - c[1]
        kicad_io.place(fp, x, y, rot)
        board.Add(fp)
        kicad_io.set_identity(fp, nl.components[ref], nl.components[ref].sheetfile)
        n_pads += kicad_io.set_nets(board, nets_cache, fp, pin_nets.get(ref, {}))

    board.GetTitleBlock().SetComment(
        1, "Parts placed by tools/pcbgen/populate.py: first floor plan by block, NOT final placement, no routing")
    draw = [{"label": r["label"], "box": r["box"], "text": r.get("text", 1.5)} for r in fpd["regions"]]
    draw += [{"label": "RESERVED: " + r["label"], "box": r["box"], "text": 1.0} for r in reserved]
    first = not any(g.GetName() == kicad_io.GROUP_NAME for g in board.Groups())
    kicad_io.redraw_regions(board, draw, first_run_cleanup=first)

    board.Save(pcb_path)

    # ---- checks on the saved board: overlaps, outline, reconciliation
    board = pcbnew.LoadBoard(pcb_path)
    boxes, all_pads, part_boxes = {}, {}, {}
    for fp in board.GetFootprints():
        boxes[fp.GetReference()] = kicad_io.fp_box(fp, with_keepout=True)
        for i, bb in enumerate(kicad_io.fp_boxes(fp)):
            part_boxes[f"{fp.GetReference()}#{i}"] = bb
        for p in fp.Pads():
            nm = p.GetNetname()
            if p.GetNumber() and nm and not netlist.is_unconnected(nm):
                all_pads[(fp.GetReference(), p.GetNumber())] = nm
    overlaps = [(a.split("#")[0], b.split("#")[0]) for a, b in packing.overlapping_pairs(part_boxes)
                if a.split("#")[0] != b.split("#")[0]]
    # nothing taller than 6 mm under the GPS breakout (low_only regions)
    tall_under = sorted({r for r, b in boxes.items() for lr in low_regions
                         if r in tall and r not in multi and packing.intersect(b, lr["box"])}, key=natural)
    outline = (0.0, 0.0, W, H)
    off_board = sorted((r for r, b in boxes.items() if not packing.inside(b, outline) and r not in overhang_ok
                        and not (r in keep and r in anchors)), key=natural)
    overhang = sorted((r for r, b in boxes.items() if not packing.inside(b, outline) and r not in off_board), key=natural)

    skipped_refs = {s["ref"] for s in skipped} | set(excluded) | set(unplaced)
    rt_nets = {n: nodes for n, nodes in nl.nets.items() if not netlist.is_unconnected(n)}
    rt_nodes = {(r, p): n for n, nodes in rt_nets.items() for r, p in nodes}
    exp_nodes = {k: v for k, v in rt_nodes.items() if k[0] not in skipped_refs and k not in pins_without_pad}
    recon = {
        "round_trip_nets": len(rt_nets), "round_trip_pins": len(rt_nodes),
        "pins_on_skipped_parts": sum(1 for k in rt_nodes if k[0] in skipped_refs),
        "pins_without_pad": sum(1 for k in rt_nodes if k in pins_without_pad),
        "nets_left_empty": sorted(n for n, nodes in rt_nets.items()
                                  if not any((r, p) in exp_nodes for r, p in nodes)),
        "expected_pins": len(exp_nodes), "expected_nets": len(set(exp_nodes.values())),
        "board_pins": len(all_pads), "board_nets": len(set(all_pads.values())),
        "missing_on_board": sorted(f"{r}.{p} {n}" for (r, p), n in exp_nodes.items() if (r, p) not in all_pads),
        "extra_on_board": sorted(f"{r}.{p} {n}" for (r, p), n in all_pads.items() if (r, p) not in exp_nodes),
        "wrong_net": sorted(f"{r}.{p} board {all_pads[(r, p)]} schematic {n}" for (r, p), n in exp_nodes.items()
                            if (r, p) in all_pads and all_pads[(r, p)] != n),
    }
    recon["exact"] = not (recon["missing_on_board"] or recon["extra_on_board"] or recon["wrong_net"])

    # ---- fit report
    obst_for_fit = [r["box"] for r in reserved] + [_inflate(kept_boxes[r], fpd["hole_keepout"])
                                                   for r in kept_boxes if r.startswith("H") and infos.get(r, [None])[0]
                                                   and infos[r][0].sheet == ""]
    fit_parts = []
    for ref in nl.components:
        if ref in excluded:
            continue
        b = boxes.get(ref)
        reg = part_region.get(ref)
        if ref in anchors and reg is None:
            info = instances.pick(infos[ref], nl.components[ref].instance) if ref in infos else None
            reg = floorplan.region_for(fpd, info.sheet, info.instance, info.group, ref) if info else None
        # only the on-board part of a courtyard counts (edge-launch connectors overhang the edge by design)
        if b and ref in multi:  # the breakout counts as its sockets + standoffs; the space under it is a region
            a = sum(packing.area(packing.intersect(pb, outline) or (0, 0, 0, 0)) for pb in multi[ref])
        else:
            ib = packing.intersect(b, outline) if b else None
            a = packing.area(ib) if ib else 0.0
        landed = placed[ref][4] if ref in placed else reg
        # meteor: count each part in the region its courtyard centre actually lies in (spill included), so the
        # per-region fill is the real density on the board; parts outside every region box are counted for the
        # board total only
        bo = packing.intersect(b, outline) if b else None  # the on-board part (LED nuts hang over the edge)
        if bo:
            cx, cy = (bo[0] + bo[2]) / 2, (bo[1] + bo[3]) / 2
            hit = [r["id"] for r in fpd["regions"] if r["box"][0] <= cx <= r["box"][2] and r["box"][1] <= cy <= r["box"][3]]
            reg = hit[-1] if hit else None
            landed = reg
        fit_parts.append({"ref": ref, "region": reg, "area": a, "skipped": b is None,
                          "bottom_ok": fitreport.bottom_eligible(nl.components[ref].footprint, a, reg in rf_regions),
                          "placed_region": reg if landed == "anchor" else landed})
    rows = fitreport.region_rows(fpd["regions"], fit_parts, inner, obst_for_fit)
    total_area = sum(p["area"] for p in fit_parts)
    usable_board = fitreport.usable_area(inner, inner, obst_for_fit)
    movable = sum(p["area"] for p in fit_parts if p["bottom_ok"])
    report = {
        "board": board_name, "seconds": round(time.time() - t0, 1),
        "components": len(nl.components), "excluded_from_board": excluded,
        "kept_in_place": len(keep), "placed_now": len([r for r in new if r in placed]),
        "removed_for_replace": removed_for_replace, "unplaced": unplaced,
        "skipped": skipped, "footprint_changed": fp_changed, "no_spec_info": missing_info,
        "no_region": unassigned, "spill": spill_log,
        "pad_findings": [{"footprint": f.footprint, "symbol": f.symbol, "pins_without_pad": f.pins_without_pad,
                          "pads_without_pin": f.pads_without_pin, "refs": sorted(f.refs, key=natural)}
                         for f in findings],
        "reconciliation": recon,
        "overlaps": overlaps, "off_board": off_board, "edge_overhang_allowed": overhang, "tall_under_gps": tall_under,
        "outline": [W, H],
        "no_courtyard": sorted((r for r in geo if geo[r].get("no_courtyard")), key=natural),
        "fit": {"regions": rows, "board_usable_mm2": round(usable_board, 1),
                "board_courtyard_mm2": round(total_area, 1),
                "board_util": round(total_area / usable_board, 3) if usable_board else None,
                "bottom_movable_mm2": round(movable, 1)},
    }
    od = out_dir(board_name)
    with open(os.path.join(od, "populate.json"), "w", encoding="utf-8") as fh:
        json.dump(report, fh, indent=1)
    with open(os.path.join(od, "fit-report.md"), "w", encoding="utf-8") as fh:
        fh.write(render_fit_markdown(report))
    print_summary(report)
    # every part must be on the board: a missing footprint file fails unless --allow-missing (D-116: none left)
    bad = overlaps or off_board or not recon["exact"] or unplaced or (skipped and not allow_missing) or tall_under
    if tall_under:
        print(f"  FAIL: tall parts under the GPS breakout: {', '.join(tall_under)}")
    if unplaced:
        print(f"  FAIL: {len(unplaced)} part(s) could not be placed anywhere: {', '.join(unplaced)}")
    if skipped and not allow_missing:
        print(f"  FAIL: {len(skipped)} part(s) skipped (footprint file missing): "
              f"{', '.join(x['ref'] for x in skipped[:20])}; --allow-missing to accept")
    return 1 if bad else 0


# ====================================================================== two-sided placement (decision 16)

THT_GAP = 0.5  # back-side courtyard to a through-hole pad (an iron must reach the joint) [choice]


def inside_two_sided(board_name: str, net_path: str, fpd: dict, allow_missing: bool = False) -> int:
    """Real placement of the head I/O board: every part re-placed from the floor plan (anchors), the back filled
    part by part next to what each part connects to, then the test points into their top zones. Written
    2026-11-26 (decision 16: 95 x 97 mm, small parts on the back, four layers)."""
    import pcbnew  # noqa: F401
    import fitreport
    import kicad_io
    import twoside
    from schgen import project

    t0 = time.time()
    W, H = fpd["size"]
    bdir = os.path.join(REPO, board_name)
    hier = project.load_hierarchy(os.path.join(bdir, "hierarchy.toml"))
    nl = netlist.load(net_path)
    infos = instances.from_hierarchy(hier)
    pin_nets = nl.pin_nets()
    libs = kicad_io.FootprintLibs(hier.lib_dir)
    pcb_path = os.environ.get("MCA_PCB_PATH") or os.path.join(bdir, f"{board_name}.kicad_pcb")
    board = pcbnew.LoadBoard(pcb_path)
    on_board = kicad_io.board_footprints(board)
    anchors = {a["ref"]: a for a in fpd["anchors"]}
    margin = fpd["edge_margin"]
    inner = (margin, margin, W - margin, H - margin)
    rails = set(fpd.get("rails", []))

    # ---- 1. which parts; everything is placed again except the mounting holes make_board.py drew
    skipped, excluded, pad_rows = [], [], []
    new, keep = {}, {}
    for ref in sorted(nl.components, key=natural):
        c = nl.components[ref]
        if c.exclude_from_board:
            excluded.append(ref)
            continue
        existing = on_board.get(ref)
        if existing is not None and c.footprint.startswith("MountingHole") and existing.GetFPIDAsString() == c.footprint:
            keep[ref] = existing
            pad_rows.append((ref, c.footprint, c.sym_id, nl.component_pins(ref), [p.GetNumber() for p in existing.Pads()]))
            continue
        if existing is not None:
            board.Delete(existing)
        lib_fp = libs.load(c.footprint)
        if lib_fp is None:
            skipped.append({"ref": ref, "footprint": c.footprint, "value": c.value, "footprint_todo": False,
                            "sheet": c.instance})
            continue
        new[ref] = lib_fp
        pad_rows.append((ref, c.footprint, c.sym_id, nl.component_pins(ref), [p.GetNumber() for p in lib_fp.Pads()]))
    nets_cache: dict = {}
    for ref, fp in keep.items():
        kicad_io.set_identity(fp, nl.components[ref], nl.components[ref].sheetfile)
        kicad_io.set_nets(board, nets_cache, fp, pin_nets.get(ref, {}))
    findings = padcheck.check(pad_rows)

    side = {}
    for ref in new:
        side[ref] = anchors[ref].get("side", "top") if ref in anchors else \
            twoside.side_of(ref, nl.components[ref].footprint, fpd.get("side_override"))

    gcache: dict = {}

    def geo(ref, rot):
        key = (nl.components[ref].footprint, rot, side[ref])
        if key not in gcache:
            gcache[key] = kicad_io.geometry_sided(libs.load(key[0]), rot, side[ref])
        return gcache[key]

    placed: dict[str, dict] = {}
    pad_pos: dict = {}
    tht: list = []  # (box, ref) of every through-hole / NPTH pad: an obstacle for back-side parts

    def record(ref, x, y, rot, g=None, s=None):
        g = g or geo(ref, rot)
        c = g["crtyd"]
        box = (x + c[0], y + c[1], x + c[2], y + c[3])
        boxes = [(x + b[0], y + b[1], x + b[2], y + b[3]) for b in g["crtyd_parts"]] or [box]
        placed[ref] = {"x": x, "y": y, "rot": rot, "side": s or side[ref], "box": box, "boxes": boxes}
        for p in g["pads"]:
            if p["num"]:
                pad_pos[(ref, p["num"])] = (x + p["xy"][0], y + p["xy"][1])
            if p["tht"]:
                b = p["box"]
                tht.append(((x + b[0], y + b[1], x + b[2], y + b[3]), ref))

    for ref, fp in keep.items():  # mounting holes (both sides)
        pos = fp.GetPosition()
        g = kicad_io.geometry_sided(fp, fp.GetOrientationDegrees(), "top")
        record(ref, kicad_io.to_mm(pos.x), kicad_io.to_mm(pos.y), 0, g, "top")

    # ---- 2. anchors (plugs, header, GPS, sources, trimmers, power parts, fuses ...)
    for ref, a in anchors.items():
        if ref not in new:
            continue
        rot = a.get("rot", 0)
        g = geo(ref, rot)
        if "at" in a:
            x, y = a["at"]
        else:
            fresh = libs.load(nl.components[ref].footprint)
            edge = kicad_io.geometry(fresh)["edge"]
            el = floorplan.rotate_edge_line(edge[1], rot, edge[0]) if edge else None
            x, y = floorplan.anchor_position(a, g["crtyd"], el, W, H)
        record(ref, x, y, rot)

    def forbidden(ref, s):
        return [k["box"] for k in fpd["keepouts"] if k["side"] in (s, "both") and ref not in k.get("allow", [])]

    def obstacles(ref, s):
        obs, gaps = [], []
        for r, p in placed.items():
            if r == ref:
                continue
            if p["side"] == s or r in keep:
                obs += p["boxes"]
                gaps += [PART_GAP] * len(p["boxes"])
        if s == "bottom":
            obs += [b for b, r in tht if r != ref]
            gaps += [THT_GAP] * (len(obs) - len(gaps))
        return obs, gaps

    def try_place(ref, target, allowed, radius):
        best = None
        for rot in (0, 90):
            g = geo(ref, rot)
            c = g["crtyd"]
            w, h = c[2] - c[0], c[3] - c[1]
            obs, gaps = obstacles(ref, side[ref])
            r = twoside.place_near(w, h, target, obs, PART_GAP, allowed, forbidden(ref, side[ref]), radius,
                                   obstacle_gaps=gaps)
            if r is None:
                continue
            d = (((r[0] + r[2]) / 2 - target[0]) ** 2 + ((r[1] + r[3]) / 2 - target[1]) ** 2) ** 0.5
            if best is None or d < best[0] - 1e-6:
                best = (d, rot, r)
        if best is None:
            return False
        _, rot, r = best
        c = geo(ref, rot)["crtyd"]
        record(ref, r[0] - c[0], r[1] - c[1], rot)
        return True

    net_parts: dict[str, set] = {}
    for r, pins in pin_nets.items():
        for n in pins.values():
            net_parts.setdefault(n, set()).add(r)

    def sheet_of(ref):
        return infos[ref][0].sheet if ref in infos else ""

    def fallback_target(ref):
        same = [p for r, p in placed.items() if sheet_of(r) == sheet_of(ref) and r not in keep]
        if same:
            return (sum((p["box"][0] + p["box"][2]) / 2 for p in same) / len(same),
                    sum((p["box"][1] + p["box"][3]) / 2 for p in same) / len(same))
        return (W / 2, H / 2)

    unplaced = []

    def place_top_rest(refs):
        for ref in sorted(refs, key=lambda r: (sheet_of(r), natural(r))):
            t = twoside.net_target(ref, pin_nets, pad_pos, rails - {"V12", "V12_IO", "V5A", "V_LED", "V3P3_T",
                                                                      "HUB_3V3", "/01_power/V12_P"}, set(placed)) \
                or fallback_target(ref)
            zs = fpd["tp_zones"].get(sheet_of(ref), list(fpd["zones"]))
            for z in zs:
                zb = packing.intersect(fpd["zones"][z], inner)
                if zb and try_place(ref, t, zb, 150.0):
                    break
            else:
                unplaced.append(ref)

    # ---- 3. through-hole top parts that are not anchors (the Keystone test loops) go first: their pins come out
    #         on the back, where the small parts must keep clear of them
    place_top_rest([r for r in new if side[r] == "top" and r not in placed and geo(r, 0)["tht"]])
    # ---- 4. the back: named targets first (ICs), then decoupling capacitors at their IC's supply pin, then the
    #         rest one by one, always the part with the most connections to parts already placed
    back = [r for r in new if side[r] == "bottom" and r not in placed]
    targets = fpd.get("back_targets", {})
    decap = fpd.get("decap_of", {})
    def place_decaps(ic):
        for ref in sorted((r for r in back if decap.get(r, ("",))[0] == ic and r not in placed), key=natural):
            t = pad_pos.get((ic, decap[ref][1])) or fallback_target(ref)
            if not (try_place(ref, t, inner, 25.0) or try_place(ref, t, inner, 150.0)):
                unplaced.append(ref)

    for ic in sorted({d[0] for d in decap.values()}, key=natural):  # capacitors of the top-side parts first
        if ic in placed:
            place_decaps(ic)
    for ref in sorted((r for r in back if r in targets), key=natural):
        if not (try_place(ref, targets[ref], inner, 25.0) or try_place(ref, targets[ref], inner, 150.0)):
            unplaced.append(ref)
            continue
        place_decaps(ref)
    todo = [r for r in back if r not in placed and r not in unplaced]
    done = set(placed)
    while todo:
        todo.sort(key=lambda r: (-twoside.connections_to_placed(r, pin_nets, rails, done, net_parts), natural(r)))
        ref = todo.pop(0)
        t = twoside.net_target(ref, pin_nets, pad_pos, rails, done) or fallback_target(ref)
        if try_place(ref, t, inner, 25.0) or try_place(ref, t, inner, 150.0):
            done.add(ref)
        else:
            unplaced.append(ref)

    # ---- 5. the rest of the top (test pads): into their sheet's zones, next to what they test
    place_top_rest([r for r in new if side[r] == "top" and r not in placed])

    # ---- 6. write the board
    for ref, fp in new.items():
        if ref not in placed:
            continue
        p = placed[ref]
        fp.SetOrientationDegrees(p["rot"])
        board.Add(fp)
        if p["side"] == "bottom":
            fp.Flip(fp.GetPosition(), pcbnew.FLIP_DIRECTION_LEFT_RIGHT)
        fp.SetPosition(pcbnew.VECTOR2I(kicad_io.mm(p["x"]), kicad_io.mm(p["y"])))
        kicad_io.set_identity(fp, nl.components[ref], nl.components[ref].sheetfile)
        kicad_io.set_nets(board, nets_cache, fp, pin_nets.get(ref, {}))
        # reference text: on the fabrication layer only (the drawings in exports/ carry every reference); the
        # silkscreen keeps the outlines. Plugs, the header, fuses, trimmers, test points and the GPS keep theirs.
        keep_silk = (ref.startswith(("J", "U401", "RV")) or ref == "F101") and not ref.startswith("JP")
        fp.Reference().SetVisible(keep_silk)
        fp.Value().SetVisible(False)  # values are in the parts list; the fab drawings show references only
    board.GetTitleBlock().SetComment(
        1, "Two-sided placement by tools/pcbgen/populate.py (floor plan: tools/pcbgen/floorplan.py); NOT routed")
    draw = [{"label": f"zone {k}", "box": v, "text": 0.8, "width": 0.1} for k, v in fpd["zones"].items()]
    for k in fpd["keepouts"]:
        if k["side"] in ("top", "both"):
            draw.append({"label": k["label"] if k["side"] == "top" else "", "box": k["box"], "text": 0.7,
                         "width": 0.1})
        if k["side"] in ("bottom", "both"):
            draw.append({"label": "BACK: " + k["label"], "box": k["box"], "text": 0.7, "width": 0.1,
                         "layer": "Eco1_User", "mirror": True})
    first = not any(g.GetName() == kicad_io.GROUP_NAME for g in board.Groups())
    kicad_io.redraw_regions(board, draw, first_run_cleanup=first)
    kicad_io.add_texts(board, fpd.get("texts", []))
    board.Save(pcb_path)

    # ---- 7. checks on the saved board
    board = pcbnew.LoadBoard(pcb_path)
    per_side = {"top": {}, "bottom": {}}
    boxes, all_pads, fps = {}, {}, {}
    for fp in board.GetFootprints():
        r = fp.GetReference()
        fps[r] = fp
        s = "bottom" if fp.IsFlipped() else "top"
        bl = kicad_io.fp_boxes(fp)
        boxes[r] = (s, kicad_io.fp_box(fp, with_keepout=True), bl)
        for i, bb in enumerate(bl):
            per_side[s][f"{r}#{i}"] = bb
        if r in keep:  # mounting holes count on both sides
            per_side["bottom"][f"{r}#b"] = bl[0]
        for p in fp.Pads():
            nm = p.GetNetname()
            if p.GetNumber() and nm and not netlist.is_unconnected(nm):
                all_pads[(r, p.GetNumber())] = nm
    overlaps = []
    for s, d in per_side.items():
        overlaps += [(s, a.split("#")[0], b.split("#")[0]) for a, b in packing.overlapping_pairs(d)
                     if a.split("#")[0] != b.split("#")[0]]
    outline = (0.0, 0.0, W, H)
    edge_refs = {a["ref"] for a in fpd["anchors"] if "edge" in a}
    off_board = sorted((r for r, (s, b, _) in boxes.items() if not packing.inside(b, outline) and r not in edge_refs),
                       key=natural)
    back_problems = []
    for r, (s, b, bl) in boxes.items():
        if s != "bottom":
            continue
        fp = fps[r]
        is_tht = any(p.GetAttribute() in (pcbnew.PAD_ATTRIB_PTH, pcbnew.PAD_ATTRIB_NPTH) for p in fp.Pads())
        back_problems += twoside.back_rule_problems(r, fp.GetFPIDAsString(), is_tht)
        for tb, tr in tht:
            if tr != r and packing.overlaps(b, tb, 0.0):
                back_problems.append(f"{r}: courtyard over a through-hole pad of {tr}")
                break
    keepout_hits = []
    for k in fpd["keepouts"]:
        for r, (s, b, bl) in boxes.items():
            if r in keep or r in k.get("allow", []) or k["side"] not in (s, "both"):
                continue
            if any(packing.intersect(x, k["box"]) for x in bl):
                keepout_hits.append(f"{r} ({s}) in keep-out '{k['label']}'")
    tall_under_gps = sorted(r for r, (s, b, bl) in boxes.items() if s == "top" and r != "U401"
                            and packing.intersect(b, fpd["gps"]["box"])
                            and twoside.height_of(fps[r].GetFPIDAsString())[0] > 6.0)

    skipped_refs = {s["ref"] for s in skipped} | set(excluded) | set(unplaced)
    pins_without_pad = {(r, p) for f in findings for r in f.refs for p in f.pins_without_pad}
    rt_nets = {n: nodes for n, nodes in nl.nets.items() if not netlist.is_unconnected(n)}
    rt_nodes = {(r, p): n for n, nodes in rt_nets.items() for r, p in nodes}
    exp_nodes = {k: v for k, v in rt_nodes.items() if k[0] not in skipped_refs and k not in pins_without_pad}
    recon = {
        "round_trip_nets": len(rt_nets), "round_trip_pins": len(rt_nodes),
        "pins_on_skipped_parts": sum(1 for k in rt_nodes if k[0] in skipped_refs),
        "pins_without_pad": sum(1 for k in rt_nodes if k in pins_without_pad),
        "expected_pins": len(exp_nodes), "expected_nets": len(set(exp_nodes.values())),
        "board_pins": len(all_pads), "board_nets": len(set(all_pads.values())),
        "missing_on_board": sorted(f"{r}.{p} {n}" for (r, p), n in exp_nodes.items() if (r, p) not in all_pads),
        "extra_on_board": sorted(f"{r}.{p} {n}" for (r, p), n in all_pads.items() if (r, p) not in exp_nodes),
        "wrong_net": sorted(f"{r}.{p} board {all_pads[(r, p)]} schematic {n}" for (r, p), n in exp_nodes.items()
                            if (r, p) in all_pads and all_pads[(r, p)] != n),
    }
    recon["exact"] = not (recon["missing_on_board"] or recon["extra_on_board"] or recon["wrong_net"])

    # ---- 8. fit per side and per report region (a part counts in the region its courtyard centre lies in)
    hole_boxes = [b for k in fpd["keepouts"] if k["side"] == "both" for b in [k["box"]]]
    usable_board = fitreport.usable_area(inner, inner, hole_boxes)
    sides = {}
    for s in ("top", "bottom"):
        mine = {r: v for r, v in boxes.items() if v[0] == s and r not in keep}
        area = sum(sum(packing.area(packing.intersect(x, outline) or (0, 0, 0, 0)) for x in v[2]) for v in mine.values())
        rows = []
        for reg in fpd["report_regions"]:
            rb = packing.intersect(reg["box"], inner)
            u = fitreport.usable_area(rb, inner, hole_boxes) if rb else 0.0
            inr = [r for r, v in mine.items() if reg["box"][0] <= (v[1][0] + v[1][2]) / 2 <= reg["box"][2]
                   and reg["box"][1] <= (v[1][1] + v[1][3]) / 2 <= reg["box"][3]]
            a = sum(sum(packing.area(packing.intersect(x, rb) or (0, 0, 0, 0)) for x in mine[r][2]) for r in inr) if rb else 0
            rows.append({"id": reg["id"], "label": reg["label"], "parts": len(inr), "courtyard_mm2": round(a, 1),
                         "usable_mm2": round(u, 1), "util": round(a / u, 3) if u else None,
                         "verdict": fitreport.verdict(a / u) if u else "-"})
        sides[s] = {"parts": len(mine), "courtyard_mm2": round(area, 1), "usable_mm2": round(usable_board, 1),
                    "util": round(area / usable_board, 3), "regions": rows}
    report = {
        "board": board_name, "two_sided": True, "seconds": round(time.time() - t0, 1),
        "components": len(nl.components), "excluded_from_board": excluded, "kept_in_place": len(keep),
        "placed_now": len([r for r in new if r in placed]), "unplaced": sorted(unplaced, key=natural),
        "skipped": skipped, "pad_findings": [{"footprint": f.footprint, "symbol": f.symbol,
                                              "pins_without_pad": f.pins_without_pad,
                                              "pads_without_pin": f.pads_without_pin, "refs": sorted(f.refs, key=natural)}
                                             for f in findings],
        "reconciliation": recon, "overlaps": overlaps, "off_board": off_board, "back_problems": back_problems,
        "keepout_hits": keepout_hits, "tall_under_gps": tall_under_gps, "outline": [W, H],
        "sides": sides, "by_side": {s: sorted((r for r, v in boxes.items() if v[0] == s), key=natural)
                                    for s in ("top", "bottom")},
        "fibre": fpd.get("fibre"), "gps": fpd.get("gps"),
    }
    od = out_dir(board_name)
    with open(os.path.join(od, "populate.json"), "w", encoding="utf-8") as fh:
        json.dump(report, fh, indent=1)
    with open(os.path.join(od, "fit-report.md"), "w", encoding="utf-8") as fh:
        fh.write(render_fit_markdown_two_sided(report))
    r = report["reconciliation"]
    print(f"[{board_name}] two-sided: {report['placed_now']} placed ({len(report['by_side']['top'])} top incl. holes, "
          f"{len(report['by_side']['bottom'])} back), unplaced {len(unplaced)}, {report['seconds']} s")
    print(f"  nets: {r['expected_nets']} / {r['expected_pins']} expected, board {r['board_nets']} / {r['board_pins']}: "
          f"{'EXACT' if r['exact'] else 'MISMATCH'}")
    for s in ("top", "bottom"):
        x = sides[s]
        print(f"  {s:6s}: {x['parts']} parts, {x['courtyard_mm2']} mm2 of {x['usable_mm2']} = {100 * x['util']:.0f} %")
    for k in ("overlaps", "off_board", "back_problems", "keepout_hits", "tall_under_gps", "unplaced"):
        for e in report[k][:25]:
            print(f"  FAIL {k}: {e}")
    bad = (overlaps or off_board or back_problems or keepout_hits or tall_under_gps or unplaced or not recon["exact"]
           or (skipped and not allow_missing))
    return 1 if bad else 0


def render_fit_markdown_two_sided(rep: dict) -> str:
    lines = [f"# Fit report: {rep['board']} (two-sided placement)", "",
             "Generated by tools/pcbgen/populate.py from the floor plan in tools/pcbgen/floorplan.py. Fill = parts' "
             "courtyard area / usable area (inside the 1 mm edge margin, minus the four M3 standoff keep-outs). "
             "Courtyards already include the IPC courtyard margin; the 0.5 mm hand-assembly gap between courtyards "
             "comes on top. Guide [rule of thumb]: <= 45 % comfortable, 45-65 % tight but routable with care, "
             "> 65 % overfull.", ""]
    for s, name in (("top", "Top (component side, faces the person)"), ("bottom", "Back (faces the tray)")):
        x = rep["sides"][s]
        lines += [f"## {name}", "",
                  f"**{x['parts']} parts, {x['courtyard_mm2']} of {x['usable_mm2']} mm² = {100 * x['util']:.0f} %**", "",
                  "| Region | Parts | Courtyard mm² | Usable mm² | Fill | Verdict |", "|---|---|---|---|---|---|"]
        for rw in x["regions"]:
            u = "-" if rw["util"] is None else f"{100 * rw['util']:.0f} %"
            lines.append(f"| {rw['label']} | {rw['parts']} | {rw['courtyard_mm2']} | {rw['usable_mm2']} | {u} | "
                         f"{rw['verdict']} |")
        lines.append("")
    lines += ["## Checks", ""]
    for k, label in (("overlaps", "courtyard overlaps (same side)"), ("off_board", "parts off the board"),
                     ("back_problems", "back-side rule (small passives/ICs only, <= 3 mm, no through-hole, clear of "
                                       "through-hole pads)"),
                     ("keepout_hits", "parts inside a keep-out"), ("tall_under_gps", "parts > 6 mm under the GPS"),
                     ("unplaced", "parts that found no place")):
        v = rep[k]
        lines.append(f"- {label}: {len(v)}" + (": " + ", ".join(map(str, v[:20])) if v else ""))
    r = rep["reconciliation"]
    lines.append(f"- nets on the board vs the schematic netlist: {r['board_nets']} nets / {r['board_pins']} pads, "
                 f"{'exact' if r['exact'] else 'MISMATCH'}")
    return "\n".join(lines) + "\n"


# ====================================================================== reports


def render_fit_markdown(rep: dict) -> str:
    f = rep["fit"]
    lines = [f"# Fit report: {rep['board']}", "",
             "Generated by tools/pcbgen/populate.py. Courtyard areas are measured from the footprints (tool); "
             "region boxes and the utilisation guide are [estimate]s (tools/pcbgen/floorplan.py, fitreport.py).", "",
             f"Board: usable {f['board_usable_mm2']} mm² (inside the edge keep-clear, minus reserved boxes and hole "
             f"keep-outs); parts' courtyards {f['board_courtyard_mm2']} mm² = **{100 * (f['board_util'] or 0):.0f} %**; "
             f"movable to the bottom (passives, test points, small ICs outside RF regions) {f['bottom_movable_mm2']} mm².",
             "", "| Region | Usable mm² | Parts | Skipped | Courtyard mm² | Top util | Movable to L8 mm² | Top util after move | Verdict | Spilled out |",
             "|---|---|---|---|---|---|---|---|---|---|"]
    for r in f["regions"]:
        u = "-" if r["util"] is None else f"{100 * r['util']:.0f} %"
        u2 = "-" if r["util_top_after_move"] is None else f"{100 * r['util_top_after_move']:.0f} %"
        sp = ", ".join(r["spilled_out"][:8]) + (" …" if len(r["spilled_out"]) > 8 else "")
        lines.append(f"| {r['id']} | {r['usable_mm2']} | {r['parts']} | {r['skipped']} | {r['courtyard_mm2']} | {u} | "
                     f"{r['bottom_movable_mm2']} | {u2} | {r['verdict']} | {sp} |")
    lines += ["", "## Spill", ""]
    for s in rep["spill"]:
        lines.append(f"- {json.dumps(s)}")
    lines += ["", "## Skipped (footprint file does not exist yet)", ""]
    for s in rep["skipped"]:
        lines.append(f"- {s['ref']} {s['value']} `{s['footprint']}` ({s['sheet']}){'' if s['footprint_todo'] else ' NOT marked footprint_todo'}")
    return "\n".join(lines) + "\n"


def print_summary(rep: dict) -> None:
    r = rep["reconciliation"]
    print(f"[{rep['board']}] components {rep['components']}: kept {rep['kept_in_place']}, placed now "
          f"{rep['placed_now']}, skipped {len(rep['skipped'])}, unplaced {len(rep['unplaced'])} "
          f"({rep['seconds']} s)")
    print(f"  pad check: {sum(1 for f in rep['pad_findings'] if f['pins_without_pad'])} footprint/symbol pairs with "
          f"pins without a pad, {sum(1 for f in rep['pad_findings'] if not f['pins_without_pad'])} with only extra pads")
    print(f"  nets: round trip {r['round_trip_nets']} nets / {r['round_trip_pins']} pins; minus {r['pins_on_skipped_parts']} "
          f"pins on skipped parts and {r['pins_without_pad']} pins without a pad = {r['expected_nets']} / "
          f"{r['expected_pins']}; on the board {r['board_nets']} / {r['board_pins']}: "
          f"{'EXACT' if r['exact'] else 'MISMATCH'}")
    for k in ("missing_on_board", "extra_on_board", "wrong_net"):
        for e in r[k][:10]:
            print(f"    {k}: {e}")
    print(f"  overlaps {len(rep['overlaps'])}, off board {len(rep['off_board'])}, edge connectors overhanging "
          f"(allowed) {len(rep['edge_overhang_allowed'])}")
    for s in rep["spill"]:
        print(f"  spill: {s}")
    f = rep["fit"]
    print(f"  fit: board {100 * (f['board_util'] or 0):.0f} % ({f['board_courtyard_mm2']} / {f['board_usable_mm2']} mm²)")
    for x in f["regions"]:
        if x["util"] is not None:
            print(f"    {x['id']:12s} {100 * x['util']:5.0f} %  -> {100 * x['util_top_after_move']:4.0f} % after L8 move  "
                  f"{x['verdict']}")


# ====================================================================== system-Python driver


def drive(board: str, replace: bool, drc: bool, render: bool, allow_missing: bool = False) -> int:
    from schgen import kicad, project
    from schgen import build as sbuild

    od = out_dir(board)
    hier = project.load_hierarchy(os.path.join(REPO, board, "hierarchy.toml"))
    net = os.path.join(od, f"{board}.net")
    t0 = time.time()
    kicad.netlist(hier.root_file, net)
    cmd = kicad.py_cmd() + [os.path.abspath(__file__), "--inside", board, "--netlist", net]
    if replace:
        cmd.append("--replace")
    if allow_missing:
        cmd.append("--allow-missing")
    r = subprocess.run(cmd, cwd=REPO)
    rc = r.returncode
    print(f"[{board}] populate step: exit {rc}, {time.time() - t0:.0f} s including the netlist export")
    pcb = os.environ.get("MCA_PCB_PATH") or os.path.join(REPO, board, f"{board}.kicad_pcb")
    if drc:
        # DRC with KiCad's own schematic parity check: does every footprint match its symbol (link, value,
        # footprint, nets) the way "Update PCB from Schematic" would leave it?
        dj = os.path.join(od, "drc.json")
        kicad.run(["pcb", "drc", "--format", "json", "--severity-all", "--units", "mm", "--schematic-parity",
                   "-o", dj, pcb], check=False)
        with open(dj, encoding="utf-8") as fh:
            vs = kicad.drc_violations(json.load(fh))
        parity = [v for v in vs if v["group"] == "schematic_parity"]
        res = sbuild.classify_drc([v for v in vs if v["group"] != "schematic_parity"])
        sbuild.print_drc(res)
        with open(os.path.join(od, "populate.json"), encoding="utf-8") as fh:
            skipped = {x["ref"] for x in json.load(fh)["skipped"]}
        bad_parity = sbuild.parity_failures(parity, skipped if allow_missing else frozenset())
        print(f"  schematic parity: {len(parity)} issue(s), {len(parity) - len(bad_parity)} of them the skipped "
              f"footprints; unexpected {len(bad_parity)}")
        for v in bad_parity[:20]:
            print(f"    PARITY [{v['type']}] {v['description']} :: {'; '.join(v['items'])}")
        with open(os.path.join(od, "drc-summary.json"), "w", encoding="utf-8") as fh:
            json.dump({"failing": len(res["failing"]), "accepted": res["accepted"], "unrouted": res["unrouted"],
                       "parity_issues": len(parity), "parity_unexpected": len(bad_parity)}, fh, indent=1)
        if res["failing"] or bad_parity:
            rc = rc or 1
    if render:
        for f in render_board(board):
            print(f"  render: {os.path.relpath(f, REPO)}")
    return rc


def render_board(board: str) -> list[str]:
    """Top view of the floor plan for the owner: fab outlines + references, courtyards, outline, region boxes
    and labels (User.Drawings) and edge marks (User.Comments). One page, scaled to fit, no frame (the board sits
    at the page origin, so a framed 1:1 plot would draw the frame across it)."""
    from schgen import kicad

    pcb = os.environ.get("MCA_PCB_PATH") or os.path.join(REPO, board, f"{board}.kicad_pcb")
    pdf_dir = os.path.join(os.path.dirname(pcb), "pdf")
    os.makedirs(pdf_dir, exist_ok=True)
    out = os.path.join(pdf_dir, f"{board}-floorplan.pdf")
    kicad.run(["pcb", "export", "pdf", "--output", out, "--layers",
               "F.Fab,F.Courtyard,Edge.Cuts,User.Drawings,User.Comments", "--mode-single", "--scale", "0",
               "--drill-shape-opt", "0", "--sketch-pads-on-fab-layers", "--crossout-DNP-footprints-on-fab-layers",
               pcb])
    return [out]


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("boards", nargs="*", help=f"boards ({', '.join(BOARDS)}); default both")
    ap.add_argument("--replace", action="store_true", help="also move footprints already on the board")
    ap.add_argument("--no-drc", action="store_true")
    ap.add_argument("--no-render", action="store_true")
    ap.add_argument("--allow-missing", action="store_true",
                    help="do not fail when a part's footprint file does not exist (it is skipped and listed)")
    ap.add_argument("--size", help="outline W,H in mm for a fit experiment (use with --pcb)")
    ap.add_argument("--pcb", help="board file to populate instead of hardware/<board>/<board>.kicad_pcb")
    ap.add_argument("--exclude", help="comma-separated references to leave off the board (experiment)")
    ap.add_argument("--inside", help=argparse.SUPPRESS)
    ap.add_argument("--netlist", help=argparse.SUPPRESS)
    a = ap.parse_args(argv)
    if a.inside:
        rc = inside_kicad(a.inside, a.netlist, a.replace, a.allow_missing)
        # pcbnew 10 can crash while Python tears down the footprints left on the scratch board (kicad_io): the
        # board is saved and every report written by now, so leave without running destructors
        sys.stdout.flush()
        sys.stderr.flush()
        os._exit(rc)
    if a.size:
        os.environ["MCA_BOARD_SIZE"] = a.size
    if a.pcb:
        os.environ["MCA_PCB_PATH"] = os.path.abspath(a.pcb)
        os.environ.setdefault("MCA_LAYOUT_OUT", os.path.join(os.path.dirname(os.path.abspath(a.pcb)), "layout"))
    if a.exclude:
        os.environ["MCA_EXCLUDE"] = a.exclude
    rc = 0
    for b in a.boards or BOARDS:
        if b not in BOARDS:
            ap.error(f"unknown board {b}")
        rc = drive(b, a.replace, not a.no_drc, not a.no_render, a.allow_missing) or rc
    return rc


if __name__ == "__main__":
    sys.exit(main())
