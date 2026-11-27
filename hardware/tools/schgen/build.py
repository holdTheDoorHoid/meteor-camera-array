"""Regenerate every board's schematics and run all checks.

    python3 -m tools.schgen.build            (from the repo root; tools/build.sh wraps this)

Exit status is non-zero if anything fails: spec validation, pin-name cross-check,
footprint resolution, ERC errors or unaccepted ERC warnings, the netlist
round-trip, or PDF export.
"""

from __future__ import annotations

import argparse
import glob
import json
import os
import re
import subprocess
import sys
import tomllib

from . import kicad, netcheck, project, spec, symgen, symlib, writer

# Adapted for the meteor camera array: REPO is the hardware/ folder; each board lives in hardware/<board>/
# with its own lib/ (symbol sources in lib/src) and build/ output. Layout start (2026-11-26): the PCB/DRC step of
# the wildlife-station original is back (DRC_* below, adapted), plus a footprint-check table (footprints.toml).
REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BOARDS = ["io-board"]


class BuildError(Exception):
    pass


def _log(msg: str) -> None:
    print(msg, flush=True)


def build_symbol_libs(lib_dir: str) -> list[str]:
    made = []
    for src in sorted(glob.glob(os.path.join(lib_dir, "src", "*.toml"))):
        lib = os.path.splitext(os.path.basename(src))[0]
        symgen.write_library(src, os.path.join(lib_dir, f"{lib}.kicad_sym"))
        made.append(lib)
        _log(f"  symbols: {lib}.kicad_sym from src/{os.path.basename(src)}")
    return made


def footprint_report(hier: project.Hierarchy, sheets: dict[str, spec.Sheet]) -> tuple[list[str], list[str]]:
    """Returns (errors, todo list)."""
    fp_dirs = {os.path.splitext(os.path.basename(p))[0]: p for p in glob.glob(os.path.join(hier.lib_dir, "*.pretty"))}
    errs, todo = [], []
    for sname, sh in sheets.items():
        for p in sh.parts:
            if not p.footprint:
                errs.append(f"{sname} {p.ref}: no footprint assigned")
                continue
            exists = symlib.footprint_exists(p.footprint, fp_dirs)
            if p.footprint_todo:
                if exists:
                    errs.append(f"{sname} {p.ref}: footprint {p.footprint} exists now; drop footprint_todo")
                else:
                    todo.append(f"{p.footprint}  ({sname} {p.ref} {p.value})")
            elif not exists:
                errs.append(f"{sname} {p.ref}: footprint {p.footprint} not found (mark footprint_todo if it "
                            "is a planned project footprint)")
    return errs, sorted(set(todo))


def _accepted(v: dict, accepted: list[spec.AcceptedErc]) -> spec.AcceptedErc | None:
    text = " ".join([v["sheet"], v["description"]] + v["items"])
    for a in accepted:
        if a.type == v["type"] and (not a.match or re.search(a.match, text)):
            return a
    return None


def _items_net_names(v: dict) -> str:
    return " ".join(v["items"])


def todo_instance_refs(hier: project.Hierarchy, sheets: dict[str, spec.Sheet]) -> set[str]:
    """References of footprint_todo parts as KiCad reports them: one per sheet instance (ref_step applied)."""
    steps = {e.name: [i * e.ref_step for i in range(len(e.instances))] for e in hier.sheets}
    refs = set()
    for name, sh in sheets.items():
        for p in sh.parts:
            if p.footprint_todo:
                refs.update(writer.offset_ref(p.ref, off) for off in steps.get(sh.name, steps.get(name, [0])))
    return refs


def check_erc(hier: project.Hierarchy, sheets: dict[str, spec.Sheet], out_dir: str) -> dict:
    """ERC errors fail the build, except those an `erc_accepted` entry with `until_sheet` covers
    while that sheet is still a placeholder (the driver of the net lives there). Warnings must be
    accepted explicitly; footprint-link warnings for parts marked footprint_todo are accepted
    automatically (they are listed in the footprints-to-create report)."""
    report = kicad.erc(hier.root_file, os.path.join(out_dir, "erc.json"))
    captured = {e.name for e in hier.sheets if e.spec is not None}
    accepted = []
    expired = []
    for sh in sheets.values():
        for a in sh.erc_accepted:
            if a.until_sheet and a.until_sheet in captured:
                expired.append(a)
            else:
                accepted.append(a)
    todo_refs = todo_instance_refs(hier, sheets)
    errors, err_ok, warn_ok, warn_bad = [], [], [], []
    for v in kicad.erc_violations(report):
        a = _accepted(v, accepted)
        if v["severity"] == "error":
            if a and a.until_sheet:
                err_ok.append((v, a))
            else:
                errors.append(v)
        elif v["severity"] == "warning":
            if not a and v["type"] == "footprint_link_issues":
                m = re.search(r"Symbol (\S+)", " ".join(v["items"]))
                if m and m.group(1) in todo_refs:
                    a = spec.AcceptedErc("footprint_link_issues", "", "footprint marked footprint_todo")
            (warn_ok if a else warn_bad).append((v, a))
    summary = {"errors": len(errors), "errors_accepted_until_driver_sheet": len(err_ok),
               "warnings_accepted": len(warn_ok), "warnings_unaccepted": len(warn_bad)}
    by_type: dict[str, int] = {}
    for v, _ in warn_ok + err_ok:
        by_type[v["type"]] = by_type.get(v["type"], 0) + 1
    summary["accepted_by_type"] = by_type
    summary["accepted_detail"] = [f"{v['severity']} [{v['type']}] {v['sheet']} {'; '.join(v['items'])} -- {a.reason}"
                                  for v, a in err_ok + warn_ok]
    for v in errors:
        _log(f"    ERC ERROR [{v['type']}] {v['description']} :: {v['sheet']} :: {'; '.join(v['items'])}")
    for v, _ in warn_bad:
        _log(f"    ERC WARNING (not accepted) [{v['type']}] {v['description']} :: {v['sheet']} :: "
             f"{'; '.join(v['items'])}")
    return summary


def check_netlist(hier: project.Hierarchy, sheets: dict[str, spec.Sheet], out_dir: str) -> tuple[list[str], int, int]:
    text = kicad.netlist(hier.root_file, os.path.join(out_dir, f"{hier.name}.net"))
    exp = netcheck.expected_for(hier.root_spec, None, 0)
    for e in hier.sheets:
        sh = sheets[e.name]
        for i, inst in enumerate(e.instances):
            hm = {k: project.pin_net(v, inst, i + 1) for k, v in e.pins.items()}
            netcheck.expected_for(sh, inst, i * e.ref_step, hm, exp)
    errs = netcheck.compare(exp, text)
    return errs, len(exp.nets), sum(len(v) for v in exp.nets.values())


def write_erc_summary(erc: dict, path: str, nerrs: list[str], nnets: int, nnodes: int) -> None:
    """Plain-text ERC result with the reason for every accepted warning (reasons come from the specs)."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    lines = ["ERC and netlist round-trip result (generated by tools/schgen/build.py; do not edit)", "",
             f"KiCad: {kicad.version()}", "",
             f"ERC errors: {erc['errors']}",
             f"ERC warnings accepted (each explained below): {erc['warnings_accepted']}",
             f"ERC warnings NOT accepted: {erc['warnings_unaccepted']}",
             f"Accepted by type: {erc['accepted_by_type']}", "",
             f"Netlist round trip: {nnets} nets, {nnodes} pin connections compared with the specs; "
             f"{len(nerrs)} mismatch(es)", ""]
    lines += [f"  MISMATCH: {e}" for e in nerrs]
    lines += ["Every accepted warning, with the reason:", ""]
    lines += [f"  - {d}" for d in erc["accepted_detail"]] or ["  (none)"]
    with open(path, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")


# ------------------------------------------------------------------ DRC policy
# Copied from wildlife-station tools/schgen/build.py (classify_drc, parity_failures, print_drc unchanged); the
# accepted list is this board's. The board carries placed parts but no routing and no copper pours. Every DRC
# violation must match one entry below or the build fails; "unconnected_items" (unrouted connections) is reported,
# never failed, until routing starts. Each entry: violation type, a regex over the description and both items
# (None = any), the scope ("same_footprint" = both items belong to one footprint; "any"), and why it is acceptable
# now. NOTES-layout-start.md section "DRC" explains each one. Remove an entry as soon as its cause is fixed.
DRC_ALWAYS_FAIL = {"courtyards_overlap", "malformed_courtyard", "missing_courtyard", "copper_edge_clearance",
                   "duplicate_footprints", "extra_footprint", "missing_footprint", "hole_clearance",
                   "hole_to_hole", "npth_inside_courtyard", "pth_inside_courtyard", "item_on_disabled_layer"}

DRC_REPORT_CAP, DRC_UNROUTED_CAP = 199, 499  # kicad-cli 10 stops listing a violation type at these counts

DRC_ACCEPTED = [
    # Two-sided placement (2026-11-26): the silkscreen classes accepted at layout start are gone (references kept on
    # silk only where they fit; every reference is on the fabrication layers and in exports/), so any new silk
    # problem now fails the build. One class is left, with 4 items:
    ("clearance", r"\((netclass|rule) '[^']+'", "same_footprint",
     "pad-to-pad gap INSIDE one package below the 0.4 mm 12 V class clearance: the ADP7142 regulators U102/U103 "
     "(input pin 7 to the exposed ground pad, 0.355 mm) and the INA226 U101 (0.5 mm pitch TSSOP: V12 and V12_P on "
     "neighbouring pins, 0.2 mm). The pitch is fixed by the part; the class clearance is meant for tracks"),
]


def _same_footprint(items: list[str]) -> bool:
    refs = [m.group(1) for m in (re.search(r" of (\S+)", i) for i in items) if m]
    return len(items) == 2 and len(refs) == 2 and refs[0] == refs[1]


def classify_drc(violations: list[dict], accepted=None) -> dict:
    """Split DRC violations into failing, accepted (by entry) and unrouted. Pure; unit-tested."""
    accepted = DRC_ACCEPTED if accepted is None else accepted
    failing, unrouted = [], []
    by_entry: dict[int, list[dict]] = {}
    for v in violations:
        if v["group"] == "schematic_parity":
            continue  # judged by parity_failures()
        if v["group"] == "unconnected_items" or v["type"] == "unconnected_items":
            unrouted.append(v)
            continue
        if v["type"] in DRC_ALWAYS_FAIL:
            failing.append(v)
            continue
        text = " ".join([v["description"]] + v["items"])
        for k, (typ, rx, scope, _) in enumerate(accepted):
            if typ != v["type"] or (rx and not re.search(rx, text)):
                continue
            if scope == "same_footprint" and not _same_footprint(v["items"]):
                continue
            by_entry.setdefault(k, []).append(v)
            break
        else:
            failing.append(v)
    acc = [{"type": accepted[k][0], "match": accepted[k][1], "scope": accepted[k][2], "reason": accepted[k][3],
            "count": len(vs), "example": f"{vs[0]['description']} :: {'; '.join(vs[0]['items'])}"}
           for k, vs in sorted(by_entry.items())]
    return {"failing": failing, "accepted": acc, "unrouted": len(unrouted)}


def parity_failures(violations: list[dict], allowed_missing=frozenset()) -> list[dict]:
    """Schematic-parity issues that fail the build: every one, except `missing_footprint` for a reference in
    ``allowed_missing``. Pure; unit-tested."""
    out = []
    for v in violations:
        if v["group"] != "schematic_parity":
            continue
        ref = v["description"].split()[2] if v["type"] == "missing_footprint" and len(v["description"].split()) > 2 else ""
        if ref and ref in allowed_missing:
            continue
        out.append(v)
    return out


def print_drc(res: dict) -> None:
    for v in res["failing"][:40]:
        _log(f"    DRC FAIL {v['severity']} [{v['type']}] {v['description']} :: {'; '.join(v['items'])}")
    if len(res["failing"]) > 40:
        _log(f"    ... {len(res['failing']) - 40} more failing violations")
    for a in res["accepted"]:
        _log(f"    DRC accepted {a['count']:4d} x [{a['type']}] {a['scope']}: {a['reason'][:90]}")
    _log(f"    DRC failing {len(res['failing'])}, accepted {sum(a['count'] for a in res['accepted'])}, "
         f"unrouted connections {res['unrouted']} (reported only until routing starts)")
    capped = [a["type"] for a in res["accepted"] if a["count"] >= DRC_REPORT_CAP] + (
        ["unconnected_items"] if res["unrouted"] >= DRC_UNROUTED_CAP else [])
    if capped:
        _log(f"    note: kicad-cli reports at most {DRC_REPORT_CAP} violations per type ({DRC_UNROUTED_CAP} unrouted); "
             f"true counts are higher for: {', '.join(capped)}")


def footprint_checks(bdir: str, sheets: dict[str, spec.Sheet]) -> list[str]:
    """Every footprint used must have a row in <board>/footprints.toml saying whether its land pattern was checked
    against the maker's datasheet (yes / no / partly) and from what."""
    path = os.path.join(bdir, "footprints.toml")
    if not os.path.exists(path):
        return [f"{os.path.relpath(path, REPO)} missing"]
    with open(path, "rb") as fh:
        table = tomllib.load(fh).get("footprint", [])
    known = {t["id"]: t for t in table}
    errs = []
    used = sorted({p.footprint for sh in sheets.values() for p in sh.parts})
    for fp in used:
        t = known.get(fp)
        if t is None:
            errs.append(f"footprint {fp} has no row in footprints.toml (land pattern checked yes/no)")
        elif t.get("checked") not in ("yes", "no", "partly", "n/a"):
            errs.append(f"footprint {fp}: checked must be yes, no, partly or n/a")
    for fp in known:
        if fp not in used:
            errs.append(f"footprints.toml lists {fp}, which no part uses")
    return errs


def write_drc_summary(path: str, res: dict, parity: list[dict], kver: str) -> None:
    lines = ["DRC result for the placed board (generated by tools/schgen/build.py; do not edit)", "",
             f"KiCad: {kver}", "Run: kicad-cli pcb drc --severity-all --schematic-parity", "",
             f"Failing (not on the accepted list): {len(res['failing'])}",
             f"Schematic parity issues (board vs schematic): {len(parity)}",
             f"Unrouted connections (expected: no routing yet): {res['unrouted']}", "",
             "Accepted violation classes, each with the reason (tools/schgen/build.py DRC_ACCEPTED):", ""]
    for a in res["accepted"]:
        lines += [f"  - {a['count']} x {a['type']} (scope: {a['scope']}): {a['reason']}",
                  f"      example: {a['example']}"]
    if not res["accepted"]:
        lines.append("  (none)")
    for v in res["failing"]:
        lines.append(f"  FAIL [{v['type']}] {v['description']} :: {'; '.join(v['items'])}")
    for v in parity:
        lines.append(f"  PARITY [{v['type']}] {v['description']} :: {'; '.join(v['items'])}")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")


def build_board(board: str, libs, args, results: dict) -> list[str]:
    bdir = os.path.join(REPO, board)
    hpath = os.path.join(bdir, "hierarchy.toml")
    if not os.path.exists(hpath):
        _log(f"[{board}] no hierarchy.toml, skipped")
        return []
    _log(f"[{board}] generating")
    hier = project.load_hierarchy(hpath)
    sheets = project.generate(hier, libs, log=_log)
    project.write_project_file(hier)
    project.write_lib_tables(hier)
    failures: list[str] = []
    res = results.setdefault(board, {})

    fp_errs, todo = footprint_report(hier, sheets)
    fp_errs += footprint_checks(bdir, sheets)
    failures += fp_errs
    res["footprints_needing_creation"] = todo
    for e in fp_errs:
        _log(f"    FOOTPRINT: {e}")

    if args.no_kicad:
        return failures
    out_dir = os.path.join(bdir, "build")
    os.makedirs(out_dir, exist_ok=True)

    _log(f"[{board}] ERC")
    erc = check_erc(hier, sheets, out_dir)
    res["erc"] = erc
    _log(f"    errors {erc['errors']} (+{erc['errors_accepted_until_driver_sheet']} accepted until the driver sheet "
         f"is captured), warnings accepted {erc['warnings_accepted']}, warnings unaccepted "
         f"{erc['warnings_unaccepted']}; accepted by type {erc['accepted_by_type']}")
    if erc["errors"] or erc["warnings_unaccepted"]:
        failures.append(f"{board}: ERC has {erc['errors']} error(s) and {erc['warnings_unaccepted']} unaccepted warning(s)")

    _log(f"[{board}] netlist round trip")
    nerrs, nnets, nnodes = check_netlist(hier, sheets, out_dir)
    res["netlist"] = {"nets_checked": nnets, "pins_checked": nnodes, "mismatches": len(nerrs)}
    for e in nerrs:
        _log(f"    NETLIST: {e}")
    if nerrs:
        failures.append(f"{board}: netlist round trip found {len(nerrs)} mismatch(es)")
    else:
        _log(f"    OK: {nnets} nets, {nnodes} pin connections match the specs exactly")

    if not args.no_pdf:
        pdf_dir = os.path.join(bdir, "pdf")
        os.makedirs(pdf_dir, exist_ok=True)
        out = os.path.join(pdf_dir, f"{board}.pdf")
        kicad.pdf(hier.root_file, out)
        _log(f"[{board}] PDF {os.path.relpath(out, REPO)}")
        svg_dir = os.path.join(bdir, "svg")
        os.makedirs(svg_dir, exist_ok=True)
        kicad.svg(hier.root_file, svg_dir)
        _log(f"[{board}] SVG, one file per sheet, in {os.path.relpath(svg_dir, REPO)}")
    kicad.erc_text(hier.root_file, os.path.join(bdir, "erc", "erc-kicad-report.txt"))
    write_erc_summary(erc, os.path.join(bdir, "erc", "erc-result.txt"), nerrs, nnets, nnodes)
    _log(f"[{board}] ERC text report and summary in {os.path.relpath(os.path.join(bdir, 'erc'), REPO)}")

    pcb = os.path.join(bdir, f"{board}.kicad_pcb")
    if not os.path.exists(pcb):
        # first build without a layout: create the empty board once (outline, holes, stackup). Never regenerated
        # afterwards, because layout work lives in this file. Parts are put on it by tools/pcbgen/populate.py.
        _log(f"[{board}] creating {os.path.relpath(pcb, REPO)} (pcbnew API) and its stackup")
        r = subprocess.run(kicad.py_cmd() + [os.path.join(REPO, "tools", "pcbgen", "make_board.py"), board],
                           capture_output=True, text=True, timeout=600)
        if r.returncode != 0:
            failures.append(f"{board}: make_board.py failed:\n{r.stdout}\n{r.stderr}")
            return failures
        sys.path.insert(0, os.path.join(REPO, "tools", "pcbgen"))
        import stackup  # noqa: E402  (tools/pcbgen/stackup.py, stdlib only)
        stackup.apply(pcb)
    _log(f"[{board}] DRC (with schematic parity)")
    os.makedirs(os.path.join(bdir, "drc"), exist_ok=True)
    rep = kicad.drc(pcb, os.path.join(out_dir, "drc.json"), parity=True)
    vs = kicad.drc_violations(rep)
    res_drc = classify_drc(vs)
    par = parity_failures(vs)
    for v in par[:20]:
        _log(f"    PARITY FAIL [{v['type']}] {v['description']} :: {'; '.join(v['items'])}")
    _log(f"    schematic parity: {len(par)} issue(s) (footprints vs schematic; any issue fails)")
    if par:
        failures.append(f"{board}: {len(par)} schematic parity issue(s): the PCB does not match the schematic "
                        "(run python3 -m tools.pcbgen.populate io-board)")
    res["drc"] = {"failing": len(res_drc["failing"]), "parity_issues": len(par),
                  "unrouted_connections": res_drc["unrouted"],
                  "accepted": [{k: a[k] for k in ("type", "scope", "count", "reason")} for a in res_drc["accepted"]]}
    print_drc(res_drc)
    if res_drc["failing"]:
        failures.append(f"{board}: DRC has {len(res_drc['failing'])} violation(s) outside the accepted list")
    write_drc_summary(os.path.join(bdir, "drc", "drc-result.txt"), res_drc, par, kicad.version())
    kicad.run(["pcb", "drc", "--format", "report", "--severity-all", "--units", "mm", "--schematic-parity",
               "-o", os.path.join(bdir, "drc", "drc-kicad-report.txt"), pcb], check=False)
    _log(f"[{board}] DRC text report and summary in {os.path.relpath(os.path.join(bdir, 'drc'), REPO)}")
    return failures


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--no-kicad", action="store_true", help="generate only; skip kicad-cli checks")
    ap.add_argument("--no-pdf", action="store_true", help="skip PDF export")
    ap.add_argument("--board", action="append", help="limit to these boards")
    args = ap.parse_args(argv)

    failures: list[str] = []
    results: dict = {}
    for board in args.board or BOARDS:
        lib_dir = os.path.join(REPO, board, "lib")
        _log(f"[{board}] project symbol libraries")
        made = build_symbol_libs(lib_dir)
        libs = symlib.SymbolLibraries.default(lib_dir)
        for lib in made:
            failures += symgen.lint_library_fields(libs, lib)
        try:
            failures += build_board(board, libs, args, results)
        except (spec.SpecError, symgen.SymbolSpecError, RuntimeError) as exc:
            failures.append(f"{board}: {exc}")
    for board, res in results.items():
        os.makedirs(os.path.join(REPO, board, "build"), exist_ok=True)
        with open(os.path.join(REPO, board, "build", "results.json"), "w", encoding="utf-8") as fh:
            json.dump(res, fh, indent=2)
    if failures:
        _log("\nBUILD FAILED:")
        for f in failures:
            _log(f"  - {f}")
        return 1
    _log("\nBUILD OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
