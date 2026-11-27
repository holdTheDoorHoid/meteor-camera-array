// Head layout, first unit, draft 0.4 (2026-11-26, nose revision 4, two-sided I/O board 95 x 97 mm, HUB turned). A block model, not a drawing:
// bought parts are plain boxes at their catalogue sizes, to check that they fit
// and to show where each one sits. See ../enclosure-and-wiring.md.
//
// Coordinates as in the nose model: X right, Y forward (out of the windows),
// Z up, looking out from behind. Millimetres. The nose plate's front face is Y = 0.
//
// view = "all"     everything, box drawn see-through
// view = "engine"  the part that comes off as one piece: lid, nose, tray, electronics
// show_labels      names on the parts (read from behind)

view = "all";
show_labels = true;
nose_stl = "../../software/skyplan/runs/nose-8mm-v4/nose.stl";

// ---- Box: Hammond 1590Z233, 280 x 230 x 111 mm outside (maker's page).
// Wall thickness is NOT from the maker: 4 mm is assumed. Check the drawing.
box_w = 230; box_h = 280; box_d = 111; lid_d = 20; wall = 4;
plate_back = -8; gasket = 2;
lid_front = plate_back - gasket;          // lid's outer face
box_x0 = -box_w/2;                         // nose plate centred left-right
box_z0 = -165.1;                           // from the lid drilling table: 22 mm of lid below the plate, 8 mm above
lid_inner = lid_front - wall;
rear_inner = lid_front - box_d + wall;

// ---- Tray
tray_front = -66; tray_t = 3; tray_rear = tray_front - tray_t;
tray_x0 = -105; tray_x1 = 105; tray_z0 = -155; tray_z1 = 105;

module label(t, size = 7) {
  if (show_labels) color("black") rotate([90, 0, 0]) linear_extrude(0.6)
    text(t, size = size, halign = "center", valign = "center", font = "Liberation Sans:style=Bold");
}

// A part lying on the tray's rear face: x0..x1, z0..z1, standing h mm off the tray.
module on_tray(name, x0, x1, z0, z1, h, col, size = 7) {
  color(col) translate([x0, tray_rear - h, z0]) cube([x1 - x0, h, z1 - z0]);
  translate([(x0 + x1)/2, tray_rear - h - 0.2, (z0 + z1)/2]) label(name, size);
}

module lid() {
  color("silver", 0.55) difference() {
    translate([box_x0, lid_front - lid_d, box_z0]) cube([box_w, lid_d, box_h]);
    translate([box_x0 + wall, lid_front - lid_d - 1, box_z0 + wall]) cube([box_w - 2*wall, lid_d - wall + 1, box_h - 2*wall]);
    // opening for the camera zone
    translate([-72, lid_front - wall - 1, -117.8]) cube([143, wall + 2, 198.9]);
  }
}

module base() {
  color("lightsteelblue", 0.28) difference() {
    translate([box_x0, lid_front - box_d, box_z0]) cube([box_w, box_d - lid_d, box_h]);
    translate([box_x0 + wall, lid_front - box_d + wall, box_z0 + wall]) cube([box_w - 2*wall, box_d, box_h - 2*wall]);
  }
  // feed-throughs in the lower wall
  for (p = [[-70, "silver"], [-30, "dimgray"], [10, "gold"], [50, "dimgray"], [85, "white"]])
    color(p[1]) translate([p[0], -85, box_z0 - 14]) cylinder(h = 20, r = 9);
}

module camera_zone() {
  // room the camera boards and their plugs need (from the nose model)
  color("orange", 0.25) translate([-69.5, -64, -115.8]) cube([139, 64 + lid_inner, 195]);
}

module tray() {
  color("dimgray") difference() {
    translate([tray_x0, tray_rear, tray_z0]) cube([tray_x1 - tray_x0, tray_t, tray_z1 - tray_z0]);
    // notch where the five timing-light fibres curve forward to the nose (from the board placement)
    translate([36.9, tray_rear - 1, tray_z0 - 1]) cube([59.2, tray_t + 2, 9]);
  }
  translate([66.5, tray_rear - 0.3, -150.5]) label("fibre notch", 4);
  // four pillars, which are also the nuts for the nose bolts
  for (x = [-80, 80]) for (z = [-113, 87])
    color("goldenrod") translate([x, tray_front, z]) rotate([-90, 0, 0]) cylinder(h = lid_inner - tray_front, r = 5);
}

module electronics() {
  on_tray("SW  network switch", -105, 38, 1, 105, 36, "steelblue");
  on_tray("L1 converter", 45, 102, 38, 103, 18, "mediumseagreen", 5);
  on_tray("L1 Pico 2", 45, 96, 5, 26, 8, "seagreen", 5);
  // HUB carrier turned upright (91.5 wide x 109 tall) to leave 23.5 mm for the I/O board's left-hand plugs
  on_tray("HUB  CM5 + carrier", -105, -13.5, -153.5, -44.5, 30, "firebrick", 6);
  on_tray("I/O board + GPS", 10, 105, -141.5, -44.5, 25, "darkorange", 6);
  // cable alley
  color("khaki", 0.5) translate([tray_x0, tray_rear - 1, -44]) cube([210, 1, 45]);
  translate([0, tray_rear - 1.3, -21.5]) label("cable alley: all plugs face here", 6);
}

module nose() {
  color("gainsboro") import(nose_stl, convexity = 8);
  // gasket under the plate (plate 195.5 x 250.4 from the nose report)
  color("black") translate([-97.75, plate_back - gasket, -143.5]) difference() {
    cube([195.5, gasket, 250.4]);
    translate([25.75, -1, 25.7]) cube([143, gasket + 2, 198.9]);
  }
}

nose(); lid(); tray(); electronics(); camera_zone();
if (view == "all") base();
