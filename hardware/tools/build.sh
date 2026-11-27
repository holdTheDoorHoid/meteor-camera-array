#!/usr/bin/env bash
# Regenerate everything of the head I/O board from its specs and run every check. One command:
#   1. unit tests of the schematic generator and of the layout tools (python -m unittest)
#   2. project footprints (tools/fpgen/fpgen.py -> io-board/lib/mca_io.pretty), symbol/footprint pin check (libcheck)
#   3. symbol library, all sheets, root sheet, .kicad_pro, lib tables; footprint-check table (footprints.toml)
#   4. ERC (errors fail; warnings must be accepted in a spec), netlist round trip, PDF + SVG of the schematic
#   5. board: DRC with KiCad's schematic-parity check. Fails on any violation not on the accepted list in
#      tools/schgen/build.py (DRC_ACCEPTED) and on ANY difference between schematic and board. Unrouted
#      connections are reported, not failed (no routing yet).
#   6. parts list CSV, net table against the contract
#   7. placement checks: two-sided rules (back <= 3 mm, small parts only, keep-outs) and the fine-placement goals
#      (tools/pcbgen/placecheck.py, fails on any miss); proof that every custom design rule is alive
#      (tools/pcbgen/rulecheck.py: deliberately wrong tracks on a copy); routing workload (tools/pcbgen/routability.py)
#   8. exports of the placed board (front/back drawings, two 3D renders, STEP, mech CSV with tray coordinates)
# Parts are put on the board by tools/pcbgen/populate.py, run by hand after a schematic change (step 5 then tells
# you if you forgot). Exits non-zero on any failure. Needs KiCad 10 as the user flatpak org.kicad.KiCad.
set -euo pipefail
cd "$(dirname "$0")/.."          # the hardware/ folder
echo "== unit tests"
python3 -m unittest discover -s tools/schgen/tests -t . "$@"
python3 -m unittest discover -s tools/pcbgen/tests -t . "$@"
echo "== project footprints"
python3 tools/fpgen/fpgen.py
python3 tools/libcheck.py
echo "== build and checks (ERC, netlist, DRC, schematic parity)"
python3 -m tools.schgen.build
echo "== parts list and net table"
python3 tools/bom.py io-board
python3 tools/nettable.py io-board
echo "== placement checks (two-sided rules, fine-placement goals) and routing workload"
python3 -m tools.pcbgen.placecheck io-board
python3 -m tools.pcbgen.rulecheck io-board
python3 -m tools.pcbgen.routability io-board
echo "== exports of the placed board"
python3 -m tools.pcbgen.exports io-board
echo "== ALL OK"
