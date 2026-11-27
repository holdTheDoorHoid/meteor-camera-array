"""Parts list (CSV) for a board, written from its spec files.

    python3 tools/bom.py io-board        (run from the hardware/ folder; tools/build.sh does it)

One row per reference. The columns come from each part's spec entry: value, maker, part number, package
(KiCad footprint), and the fields TempRange, KeyRating, Verified and Why that the capture agent filled in from
the maker's datasheet. "Verified = YES" means the datasheet (or the series datasheet) was opened and the
temperature range and key rating were read from it; "UNVERIFIED" means it was not, and the figure is from a
distributor listing, the component class, or memory. Column land_pattern_checked comes from
<board>/footprints.toml (added at layout start, 2026-11-26). Mechanical parts without a schematic symbol (socket
strips, standoffs, screws) come from <board>/mechanical-parts.toml and are appended at the end (2026-11-26).
"""
import csv
import glob
import os
import re
import sys
import tomllib

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from tools.schgen import spec  # noqa: E402

board = sys.argv[1] if len(sys.argv) > 1 else "io-board"
base = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), board)
fpchk = {}
_fpt = os.path.join(base, "footprints.toml")
if os.path.exists(_fpt):
    with open(_fpt, "rb") as _fh:
        fpchk = {t["id"]: t["checked"] for t in tomllib.load(_fh).get("footprint", [])}
rows = []
for path in sorted(glob.glob(os.path.join(base, "specs", "*.toml"))):
    sh = spec.load(path)
    for p in sh.parts:
        f = p.fields
        rows.append({
            "reference": p.ref, "sheet": sh.name, "value": p.value, "maker": p.manufacturer, "part_number": p.mpn,
            "package": p.footprint.split(":", 1)[-1] + (" (footprint to be drawn)" if p.footprint_todo else ""),
            "temperature_range": f.get("TempRange", ""), "key_rating": f.get("KeyRating", ""),
            "datasheet": p.datasheet, "verified": f.get("Verified", ""), "why_this_part": f.get("Why", ""),
            "fitted": "no (DNP)" if p.dnp else "yes",
            "land_pattern_checked": fpchk.get(p.footprint, "not listed"),
        })


_mech = os.path.join(base, "mechanical-parts.toml")
mech_rows = []
if os.path.exists(_mech):
    with open(_mech, "rb") as _fh:
        for m in tomllib.load(_fh).get("part", []):
            mech_rows.append({
                "reference": m["ref"], "sheet": "mechanical", "value": f"{m['qty']} x {m['value']}",
                "maker": m["maker"], "part_number": m["part_number"], "package": "-",
                "temperature_range": "", "key_rating": m.get("rating", ""), "datasheet": "",
                "verified": "UNVERIFIED", "why_this_part": f"{m['why']} (where: {m['where']})", "fitted": "yes",
                "land_pattern_checked": "n/a"})


def key(r):
    m = re.match(r"([A-Z]+)(\d+)", r["reference"])
    return (m.group(1), int(m.group(2))) if m else (r["reference"], 0)


rows.sort(key=key)
rows += mech_rows  # mechanical parts (mechanical-parts.toml) after the schematic parts
out = os.path.join(base, "parts-list.csv")
with open(out, "w", newline="", encoding="utf-8") as fh:
    w = csv.DictWriter(fh, fieldnames=list(rows[0]))
    w.writeheader()
    w.writerows(rows)
n_ver = sum(r["verified"] == "YES" for r in rows)
n_unv = sum(r["verified"] == "UNVERIFIED" for r in rows)
nl = {}
for r in rows:
    nl[r["land_pattern_checked"]] = nl.get(r["land_pattern_checked"], 0) + 1
print(f"land patterns checked against the maker's drawing (parts): {dict(sorted(nl.items()))}")
print(f"parts list: {len(rows) - len(mech_rows)} schematic parts, {n_ver} verified, {n_unv - len(mech_rows)} UNVERIFIED, "
      f"{len(rows) - len(mech_rows) - n_ver - (n_unv - len(mech_rows))} not applicable (pads, holes, jumper); "
      f"plus {len(mech_rows)} mechanical lines (all UNVERIFIED) -> {os.path.relpath(out)}")
