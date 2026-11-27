"""Unit tests for the layout tools (system Python, no KiCad needed). Layout start 2026-11-26.

Packing tests are adapted from the owner's wildlife-station tools/pcbgen/tests/test_layout.py; the floor-plan,
DRC-policy and footprint-table tests are this board's.
"""
import os
import sys
import tomllib
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
PCBGEN = os.path.dirname(HERE)
TOOLS = os.path.dirname(PCBGEN)
for p in (PCBGEN, TOOLS):
    if p not in sys.path:
        sys.path.insert(0, p)

import floorplan  # noqa: E402
import packing  # noqa: E402
import padcheck  # noqa: E402
import twoside  # noqa: E402
from schgen import build as sbuild  # noqa: E402


class Packing(unittest.TestCase):
    def test_first_fit_avoids_obstacle(self):
        r = packing.first_fit(2, 2, (0, 0, 10, 10), [], 0.5, obstacles=[(0, 0, 3, 3)])
        self.assertFalse(packing.overlaps(r, (0, 0, 3, 3), 0.5))

    def test_place_blocks_and_unplaced(self):
        items = [packing.Item(f"R{i}", 3.7, 1.9) for i in range(10)]
        blk = packing.pack_group("g", items, 20, 0.5)
        res = packing.place_blocks([blk], (0, 0, 20, 20), [])
        self.assertEqual(len(res.boxes), 10)
        res = packing.place_items(items, (0, 0, 5, 5), [])
        self.assertTrue(res.unplaced)

    def test_overlapping_pairs(self):
        self.assertEqual(packing.overlapping_pairs({"a": (0, 0, 2, 2), "b": (1, 1, 3, 3), "c": (5, 5, 6, 6)}),
                         [("a", "b")])

    def test_padcheck(self):
        f = padcheck.check([("U1", "fp", "sym", ["1", "2", "3"], ["1", "2"])])
        self.assertEqual(f[0].pins_without_pad, ["3"])


class FloorPlan(unittest.TestCase):
    def test_trial_floor_plan_still_valid_for_experiments(self):
        for w, h in ((95, 85), (95, 110), (120, 100)):
            fp = floorplan.io_board_trial(w, h)
            self.assertEqual(floorplan.validate(fp), [], (w, h))
            self.assertEqual(len(fp["holes"]), 4)

    def test_board_is_95_by_97(self):
        fp = floorplan.io_board()
        self.assertEqual(fp["size"], (95.0, 97.0))
        self.assertTrue(fp["two_sided"])
        with self.assertRaises(ValueError):
            floorplan.io_board(95, 85)

    def test_contract_edges(self):
        fp = floorplan.io_board()
        edges = {a["ref"]: a.get("edge") for a in fp["anchors"]}
        for ref in ("J102", "J103", "J210", "J310"):
            self.assertEqual(edges[ref], "top")
        for ref in ("J101", "J502", "J503", "J504"):
            self.assertEqual(edges[ref], "left")

    def test_five_sources_together_pointing_down(self):
        fp = floorplan.io_board()
        leds = [a for a in fp["anchors"] if a["ref"].startswith("D4")]
        self.assertEqual(len(leds), 5)
        self.assertEqual({a["at"][1] for a in leds}, {fp["fibre"]["source_y"]})  # one row
        self.assertTrue(all(a["rot"] == 180 and a["side"] == "top" for a in leds))  # nut toward +y

    def test_fibre_geometry_meets_the_rules(self):
        fp = floorplan.io_board()
        g = fp["fibre"]["geometry"]
        self.assertGreaterEqual(g["bend_start_y"] - fp["fibre"]["nut_tip_y"], floorplan.FIBRE_STRAIGHT - 1e-6)
        self.assertGreater(g["underside_at_edge"], 1.0)  # clears the board's bottom edge
        self.assertGreater(g["past_edge_rear"], 0.0)  # crosses the tray beyond the board, ...
        self.assertLess(g["past_edge_rear"], g["tray_beyond_edge"])  # ... and before the tray ends
        n = fp["notch"]
        for x in fp["fibre"]["xs"]:
            self.assertTrue(n[0] + 1.1 < 10.0 + x < n[2] - 1.1)
        self.assertLess(n[3], -44.5 - 97.0)  # the notch is wholly beyond the board

    def test_lanes_clear_of_anchored_parts(self):
        fp = floorplan.io_board()
        for lane in fp["fibre"]["lanes"]:
            for a in fp["anchors"]:
                if a["ref"].startswith(("RV4", "TP4")):
                    b = floorplan.crt_abs("3296W" if a["ref"].startswith("RV") else "TP", a["rot"], a["at"])
                    self.assertIsNone(packing.intersect(lane, b), a["ref"])

    def test_rotate_box(self):
        self.assertEqual(floorplan.rotate_box((0, -2, 1, 1), 90), (-2, -1, 1, 0))


class TwoSide(unittest.TestCase):
    def test_sides(self):
        self.assertEqual(twoside.side_of("R501", "Resistor_SMD:R_0805_2012Metric_Pad1.20x1.40mm_HandSolder"), "bottom")
        self.assertEqual(twoside.side_of("U201", "Package_SO:SOIC-14_3.9x8.7mm_P1.27mm"), "bottom")
        for ref, fid in (("TP201", "TestPoint:TestPoint_Pad_D1.5mm"), ("F210", "Fuse:Fuse_1812_4532Metric_Pad1.30x3.40mm_HandSolder"),
                         ("U102", "Package_SO:SOIC-8-1EP_3.9x4.9mm_P1.27mm_EP2.29x3mm"),
                         ("R102", "Resistor_SMD:R_2512_6332Metric_Pad1.40x3.35mm_HandSolder"),
                         ("D103", "LED_SMD:LED_0805_2012Metric_Pad1.15x1.40mm_HandSolder"),
                         ("RV410", "Potentiometer_THT:Potentiometer_Bourns_3296W_Vertical")):
            self.assertEqual(twoside.side_of(ref, fid), "top", ref)

    def test_back_parts_are_low(self):
        for fid in twoside.HEIGHTS:
            if fid.startswith(twoside._BACK_OK):
                self.assertLessEqual(twoside.height_of(fid)[0], twoside.BACK_MAX_H, fid)

    def test_back_rule(self):
        self.assertTrue(twoside.back_rule_problems("J501", "Connector_IDC:IDC-Header_2x20_P2.54mm_Vertical", True))
        self.assertEqual(twoside.back_rule_problems("R1", "Resistor_SMD:R_0805_2012Metric_Pad1.20x1.40mm_HandSolder", False), [])

    def test_place_near(self):
        r = twoside.place_near(2, 2, (5, 5), [(4, 4, 6, 6)], 0.5, (0, 0, 20, 20))
        self.assertFalse(packing.overlaps(r, (4, 4, 6, 6), 0.5))
        self.assertLess(abs((r[0] + r[2]) / 2 - 5) + abs((r[1] + r[3]) / 2 - 5), 4.0)
        self.assertIsNone(twoside.place_near(5, 5, (2, 2), [], 0.5, (0, 0, 4, 4)))
        r = twoside.place_near(2, 2, (5, 5), [], 0.5, (0, 0, 20, 20), forbidden=[(3, 3, 7, 7)])
        self.assertIsNone(packing.intersect(r, (3, 3, 7, 7)))

    def test_net_target(self):
        pin_nets = {"R1": {"1": "A", "2": "GND"}, "U1": {"3": "A"}}
        t = twoside.net_target("R1", pin_nets, {("U1", "3"): (10.0, 4.0)}, {"GND"}, {"U1"})
        self.assertEqual(t, (10.0, 4.0))


class DrcPolicy(unittest.TestCase):
    def v(self, typ, desc="", items=(), group="violations"):
        return {"group": group, "severity": "error", "type": typ, "description": desc, "items": list(items)}

    def test_overlap_always_fails(self):
        r = sbuild.classify_drc([self.v("courtyards_overlap", "x", ["Footprint R1", "Footprint R2"])])
        self.assertEqual(len(r["failing"]), 1)

    def test_unrouted_reported_not_failed(self):
        r = sbuild.classify_drc([self.v("unconnected_items", group="unconnected_items")])
        self.assertEqual((len(r["failing"]), r["unrouted"]), (0, 1))

    def test_same_footprint_clearance_accepted_only_inside_one_part(self):
        inside = self.v("clearance", "Clearance violation (netclass 'PWR' clearance 0.4000 mm; actual 0.3 mm)",
                        ["Pad 1 [V12] of Q210 on F.Cu", "Pad 2 [X] of Q210 on F.Cu"])
        between = self.v("clearance", "Clearance violation (netclass 'PWR' clearance 0.4000 mm; actual 0.3 mm)",
                         ["Pad 1 [V12] of Q210 on F.Cu", "Pad 2 [X] of Q220 on F.Cu"])
        r = sbuild.classify_drc([inside, between])
        self.assertEqual(len(r["failing"]), 1)
        self.assertEqual(r["failing"][0], between)

    def test_parity_fails(self):
        p = self.v("missing_footprint", "Missing footprint R1 (10k)", group="schematic_parity")
        self.assertEqual(len(sbuild.parity_failures([p])), 1)


class FootprintTable(unittest.TestCase):
    def test_every_row_has_a_verdict(self):
        with open(os.path.join(os.path.dirname(TOOLS), "io-board", "footprints.toml"), "rb") as fh:
            rows = tomllib.load(fh)["footprint"]
        for r in rows:
            self.assertIn(r["checked"], ("yes", "no", "partly", "n/a"), r["id"])
            self.assertTrue(r["source"], r["id"])


if __name__ == "__main__":
    unittest.main()
