"""Fit experiments on scratch boards (never touches io-board/io-board.kicad_pcb).

    python3 -m tools.pcbgen.explore 95,85 110,95 --exclude U401

For each outline W,H: a fresh scratch board in io-board/build/layout/explore/<W>x<H>[-tag]/ (make_board.py --out,
stackup.py --pcb), populated by populate.py with the same floor plan scaled to that outline. Prints one line per
outline: parts placed / unplaced, fill of the board and of each region, overlaps. Written at layout start
(2026-11-26) for the "smallest outline that fits" question.
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(REPO, "tools"))
from schgen import kicad  # noqa: E402


def run(size: str, exclude: str | None, tag: str) -> dict:
    w, h = size.split(",")
    d = os.path.join(REPO, "io-board", "build", "layout", "explore", f"{w}x{h}{tag}")
    os.makedirs(d, exist_ok=True)
    pcb = os.path.join(d, "io-board.kicad_pcb")
    env = dict(os.environ, MCA_BOARD_SIZE=size)
    subprocess.run(kicad.py_cmd() + [os.path.join(HERE, "make_board.py"), "io-board", "--out", pcb], env=env,
                   check=True, capture_output=True, text=True)
    subprocess.run([sys.executable, os.path.join(HERE, "stackup.py"), "--pcb", pcb], env=env, check=True,
                   capture_output=True, text=True)
    args = [sys.executable, "-m", "tools.pcbgen.populate", "io-board", "--no-drc", "--no-render", "--size", size,
            "--pcb", pcb]
    if exclude:
        args += ["--exclude", exclude]
    r = subprocess.run(args, cwd=REPO, env=env, capture_output=True, text=True)
    with open(os.path.join(d, "layout", "populate.json"), encoding="utf-8") as fh:
        rep = json.load(fh)
    f = rep["fit"]
    regs = ", ".join(f"{x['id']} {100 * x['util']:.0f}%" for x in f["regions"] if x["util"] is not None)
    print(f"{size:>8s}{tag}: placed {rep['placed_now'] + rep['kept_in_place']}, unplaced {len(rep['unplaced'])}, "
          f"overlaps {len(rep['overlaps'])}, tall under GPS {len(rep.get('tall_under_gps', []))}, board fill "
          f"{100 * (f['board_util'] or 0):.0f}% ({f['board_courtyard_mm2']:.0f} of {f['board_usable_mm2']:.0f} mm2); {regs}"
          f"{'' if r.returncode == 0 else '  [populate exit ' + str(r.returncode) + ']'}")
    return rep


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("sizes", nargs="+")
    ap.add_argument("--exclude")
    ap.add_argument("--tag", default="")
    a = ap.parse_args()
    for s in a.sizes:
        run(s, a.exclude, a.tag)
    return 0


if __name__ == "__main__":
    sys.exit(main())
