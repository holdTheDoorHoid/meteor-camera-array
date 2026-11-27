// Mounting hardware for the outdoor head: BRACKET, SHIELD and ARM.
// First unit, draft 0.1 (2026-11-26). Nothing here has been made or tested.
// See README.md in this folder. Millimetres and degrees throughout.
//
// TWO COORDINATE FRAMES
//   Head frame (same as ../layout/head-layout.scad and the nose model):
//     X right, Y forward (out of the windows), Z up, looking out from behind,
//     drawn as if the head were aimed level. Nose plate front face is Y = 0.
//   World frame (used to draw the assembly): x = right (same as X),
//     y = forward over the ground in the aim direction, z = straight up.
//     Origin = the tilt pivot (the axis the head tilts about).
//   The head is placed in the world by: move the pivot to the origin, then
//   tilt up by `elev` degrees about the left-right axis.
//
// VIEWS (set with -D 'view="..."' on the command line)
//   "assembly"        everything at elevation `elev` (default)
//   "flat_<part>"     one plate part laid flat, cut outline only (2D)
//   "engrave_<part>"  the engraving for that flat part (scale marks, numbers)
//   "dump"            no geometry; echoes every plate as data for check.py
//   parts: boxplate trunnion_r trunnion_l cheek_r cheek_l saddle clamp
//          wallsaddle clip shield arm post platform

// ==== PARAMETERS BEGIN (check.py reads this block; keep one `name = value;` per line)
elev = 40;              // elevation of the boresight, degrees above the horizon (20..70)
view = "assembly";
part = "boxplate";      // for view = "flat" or "engrave"
show_views = false;     // draw each camera's field of view (to 350 mm) in the assembly
show_pole = true;
mount_type = "pole";    // "pole" or "wall"
pole_d = 48.3;          // pole drawn in the pictures; the clamp takes 38..60

// ---- PLACEHOLDERS: Hammond 1590Z233 base mounting holes (NOT MEASURED) ----
box_hole_dx = 202;      // PLACEHOLDER P1: centre-to-centre across the box (X)
box_hole_dz = 252;      // PLACEHOLDER P2: centre-to-centre along the 280 mm side (Z)
box_hole_cz = -25.1;    // PLACEHOLDER P3: Z of the pattern's centre (assumed = box centre)
box_hole_d = 6.6;       // PLACEHOLDER P4: clearance hole for an assumed M6 screw

// ---- Head, from ../layout/head-layout.scad (do not change here) ----
box_w = 230;
box_h = 280;
box_d = 111;
lid_front = -10;
box_z0 = -165.1;

// ---- Materials: 5052-H32 aluminium sheet; inside bend radius 1.5 x thickness ----
k_factor = 0.40;        // ESTIMATE: neutral-axis position for the flat patterns; the cutting service applies its own
t_plate = 4;            // box plate (flat, no bends)
t_main = 5;             // trunnions and cheeks
r_main = 7.5;
t_sad = 6;              // saddle, rear clamp, wall saddle
r_sad = 9;
t_shield = 2;
r_shield = 3;
t_clip = 3;
r_clip = 4.5;
t_arm = 6;
r_arm = 9;
t_post = 4;
r_post = 6;
t_plat = 3;
r_plat = 4.5;

// ---- Tilt joint ----
piv_y = -156;           // pivot axis position in the head frame (30 mm behind the box plate)
piv_z = -25;
x_in = 80;              // outer face of each trunnion = inner face of each cheek
pivot_d = 10.5;         // M10 pivot bolt
pin_r = 140;            // radius of the index-pin holes from the pivot
pin_d = 6.2;            // 6 mm clevis pin; cut 6.2 (or cut 5.8 and ream 6.0 for less play)
fl_pin_a0 = 165;        // trunnion pin holes: first angle (head frame, see README)
fl_pin_pitch = 5;
fl_pin_n = 6;
ch_pin_a0 = 189;        // cheek pin holes: first angle (world frame)
ch_pin_pitch = 6;
ch_pin_n = 12;
slot_r = 95;            // radius of the clamp slot in the cheek
slot_w = 8.5;           // M8 clamp bolt
pointer_phi = 225;      // direction of the pointer notch on the cheek (world frame)
scale_r0 = 160;         // scale ticks start at this radius on the trunnion
fl_r = 190;             // outer radius of the trunnion's scale band
fl_band0 = 148;         // trunnion band, angles (head frame)
fl_band1 = 212;
cheek_r = 155;          // outer radius of the cheek round the pins
cheek_phi0 = 160;
cheek_phi_leg_rear = 250;
cheek_phi_leg_front = 292;
boss_r = 25;

// ---- Pole clamp (world frame, mm from the pivot) ----
sad_fs = 25;            // forward position of the saddle's flat lands (mid-thickness)
sad_a = 25;             // depth of the V notch
sad_flange = 70;        // saddle flanges reach forward this far, to bolt to the cheeks
sad_u0 = -385;          // bottom of saddle
sad_u1 = -230;          // top of saddle
clamp_c = 98;           // clamp bolt spacing across (two M8 bolts each side of the pole)
clamp_u_lo = -355;
clamp_u_hi = -260;
clamp_flange = 25;      // rear clamp stiffening flanges
wall_flange = 280;      // wall saddle: stand-off flanges
wall_foot = 47.5;       // wall saddle: feet

// ---- Shield ----
sh_gap = 15;            // air gap between box and shield
sh_front = -10;         // shield ends flush with the lid's front face (Y)
sh_back = -126;         // and at the box plate (Y)

// ---- Arm, post and sensor platform (world frame) ----
arm_u = -200;           // centre height of the arm
arm_h = 50;
arm_x1 = 405;           // outer end of the arm
post_x0 = 322;          // post: inboard leg position
post_top = 100;         // top of the post (platform underside)
plat_len = 105;         // platform depth behind the post
tongue_len = 40;        // 19 mm tongue the rain sensor's own arm clamps over
rain_d = 75;            // ESTIMATE envelope of the Hydreon RG-9 (tennis-ball sized dome)
rain_h = 70;
gps_d = 65;             // ESTIMATE envelope of a puck GPS antenna
gps_h = 22;
shade_d = 130;          // ESTIMATE envelope of a small multi-plate radiation shade
shade_h = 200;
// ==== PARAMETERS END

$fn = 48;

// ---------------------------------------------------------------- helpers
function m_t(v) = [[1,0,0,v[0]],[0,1,0,v[1]],[0,0,1,v[2]],[0,0,0,1]];
function m_rx(a) = [[1,0,0,0],[0,cos(a),-sin(a),0],[0,sin(a),cos(a),0],[0,0,0,1]];
function m_cols(x, y, z, o) = [[x[0],y[0],z[0],o[0]],[x[1],y[1],z[1],o[1]],[x[2],y[2],z[2],o[2]],[0,0,0,1]];
M_ID = m_t([0,0,0]);
M_MX = [[-1,0,0,0],[0,1,0,0],[0,0,1,0],[0,0,0,1]];          // mirror left-right
M_SW = [[1,0,0,0],[0,0,1,0],[0,1,0,0],[0,0,0,1]];           // (s, v, w) -> (s, w, v)
function circ(c, d, n = 32) = [for (i = [0:n-1]) c + d/2 * [cos(360*i/n), sin(360*i/n)]];
function rect(x0, x1, y0, y1) = [[x0,y0],[x1,y0],[x1,y1],[x0,y1]];
function arcpts(r, a0, a1, n = 24, c = [0,0]) = [for (i = [0:n]) c + r * [cos(a0 + (a1-a0)*i/n), sin(a0 + (a1-a0)*i/n)]];
function rnd(x) = round(x * 1000) / 1000;

// head frame -> world frame
H = m_rx(elev) * m_t([0, -piv_y, -piv_z]);

// ------------------------------------------------------ bent parts (generic)
// part = [name, side ("head"|"world"), placement 4x4, t, R, start [x,y], dir0 (deg),
//         segs = [[L, bend_after_deg, outline [[s,v]...], cuts [[poly]...]], ...]]
// Each segment is a plate whose mid-thickness plane follows the profile; s runs
// along the profile from the segment start, v along the bend lines.
function _starts(segs, i, p, d) = i >= len(segs) ? [] :
  concat([[p, d]], _starts(segs, i+1, p + segs[i][0]*[cos(d), sin(d)], d + segs[i][1]));
function seg_frames(pt) = [for (sd = _starts(pt[6], 0, pt[4], pt[5]))
  pt[2] * m_cols([cos(sd[1]), sin(sd[1]), 0], [-sin(sd[1]), cos(sd[1]), 0], [0,0,1], [sd[0][0], sd[0][1], 0]) * M_SW];
// part fields
function P_name(p) = p[0];
function P_side(p) = p[1];
function P_t(p) = p[3][0];
function P_R(p) = p[3][1];
// placement stored at index 2, [t,R] at 3, start at 4, dir at 5, segs at 6
function mkpart(name, side, pl, t, R, start, dir0, segs) = [name, side, pl, [t, R], start, dir0, segs];

module draw_part(pt) {
  fr = seg_frames(pt);
  t = pt[3][0];
  for (k = [0:len(pt[6])-1]) multmatrix(fr[k]) translate([0,0,-t/2]) linear_extrude(t)
    difference() { polygon(pt[6][k][2]); for (c = pt[6][k][3]) polygon(c); }
}

// flat pattern: setback and bend allowance
function _sb(pt, A) = tan(abs(A)/2) * (pt[3][1] + pt[3][0]/2);
function _ba(pt, A) = abs(A) * PI / 180 * (pt[3][1] + k_factor * pt[3][0]);
function _sb_prev(pt, k) = k == 0 ? 0 : _sb(pt, pt[6][k-1][1]);
// straight-portion start in flat coords
function _X(pt, k) = k == 0 ? 0 :
  _X(pt, k-1) + (pt[6][k-1][0] - _sb_prev(pt, k-1) - _sb(pt, pt[6][k-1][1])) + _ba(pt, pt[6][k-1][1]);
function flat_off(pt, k) = _X(pt, k) - _sb_prev(pt, k);
function bend_x(pt, k) = _X(pt, k) + (pt[6][k][0] - _sb_prev(pt, k) - _sb(pt, pt[6][k][1])) + _ba(pt, pt[6][k][1]) / 2;
function vmin(o) = min([for (p = o) p[1]]);
function vmax(o) = max([for (p = o) p[1]]);
function bend_lines(pt) = len(pt[6]) < 2 ? [] : [for (k = [0:len(pt[6])-2])
  let(a = pt[6][k][2], b = pt[6][k+1][2], v0 = max(vmin(a), vmin(b)), v1 = min(vmax(a), vmax(b)))
  [[bend_x(pt, k), v0], [bend_x(pt, k), v1], pt[6][k][1]]];

module flat_part(pt) {
  difference() {
    union() for (k = [0:len(pt[6])-1]) translate([flat_off(pt, k), 0]) polygon(pt[6][k][2]);
    for (k = [0:len(pt[6])-1]) translate([flat_off(pt, k), 0]) for (c = pt[6][k][3]) polygon(c);
  }
}

// ---------------------------------------------------------- P1 BOX PLATE
p1_x = 112;
p1_z1 = 112;
p1_y = -121 - t_plate/2;                 // mid-plane
tr_leg_x0 = 30;                          // trunnion base leg inner end
tr_studs_z = [piv_z - 85, piv_z - 30, piv_z + 30, piv_z + 85];
tr_stud_x = 48;
clip_side_z = [-100, 40];
clip_top_x = [-50, 50];
clip_stud_off = 11;
clip_a = 40;
clip_b = 45;
clip_w = 30;
clip_side_x0 = x_in + 8.5;               // 88.5: side clip leg A starts here
clip_top_z0 = box_z0 + box_h + sh_gap - t_clip/2 - clip_a;   // 88.4
sh_in_x = box_w/2 + sh_gap;              // 130: inner face of shield sides
sh_in_z = box_z0 + box_h + sh_gap;       // 129.9: inner face of shield top
p1_outline = concat(
  [[-p1_x, box_z0], [10, box_z0], [10, box_z0 - 30], [70, box_z0 - 30], [70, box_z0], [p1_x, box_z0]],
  [[p1_x, p1_z1], [-p1_x, p1_z1]]);
p1_cuts = concat(
  [for (sx = [-1, 1], sz = [-1, 1]) circ([sx*box_hole_dx/2, box_hole_cz + sz*box_hole_dz/2], box_hole_d)],
  [for (sx = [-1, 1], z = tr_studs_z) circ([sx*tr_stud_x, z], 6.0)],                         // M6 flush studs
  [for (sx = [-1, 1], z = clip_side_z) circ([sx*(clip_side_x0 + clip_stud_off), z], 5.0)],  // M5 flush studs
  [for (x = clip_top_x) circ([x, clip_top_z0 + clip_stud_off], 5.0)],
  [circ([25, box_z0 - 15], 5.5), circ([42, box_z0 - 15], 5.5), circ([58, box_z0 - 15], 6.6)], // two P-clips, bonding
  [concat(arcpts(14, 180, 360, 12, [0, -130]), arcpts(14, 0, 180, 12, [0, 60]))]              // window (heat, weight)
);
boxplate = mkpart("boxplate", "head", m_t([0, p1_y, 0]), t_plate, 0, [0,0], 0,
  [[1, 0, p1_outline, p1_cuts]]);

// ---------------------------------------------------------- P2 TRUNNION
// Base leg lies on the box plate's rear face; flange sticks back, carries
// the pivot, the six pin holes and the elevation scale.
tr_ya = -121 - t_plate - t_main/2;       // base leg mid-plane Y (-127.5)
tr_sp = tr_ya - piv_y;                   // pivot's s on the flange (28.5)
function tr_pt(rho, psi) = [tr_sp - rho*cos(psi), piv_z + rho*sin(psi)];
tr_legA = [[0, piv_z - 100], [x_in - t_main/2 - tr_leg_x0, piv_z - 100],
           [x_in - t_main/2 - tr_leg_x0, piv_z + 100], [0, piv_z + 100]];
tr_legA_cuts = [for (z = tr_studs_z) circ([tr_stud_x - tr_leg_x0, z], 6.6)];
tr_legB = concat([[0, piv_z - 100], [0, piv_z + 100]],
  [for (q = arcpts(fl_r, fl_band0, fl_band1, 32)) tr_pt(norm(q), atan2(q[1], q[0]))]);
tr_legB_cuts = concat(
  [circ(tr_pt(0, 0), pivot_d)],
  [circ(tr_pt(slot_r, 180), slot_w)],
  [for (i = [0:fl_pin_n-1]) circ(tr_pt(pin_r, fl_pin_a0 + fl_pin_pitch*i), pin_d, 24)],
  [circ(tr_pt(60, 150), 40), circ(tr_pt(60, 210), 40)]);
function trunnion(side) = mkpart(side > 0 ? "trunnion_r" : "trunnion_l", "head",
  side > 0 ? M_ID : M_MX, t_main, r_main, [tr_leg_x0, tr_ya], 0,
  [[x_in - t_main/2 - tr_leg_x0, -90, tr_legA, tr_legA_cuts],
   [fl_r + tr_sp + 5, 0, tr_legB, tr_legB_cuts]]);

// ---------------------------------------------------------- P3 CHEEK
// Flat plate in the world's forward-up plane, outside each trunnion.
function pol(r, a) = r * [cos(a), sin(a)];
ch_notch = [pol(cheek_r, pointer_phi - 1.2), pol(cheek_r - 4, pointer_phi), pol(cheek_r, pointer_phi + 1.2)];
ch_outline = concat(
  arcpts(cheek_r, cheek_phi0, pointer_phi - 1.2, 20),
  ch_notch,
  arcpts(cheek_r, pointer_phi + 1.2, cheek_phi_leg_rear, 8),
  [[sad_fs, sad_u1 - 10], [sad_fs, sad_u0], [sad_fs + sad_flange, sad_u0], [sad_fs + sad_flange, sad_u1 + 5],
   pol(cheek_r, cheek_phi_leg_front)],
  arcpts(boss_r, cheek_phi_leg_front - 360, cheek_phi0, 24));
function slotpoly(r, w, a0, a1) = concat(arcpts(r + w/2, a0, a1, 24), arcpts(w/2, a1, a1 + 180, 8, pol(r, a1)),
  arcpts(r - w/2, a1, a0, 24), arcpts(w/2, a0 + 180, a0 + 360, 8, pol(r, a0)));
arm_holes_world = [[48, arm_u + 12], [48, arm_u - 12], [20, arm_u]];   // (forward, up)
sad_bolt_f = sad_fs + 45;
sad_bolt_u = [-260, -355];
ch_cuts = concat(
  [circ([0,0], pivot_d)],
  [slotpoly(slot_r, slot_w, 180 + 20 - 1.5, 180 + 70 + 1.5)],
  [for (j = [0:ch_pin_n-1]) circ(pol(pin_r, ch_pin_a0 + ch_pin_pitch*j), pin_d, 24)],
  [for (u = sad_bolt_u) circ([sad_bolt_f, u], 8.5)],
  [for (h = arm_holes_world) circ(h, 6.6)],
  [circ([0, -165], 6.6), circ([-22, -168], 5.5)]);       // bonding hole, P-clip hole
function cheek(side) = mkpart(side > 0 ? "cheek_r" : "cheek_l", "world",
  m_cols([0,1,0], [1,0,0], [0,0,1], [side*(x_in + t_main/2), 0, 0]), t_main, r_main, [0,0], 0,
  [[1, 0, ch_outline, ch_cuts]]);

// ---------------------------------------------------------- P4 SADDLE and P5 REAR CLAMP
// Profile seen from above: forward flanges to the cheeks, flat lands with the
// clamp bolts, and a 90-degree V notch that the pole sits in.
sad_xf = x_in - t_sad/2;                 // flange mid-plane |x| (77)
sad_L = sqrt(2) * sad_a;
sad_land = sad_xf - sad_a;
sad_v = [sad_u0, sad_u1];
function vrect(L) = rect(0, L, sad_v[0], sad_v[1]);
function clamp_holes(s) = [for (u = [clamp_u_lo, clamp_u_hi]) circ([s, u], 9)];
saddle = mkpart("saddle", "world", M_ID, t_sad, r_sad, [-sad_xf, sad_fs + sad_flange], -90,
  [[sad_flange, 90, vrect(sad_flange), [for (u = sad_bolt_u) circ([sad_flange - (sad_bolt_f - sad_fs), u], 8.5)]],
   [sad_land, 45, vrect(sad_land), clamp_holes(sad_xf - clamp_c/2)],
   [sad_L, -90, vrect(sad_L), []],
   [sad_L, 45, vrect(sad_L), []],
   [sad_land, 90, vrect(sad_land), clamp_holes(clamp_c/2 - sad_a)],
   [sad_flange, 0, vrect(sad_flange), [for (u = sad_bolt_u) circ([sad_bolt_f - sad_fs, u], 8.5)]]]);
// pole centre for a pole of diameter d (mid-plane contact model)
function pole_f(d) = sad_fs + sad_a - (d/2 + t_sad/2) * sqrt(2);
// rear clamp: V opening forward, flanges bent backward for stiffness
cl_xf = clamp_c/2 + 21;                  // flange position |x| (70)
cl_land = cl_xf - sad_a;
function clamp_part(d) = let(fr = pole_f(d) + sad_a - (d/2 + t_sad/2)*sqrt(2))   // rear lands' f
  mkpart("clamp", "world", M_ID, t_sad, r_sad, [-cl_xf, fr - clamp_flange], 90,
  [[clamp_flange, -90, vrect(clamp_flange), []],
   [cl_land, -45, vrect(cl_land), clamp_holes(cl_xf - clamp_c/2)],
   [sad_L, 90, vrect(sad_L), []],
   [sad_L, -45, vrect(sad_L), []],
   [cl_land, -90, vrect(cl_land), clamp_holes(clamp_c/2 - sad_a)],
   [clamp_flange, 0, vrect(clamp_flange), []]]);
// wall saddle: same V and lands, long stand-off flanges and feet to the wall
wall_v = [-75, 75];
function wrect(L) = rect(0, L, wall_v[0], wall_v[1]);
function wclamp(s) = [for (u = [-50, 50]) circ([s, u], 9)];
wallsaddle = mkpart("wallsaddle", "world", M_ID, t_sad, r_sad, [-sad_xf - wall_foot, wall_flange], 0,
  [[wall_foot, -90, wrect(wall_foot), [for (u = [-50, 50]) circ([20, u], 9)]],
   [wall_flange, 90, wrect(wall_flange), []],
   [sad_land, 45, wrect(sad_land), wclamp(sad_xf - clamp_c/2)],
   [sad_L, -90, wrect(sad_L), []],
   [sad_L, 45, wrect(sad_L), []],
   [sad_land, 90, wrect(sad_land), wclamp(clamp_c/2 - sad_a)],
   [wall_flange, -90, wrect(wall_flange), []],
   [wall_foot, 0, wrect(wall_foot), [for (u = [-50, 50]) circ([wall_foot - 20, u], 9)]]]);

// ---------------------------------------------------------- SHIELD and its CLIPS
clip_holesB = [for (s = [20, 35]) circ([s, clip_w/2], 5.5)];
function clip_segs() = [[clip_a, 90, rect(0, clip_a, 0, clip_w), [circ([clip_stud_off, clip_w/2], 5.5)]],
                        [clip_b, 0, rect(0, clip_b, 0, clip_w), clip_holesB]];
clip_y = -121 - t_plate - t_clip/2;      // -126.5
function clip_side(sx, zc) = mkpart("clip", "head", (sx > 0 ? M_ID : M_MX) * m_t([0, 0, zc - clip_w/2]),
  t_clip, r_clip, [clip_side_x0, clip_y], 0, clip_segs());
function clip_top(xc) = mkpart("clip", "head",
  m_cols([0,0,1], [0,1,0], [-1,0,0], [xc + clip_w/2, 0, 0]),
  t_clip, r_clip, [clip_top_z0, clip_y], 0, clip_segs());
clips = concat([for (sx = [-1, 1], z = clip_side_z) clip_side(sx, z)], [for (x = clip_top_x) clip_top(x)]);
// clip leg B bolt positions, as Y in the head frame
clip_bolt_y = [for (s = [20, 35]) clip_y + s];
sh_mx = sh_in_x + t_shield/2;            // 131
sh_mz = sh_in_z + t_shield/2;            // 130.9
sh_side = sh_mz - box_z0;
sh_v = [-sh_back, -sh_front];            // v = -Y
shield = mkpart("shield", "head", m_cols([1,0,0], [0,0,1], [0,-1,0], [0,0,0]), t_shield, r_shield,
  [-sh_mx, box_z0], 90,
  [[sh_side, -90, rect(0, sh_side, sh_v[1], sh_v[0]),
      [for (z = clip_side_z, y = clip_bolt_y) circ([z - box_z0, -y], 5.5)]],
   [2*sh_mx, -90, rect(0, 2*sh_mx, sh_v[1], sh_v[0]),
      [for (x = clip_top_x, y = clip_bolt_y) circ([x + sh_mx, -y], 5.5)]],
   [sh_side, 0, rect(0, sh_side, sh_v[1], sh_v[0]),
      [for (z = clip_side_z, y = clip_bolt_y) circ([sh_mz - z, -y], 5.5)]]]);

// ---------------------------------------------------------- ARM, POST, PLATFORM
arm_tab_x = x_in + t_main + t_arm/2;     // 88
arm_tab_f0 = 60;
arm_body_f = 3;
arm_v = [arm_u - arm_h/2, arm_u + arm_h/2];
post_xa = arm_x1 - 3;                    // post leg A outer end (402)
post_hole_x = [360, 390];
arm = mkpart("arm", "world", M_ID, t_arm, r_arm, [arm_tab_x, arm_tab_f0], -90,
  [[arm_tab_f0 - arm_body_f, 90, rect(0, arm_tab_f0 - arm_body_f, arm_v[0], arm_v[1]),
      [for (h = arm_holes_world) circ([arm_tab_f0 - h[0], h[1]], 6.6)]],
   [arm_x1 - arm_tab_x, 0, rect(0, arm_x1 - arm_tab_x, arm_v[0], arm_v[1]),
      concat([for (x = post_hole_x, dv = [-12, 12]) circ([x - arm_tab_x, arm_u + dv], 6.6)],
             [for (x = [150, 230]) circ([x - arm_tab_x, arm_u + 15], 5.5)],       // P-clips
             [for (x = [270, 310]) circ([x - arm_tab_x, arm_u - 13], 6.6)])]]);   // shade bracket (PLACEHOLDER)
post_f = -t_arm*0 - t_post/2;            // leg A mid-plane f (-2): against the arm's rear face (f = 0)
post_lenA = post_xa - post_x0 - t_post/2;
post_v = [arm_v[0], post_top];
plat_hole_x = [345, 385];
post = mkpart("post", "world", M_ID, t_post, r_post, [post_xa, post_f], 180,
  [[post_lenA, 90, rect(0, post_lenA, post_v[0], post_v[1]),
      concat([for (x = post_hole_x, dv = [-12, 12]) circ([post_xa - x, arm_u + dv], 6.6)],
             [for (x = plat_hole_x) circ([post_xa - x, post_top - 20], 5.5)])],
   [40, 0, rect(0, 40, post_v[0], post_v[1]), [for (u = [-120, 0]) circ([20, u], 5.5)]]]);   // P-clips
plat_f = -t_post - t_plat/2;             // tab mid-plane f (-5.5)
plat_tab = 40 + t_plat/2;
plat_v = [post_x0 + t_post + 2, post_xa];  // X range (328..402)
plat_mid = (plat_v[0] + plat_v[1]) / 2;
gps_s = 40;
platform = mkpart("platform", "world", m_cols([0,1,0], [0,0,1], [1,0,0], [0,0,0]), t_plat, r_plat,
  [plat_f, post_top - 40], 90,
  [[plat_tab, 90, rect(0, plat_tab, plat_v[0], plat_v[1]), [for (x = plat_hole_x) circ([20, x], 5.5)]],
   [plat_len + tongue_len, 0, [[0, plat_v[0]], [plat_len, plat_v[0]], [plat_len, plat_mid - 9.5],
        [plat_len + tongue_len, plat_mid - 9.5], [plat_len + tongue_len, plat_mid + 9.5],
        [plat_len, plat_mid + 9.5], [plat_len, plat_v[1]], [0, plat_v[1]]],
      [circ([gps_s, plat_mid], 12.7), circ([plat_len + 12, plat_mid], 6.6), circ([plat_len + 32, plat_mid], 6.6)]]]);
// sensor and shade positions (world)
plat_u = post_top + t_plat;
gps_pos = [plat_mid, plat_f - t_plat/2 - gps_s, plat_u];
rain_pos = [plat_mid, plat_f - t_plat/2 - plat_len - tongue_len - rain_d/2 + 5, plat_u];
shade_pos = [290, arm_body_f + t_arm/2 + 5 + shade_d/2, arm_v[0] - 5 - shade_h];   // bottom centre

// ---------------------------------------------------------- lists
head_parts = concat([boxplate, trunnion(1), trunnion(-1), shield], clips);
world_parts = concat([cheek(1), cheek(-1), saddle, clamp_part(pole_d), arm, post, platform]);
all_flat = [["boxplate", boxplate], ["trunnion_r", trunnion(1)], ["trunnion_l", trunnion(-1)],
            ["cheek_r", cheek(1)], ["cheek_l", cheek(-1)], ["saddle", saddle], ["clamp", clamp_part(48.3)],
            ["wallsaddle", wallsaddle], ["clip", clips[0]], ["shield", shield], ["arm", arm],
            ["post", post], ["platform", platform]];

// ---------------------------------------------------------- flat views and engraving
// Every flat drawing is seen from the face that carries the engraving, which is
// the face on the OUTSIDE of the bends (the face you see on the finished part).
// Left and right trunnions and cheeks are mirror images of each other.
function flat_mirror(n) = n == "trunnion_r" || n == "cheek_l";
function flat_base(n) = n == "trunnion_l" ? "trunnion_r" : n == "cheek_l" ? "cheek_r" : n;
module flat_view(n) { mirror([0, flat_mirror(n) ? 1 : 0]) flat_part(_find(flat_base(n))); }
module tick(a, b) { hull() { translate(a) circle(d = 0.4, $fn = 8); translate(b) circle(d = 0.4, $fn = 8); } }
module label(c, t, sz) { translate(c) text(t, size = sz, halign = "center", valign = "center", font = "Liberation Sans:style=Bold"); }
module engrave_view(n) {
  mv = flat_mirror(n) ? -1 : 1;
  function mp(p) = [p[0], mv * p[1]];
  if (n == "trunnion_r" || n == "trunnion_l") {
    o = flat_off(trunnion(1), 1);
    // ticks every degree, longer every 5 and 10; numbers every 10 (read against the cheek's notch)
    for (th = [20:70]) let(psi = pointer_phi - th, L = th % 10 == 0 ? 11 : th % 5 == 0 ? 8 : 5)
      tick(mp(tr_pt(scale_r0, psi) + [o, 0]), mp(tr_pt(scale_r0 + L, psi) + [o, 0]));
    for (th = [20:10:70]) label(mp(tr_pt(scale_r0 + 20, pointer_phi - th) + [o, 0]), str(th), 5);
    label(mp(tr_pt(110, 200) + [o, 0]), n == "trunnion_r" ? "R" : "L", 7);
  }
  if (n == "cheek_r" || n == "cheek_l") {
    for (j = [0:ch_pin_n-1]) label(mp(pol(pin_r - 13, ch_pin_a0 + ch_pin_pitch*j)), str(j + 1), 4.5);
    label(mp(pol(60, 215)), n == "cheek_r" ? "R" : "L", 7);
  }
  if (n == "saddle")       // drill mark for the optional pole dowel, on the left V face
    translate([flat_off(saddle, 2) + sad_L - 25, (sad_u0 + sad_u1)/2]) { circle(d = 1.0, $fn = 12); difference() { circle(d = 8); circle(d = 7.4); } }
}

// ---------------------------------------------------------- 3D extras
module head_block() {
  // box (Hammond 1590Z233 outline), lid line, nose (imported STL)
  color("lightsteelblue") difference() {
    translate([-box_w/2, lid_front - box_d, box_z0]) cube([box_w, box_d, box_h]);
    translate([-box_w/2 - 1, lid_front - 20.5, box_z0 - 1]) cube([box_w + 2, 1, box_h + 2]);   // lid joint groove
  }
  color("gainsboro") import("../../software/skyplan/runs/nose-8mm-v3/nose.stl", convexity = 8);
  // the lower-wall feed-throughs, as in the layout model
  for (p = [[-70, "silver"], [-30, "dimgray"], [10, "gold"], [50, "dimgray"], [85, "white"]])
    color(p[1]) translate([p[0], -85, box_z0 - 14]) cylinder(h = 14, r = 9);
}
module hw_bolt(d, L) { color("dimgray") cylinder(d = d, h = L, center = true); }
module head_hardware() {
  for (sx = [-1, 1]) {
    // pivot bolts, clamp bolts and index pins (shown in the 40-degree hole pair)
    translate([sx * x_in, piv_y, piv_z]) rotate([0, 90, 0]) hw_bolt(10, 30);
    translate([sx * x_in, piv_y - slot_r, piv_z]) rotate([0, 90, 0]) hw_bolt(8, 26);
  }
}
module view_cones() {
  cams = [[-21.82, 11.26, [-41.5, 31.5], 45.5, 21.55], [21.82, 11.26, [41.5, 31.5], 45.5, 21.55],
          [-21.82, -11.26, [-41.5, -31.5], 45.5, 21.55], [21.82, -11.26, [41.5, -31.5], 45.5, 21.55],
          [0, 0, [0, -86], 51.6, 24.95]];
  ah = atan(3.84/8.5) + 3; av = atan(2.16/8.5) + 3; D = 350;
  for (c = cams) let(tr = c[0], ti = c[1],
      ax = [sin(tr)*cos(ti), cos(tr)*cos(ti), sin(ti)], hh = [cos(tr), -sin(tr), 0], vv = cross(hh, ax),
      o = [c[2][0], 0, c[2][1]] + c[3]*ax, r = c[4],
      P = [for (sh = [-1, 1], sv = [-1, 1]) o + sh*r*hh + sv*r*vv],
      Q = [for (sh = [-1, 1], sv = [-1, 1]) o + D*ax + sh*(r + D*tan(ah))*hh + sv*(r + D*tan(av))*vv])
    color("yellow", 0.18) polyhedron(concat(P, Q), [[0,1,3,2],[4,6,7,5],[0,4,5,1],[1,5,7,3],[3,7,6,2],[2,6,4,0]]);
}
function pin_pair(th) = [for (i = [0:fl_pin_n-1], j = [0:ch_pin_n-1])
  if (abs(fl_pin_a0 + fl_pin_pitch*i + th - (ch_pin_a0 + ch_pin_pitch*j)) < 0.01) [i, j]];
module world_hardware() {
  pp = pin_pair(round(elev));
  if (len(pp) > 0) for (sx = [-1, 1]) let(c = pol(pin_r, ch_pin_a0 + ch_pin_pitch*pp[0][1]))
    color("red") translate([sx * x_in, c[0], c[1]]) rotate([0, 90, 0]) cylinder(d = 6, h = 24, center = true);
  // clamp bolts through saddle and rear clamp
  for (sx = [-1, 1], u = [clamp_u_lo, clamp_u_hi]) color("dimgray")
    translate([sx*clamp_c/2, pole_f(pole_d) - 40, u]) rotate([-90, 0, 0]) cylinder(d = 8, h = 90);
  // sensors and the air-sensor shade (envelopes only)
  color("white") translate(rain_pos) cylinder(d = rain_d, h = rain_h);
  color("darkslategray") translate(gps_pos) cylinder(d = gps_d, h = gps_h);
  color("whitesmoke") translate(shade_pos) cylinder(d = shade_d, h = shade_h);
  if (show_pole && mount_type == "pole")
    color("darkgray") translate([0, pole_f(pole_d), -700]) cylinder(d = pole_d, h = 700 + sad_u1 + 10);
}

// ---------------------------------------------------------- output
module assembly() {
  multmatrix(H) {
    head_block();
    for (p = head_parts) color(p[0] == "shield" ? "white" : p[0] == "clip" ? "orange" : "steelblue") draw_part(p);
    head_hardware();
    if (show_views) view_cones();
  }
  for (p = world_parts) color(p[0] == "arm" || p[0] == "post" || p[0] == "platform" ? "seagreen" :
                              p[0] == "saddle" || p[0] == "clamp" ? "slategray" : "cadetblue") draw_part(p);
  world_hardware();
}

function _find(n) = [for (f = all_flat) if (f[0] == n) f[1]][0];
if (view == "assembly") assembly();
else if (view == "dump") {
  echo(str("ELEV|", elev));
  for (p = concat(head_parts, world_parts)) let(fr = seg_frames(p))
    for (k = [0:len(p[6])-1]) echo(str("PRISM|", p[0], "|", p[1], "|", fr[k], "|", p[6][k][2], "|", p[3][0]));
  for (f = all_flat) echo(str("FLAT|", f[0], "|", f[1][3][0], "|", f[1][3][1],
      "|", [for (k = [0:len(f[1][6])-1]) [flat_off(f[1], k), f[1][6][k][2], f[1][6][k][3]]], "|", bend_lines(f[1])));
  echo(str("POLEF|", pole_f(38), "|", pole_f(60), "|", pole_f(pole_d)));
  echo(str("SENSORS|", rain_pos, "|", gps_pos, "|", shade_pos));
}
else if (view == "flat") projection() linear_extrude(1) flat_view(part);   // the cut outline, via projection()
else if (view == "engrave") engrave_view(part);
