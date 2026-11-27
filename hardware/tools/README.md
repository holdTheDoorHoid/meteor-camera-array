# Hardware tools

Scripts that turn plain pin-table files into KiCad schematics, draw the two project footprints, put every part
on the board, and check all of it. Python 3 standard library only (no packages to install) plus KiCad 10 as the
user flatpak `org.kicad.KiCad`.

```
tools/build.sh                              # from the hardware/ folder: everything, one command (see below)
python3 -m tools.pcbgen.populate io-board   # place every part, both sides (by hand, after a schematic change)
python3 -m tools.pcbgen.placecheck io-board # two-sided rules + fine-placement goals, measured (build runs it)
python3 -m tools.pcbgen.rulecheck io-board  # proves each custom design rule fires, on a copy (build runs it)
python3 -m tools.pcbgen.routability io-board   # nets, connections, side crossings, per net class (build runs it)
python3 -m tools.pcbgen.explore 95,85 95,108 [--exclude U401] [--tag=-x]   # one-sided fit experiments (trial floor plan)
```

`tools/build.sh` runs, and stops at the first failure:
1. unit tests of the schematic generator (67) and of the layout tools (21);
2. `fpgen/fpgen.py` (writes `io-board/lib/mca_io.pretty/`) and `libcheck.py` (symbol pins against footprint pads);
3. schematic generation, ERC, netlist round trip, schematic PDF/SVG, the footprint-check table
   (`io-board/footprints.toml`: every footprint used must have a "land pattern checked yes / no / partly / n/a" row);
4. DRC of the board with KiCad's schematic-parity check: fails on any violation not on the accepted list
   (`DRC_ACCEPTED` in `schgen/build.py`) and on any difference between schematic and board (a part missing,
   extra, with another footprint, value or net). Unrouted connections are counted, not failed;
5. parts list (with the mechanical parts of `io-board/mechanical-parts.toml`) and net table;
6. placement checks (`placecheck.py`: back side <= 3 mm and small parts only, serviced parts on the top, keep-outs,
   GPS shadow, and every fine-placement goal with its limit), the design-rule self-test (`rulecheck.py`) and the
   routing workload (`routability.py`);
7. exports for people without KiCad (`io-board/exports/`: front and back drawings, two 3D renders, STEP, mech CSV in
   board and tray coordinates).

It does **not** move parts. `populate.py` does that, and only when run by hand. With the real floor plan
(`floorplan.io_board()`, two-sided, decision 16) it re-places every part each time (about 100 s): fixed parts from the
floor plan, then the through-hole test loops, then the back part by part next to what each connects to
(`twoside.py`), then the test pads into their zones. If the schematic changed and you forgot to run it, step 4 fails
and says so.

Two-sided pass (2026-11-26, after decision 16):

| File | What changed |
|---|---|
| `pcbgen/floorplan.py` | new `io_board()`: the 95 x 97 two-sided floor plan (anchors with a side, keep-outs per side, zones, back targets, decoupling map, fibre geometry, tray notch); the layout-start plan kept as `io_board_trial()` for `explore.py` |
| `pcbgen/twoside.py` | new: side rules, part heights (moved here from `exports.py`), nearest-free-spot search, net targets |
| `pcbgen/populate.py` | new two-sided mode `inside_two_sided()`; per-side checks and fit report; leaves pcbnew with `os._exit` (pcbnew 10 can crash tearing down flipped footprints) |
| `pcbgen/kicad_io.py` | `geometry_sided()` (flips on a scratch board: pcbnew crashes flipping a footprint that has no board), mirrored labels for the back drawing, board texts |
| `pcbgen/boards.py`, `make_board.py`, `stackup.py` | four copper layers and a four-layer stack; design rules rewritten for routing and fixed (see `io-board/NOTES-placement.md` 6: the old file was silently ignored by KiCad) |
| `pcbgen/placecheck.py`, `rulecheck.py` | new; run by the build |
| `pcbgen/routability.py`, `exports.py` | rewritten for two sides; tray coordinates |
| `schgen/build.py` | `DRC_ACCEPTED` down to one class (pad gaps inside one package) |
| `bom.py` | appends `mechanical-parts.toml` |

## Where this came from

All copied on 2026-11-26 from the owner's other project, `~/Desktop/wildlife-station/tools/` (described there
in `docs/17-kicad-workflow.md` and `docs/capture-notes/layout-start.md`). That repository was only read, never
changed.

| Here | From wildlife-station | What changed |
|---|---|---|
| `schgen/` and its tests | `tools/schgen/` | earlier pass: board paths, SVG/ERC text exports. **This pass:** `build.py` gets back the original's PCB step: creates the board once if missing (`make_board.py` + `stackup.py`), DRC with schematic parity, `classify_drc` / `parity_failures` / `print_drc` copied unchanged, this board's `DRC_ACCEPTED` list, plus new `footprint_checks()` (footprints.toml) and `write_drc_summary()` (`io-board/drc/drc-result.txt`) |
| `fpgen/fpgen.py` | `tools/fpgen/fpgen.py` | the footprint writer class kept (paths, uuid namespace, generator name changed; a per-footprint `verified` text added); the wildlife footprints removed; two new footprints: the SparkFun MAX-M10S breakout on sockets and the IF-E93 fibre LED |
| `pcbgen/populate.py` | `tools/pcbgen/populate.py` | paths; one board; hand-assembly gaps (0.5 mm courtyard to courtyard, 1.5 mm between blocks; was 0.25 / 1.0); anchors with several courtyard outlines (GPS breakout: parts may go between its sockets); anchors allowed past the outline (LED nuts); `low_only` regions (nothing over 6 mm under the breakout; tall parts never packed there, and a check fails the run); region fill counted where parts actually landed; `--size`, `--pcb`, `--exclude` for experiments |
| `pcbgen/kicad_io.py` | same | per-outline courtyard boxes (`crtyd_parts`, `fp_boxes()`); group name |
| `pcbgen/make_board.py` | same | board data from `boards.board()`; `--out` for scratch boards; titles |
| `pcbgen/stackup.py` | same | 2-layer stackup; this board's custom rules (`io-board.kicad_dru`) |
| `pcbgen/boards.py`, `pcbgen/floorplan.py` | same names | rewritten for this board (outline, holes, regions, anchors); the helpers `rotate_box`, `rotate_edge_line`, `anchor_position`, `region_for`, `validate` copied unchanged |
| `pcbgen/packing.py`, `fitreport.py`, `padcheck.py`, `netlist.py`, `instances.py`, `barrier.py` | same | unchanged (barrier.py has nothing to do here: no isolation barrier on this board) |
| `libcheck.py` | `tools/libcheck.py` | default paths only |
| `pcbgen/explore.py`, `pcbgen/exports.py`, `pcbgen/routability.py`, `pcbgen/tests/test_layout.py` | — | new (the packing tests are adapted from the wildlife test file) |
| `bom.py`, `nettable.py`, `build.sh` | — | ours; `bom.py` now adds the `land_pattern_checked` column; `build.sh` extended as above |

Not copied: `xcheck.py`, `ws_symgen.py`, `fpgen/set_b.py`, `fpgen/set_c.py` (wildlife-specific).
