#!/usr/bin/env python3
"""Checks and calculations for the meteor-head mount (hardware/mount).

Reads the parameter block at the top of mount.scad, asks OpenSCAD for the
plate geometry (view="dump"), then:
  - masses, centre of mass, moments about the tilt pivot, wind loads,
    bolt / pin / plate / clamp checks (all ESTIMATES, see README);
  - geometry checks at every elevation from 20 to 70 degrees in 1-degree steps:
    parts hitting each other, anything in a camera's view (plus margin),
    in the cloud sensor's cone, above the rain sensor, the GPS antenna's
    sky, and whether the lid-and-nose assembly can slide off forwards;
  - the index-pin table and the azimuth range when mounted on a wall.
Writes check-results.md and parts.csv next to this file.
Standard library only.  Run:  python3 check.py
"""
import math, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCAD = os.path.join(HERE, "mount.scad")
WORK = os.path.join(HERE, "work")
OPENSCAD = ["flatpak", "run", "--filesystem=" + os.path.dirname(os.path.dirname(HERE)), "org.openscad.OpenSCAD"]

# ------------------------------------------------------------------ inputs
def read_params():
    txt = open(SCAD).read()
    blk = txt.split("// ==== PARAMETERS BEGIN")[1].split("// ==== PARAMETERS END")[0]
    env = {}
    for line in blk.splitlines():
        line = line.split("//")[0].strip()
        m = re.match(r"^(\w+)\s*=\s*(.+);$", line)
        if not m:
            continue
        expr = m.group(2).replace("true", "True").replace("false", "False")
        env[m.group(1)] = eval(expr, {"__builtins__": {}}, dict(env))
    return env

def run_dump():
    os.makedirs(WORK, exist_ok=True)
    out = os.path.join(WORK, "dump.echo")
    subprocess.run(OPENSCAD + ["-o", out, "-D", 'view="dump"', SCAD], check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    prisms, flats, extra = [], {}, {}
    for line in open(out):
        m = re.match(r'ECHO: "(.*)"\s*$', line.strip())
        if not m:
            continue
        f = m.group(1).split("|")
        if f[0] == "PRISM":
            prisms.append(dict(name=f[1], side=f[2], F=eval(f[3]), poly=eval(f[4]), t=float(f[5])))
        elif f[0] == "FLAT":
            flats[f[1]] = dict(t=float(f[2]), R=float(f[3]), segs=eval(f[4]), bends=eval(f[5]))
        elif f[0] in ("POLEF", "SENSORS"):
            extra[f[0]] = [eval(x) for x in f[1:]]
    return prisms, flats, extra

P = read_params()
PRISMS, FLATS, EXTRA = run_dump()
DEG = math.pi / 180
G = 9.81
RHO_AL = 2.68e-6          # kg per mm^3, 5052 aluminium
YIELD_AL = 193.0          # MPa, 5052-H32 typical handbook value (ESTIMATE; check the mill certificate)

# ------------------------------------------------------------------ small geometry helpers
def mat_apply(F, p):
    return [F[i][0]*p[0] + F[i][1]*p[1] + F[i][2]*p[2] + F[i][3] for i in range(3)]

def mat_inv_apply(F, p):     # F is orthonormal + translation
    d = [p[i] - F[i][3] for i in range(3)]
    return [sum(F[r][c]*d[r] for r in range(3)) for c in range(3)]

def area(poly):
    return 0.5 * sum(poly[i][0]*poly[i-1][1] - poly[i-1][0]*poly[i][1] for i in range(len(poly)))

def inside(poly, x, y):
    c = False
    n = len(poly)
    for i in range(n):
        x1, y1 = poly[i]; x2, y2 = poly[i-1]
        if (y1 > y) != (y2 > y) and x < (x2-x1)*(y-y1)/(y2-y1) + x1:
            c = not c
    return c

def edge_dist(poly, x, y):
    best = 1e9
    for i in range(len(poly)):
        x1, y1 = poly[i-1]; x2, y2 = poly[i]
        dx, dy = x2-x1, y2-y1
        L2 = dx*dx + dy*dy
        u = 0 if L2 == 0 else max(0, min(1, ((x-x1)*dx + (y-y1)*dy)/L2))
        best = min(best, math.hypot(x1 + u*dx - x, y1 + u*dy - y))
    return best

def sample_poly(poly, step_in=7.0, step_edge=3.0):
    xs = [p[0] for p in poly]; ys = [p[1] for p in poly]
    pts = []
    for i in range(len(poly)):
        x1, y1 = poly[i-1]; x2, y2 = poly[i]
        n = max(1, int(math.hypot(x2-x1, y2-y1) / step_edge))
        pts += [(x1 + (x2-x1)*k/n, y1 + (y2-y1)*k/n) for k in range(n)]
    x = min(xs)
    while x < max(xs):
        y = min(ys)
        while y < max(ys):
            if inside(poly, x, y):
                pts.append((x, y))
            y += step_in
        x += step_in
    return pts

def rot_x(p, a):            # head -> world rotation part (tilt up by a)
    c, s = math.cos(a*DEG), math.sin(a*DEG)
    return [p[0], c*p[1] - s*p[2], s*p[1] + c*p[2]]

PIV = [0.0, P["piv_y"], P["piv_z"]]
def head_to_world(p, el):
    return rot_x([p[0]-PIV[0], p[1]-PIV[1], p[2]-PIV[2]], el)
def world_to_head(p, el):
    q = rot_x(p, -el)
    return [q[0]+PIV[0], q[1]+PIV[1], q[2]+PIV[2]]

# ------------------------------------------------------------------ solids for the clearance checks
class Prism:
    def __init__(self, d):
        self.name, self.side, self.F, self.poly, self.t = d["name"], d["side"], d["F"], d["poly"], d["t"]
        xs = [p[0] for p in self.poly]; ys = [p[1] for p in self.poly]
        self.bb2 = (min(xs), max(xs), min(ys), max(ys))
        corners = [mat_apply(self.F, [x, y, w]) for x in self.bb2[:2] for y in self.bb2[2:] for w in (-self.t/2, self.t/2)]
        self.lo = [min(c[i] for c in corners) for i in range(3)]
        self.hi = [max(c[i] for c in corners) for i in range(3)]
    def points(self):
        pts = []
        for (s, v) in sample_poly(self.poly):
            for w in (-self.t/2, self.t/2):
                pts.append(mat_apply(self.F, [s, v, w]))
        return pts
    def hit(self, p, clr):
        if any(p[i] < self.lo[i]-clr or p[i] > self.hi[i]+clr for i in range(3)):
            return False
        s, v, w = mat_inv_apply(self.F, p)
        if abs(w) > self.t/2 + clr:
            return False
        if inside(self.poly, s, v):
            return True
        return clr > 0 and edge_dist(self.poly, s, v) <= clr

class Box:
    def __init__(self, name, lo, hi):
        self.name, self.lo, self.hi = name, lo, hi
    def hit(self, p, clr):
        return all(self.lo[i]-clr <= p[i] <= self.hi[i]+clr for i in range(3))
    def points(self, step=10):
        pts = []
        lo, hi = self.lo, self.hi
        n = [max(1, int((hi[i]-lo[i])/step)) for i in range(3)]
        for i in range(n[0]+1):
            for j in range(n[1]+1):
                for k in range(n[2]+1):
                    if i in (0, n[0]) or j in (0, n[1]) or k in (0, n[2]):
                        pts.append([lo[0]+(hi[0]-lo[0])*i/n[0], lo[1]+(hi[1]-lo[1])*j/n[1], lo[2]+(hi[2]-lo[2])*k/n[2]])
        return pts

class Cyl:      # vertical cylinder in the world frame
    def __init__(self, name, c, d, z0, z1):
        self.name, self.c, self.r, self.z0, self.z1 = name, c, d/2, z0, z1
        self.lo = [c[0]-d/2, c[1]-d/2, z0]; self.hi = [c[0]+d/2, c[1]+d/2, z1]
    def hit(self, p, clr):
        return self.z0-clr <= p[2] <= self.z1+clr and math.hypot(p[0]-self.c[0], p[1]-self.c[1]) <= self.r+clr
    def points(self, step=8):
        pts = []
        nz = max(1, int((self.z1-self.z0)/step)); na = max(8, int(2*math.pi*self.r/step))
        for k in range(nz+1):
            z = self.z0 + (self.z1-self.z0)*k/nz
            for a in range(na):
                pts.append([self.c[0]+self.r*math.cos(2*math.pi*a/na), self.c[1]+self.r*math.sin(2*math.pi*a/na), z])
        for rr in (0.0, self.r*0.5):
            for a in range(na):
                for z in (self.z0, self.z1):
                    pts.append([self.c[0]+rr*math.cos(2*math.pi*a/na), self.c[1]+rr*math.sin(2*math.pi*a/na), z])
        return pts

head_prisms = [Prism(d) for d in PRISMS if d["side"] == "head"]
world_prisms = [Prism(d) for d in PRISMS if d["side"] == "world"]
BOX = Box("box", [-115, -121, P["box_z0"]], [115, -10, P["box_z0"]+280])
NOSE = Box("nose (bounding box)", [-104.0, -31.4, -143.6], [104.0, 79.4, 106.9])
CABLES = Box("plugs and cable bends under the lower wall (ESTIMATE 65 mm)", [-80, -100, P["box_z0"]-65], [95, -70, P["box_z0"]])
head_solids = head_prisms + [BOX, NOSE, CABLES]

rain_pos, gps_pos, shade_pos = EXTRA["SENSORS"]
polef38, polef60, _ = EXTRA["POLEF"]
RAIN = Cyl("rain sensor (envelope)", rain_pos[:2], P["rain_d"], rain_pos[2], rain_pos[2]+P["rain_h"])
GPS = Cyl("GPS antenna (envelope)", gps_pos[:2], P["gps_d"], gps_pos[2], gps_pos[2]+P["gps_h"])
SHADE = Cyl("air-sensor shade (envelope)", shade_pos[:2], P["shade_d"], shade_pos[2], shade_pos[2]+P["shade_h"])
pole_top = P["sad_u1"] + 10
POLES = [Cyl("pole 38 mm", [0, polef38], 38, -900, pole_top), Cyl("pole 60 mm", [0, polef60], 60, -900, pole_top)]
world_solids = world_prisms + [RAIN, GPS, SHADE]

ELEVS = list(range(20, 71))
ELEVS_SHOW = (20, 40, 70)
out = []
def say(s=""):
    out.append(s); print(s)

# point clouds
head_pts = {}      # name -> points in head frame
for pr in head_prisms:
    head_pts.setdefault(pr.name, []).extend(pr.points())
world_pts = {}
for so in world_solids:
    world_pts.setdefault(so.name, []).extend(so.points())
pole_pts = {}
for so in POLES:
    pole_pts[so.name] = so.points(step=12)

# ------------------------------------------------------------------ 1. masses and flat sizes
def flat_info(name):
    f = FLATS[name]
    a = 0.0; xs = []; ys = []
    for off, outline, cuts in f["segs"]:
        a += abs(area(outline)) - sum(abs(area(c)) for c in cuts)
        xs += [p[0] + off for p in outline]; ys += [p[1] for p in outline]
    t, R = f["t"], f["R"]
    for b in f["bends"]:          # remove the double-counted overlap at each bend
        A = abs(b[2]); sb = math.tan(A/2*DEG)*(R + t/2); ba = A*DEG*(R + P["k_factor"]*t)
        a -= (2*sb - ba) * abs(b[1][1] - b[0][1])
    return dict(area=a, t=t, R=R, mass=a*t*RHO_AL, w=max(xs)-min(xs), h=max(ys)-min(ys), nb=len(f["bends"]),
                bends=f["bends"])

QTY = {"boxplate": 1, "trunnion_r": 1, "trunnion_l": 1, "cheek_r": 1, "cheek_l": 1, "saddle": 1,
       "clamp": 1, "wallsaddle": 0, "clip": 6, "shield": 1, "arm": 1, "post": 1, "platform": 1}
PARTINFO = {n: flat_info(n) for n in FLATS}
# the left-hand parts are mirror images; their flat data equals the right-hand ones
say("# Mount checks and calculations (generated by check.py)")
say()
say("Every figure here is a DESIGN ESTIMATE from the model, not a measurement. A qualified person")
say("must check any real installation. Elevation is the boresight's angle above the horizon.")
say()
say("## 1. Plate parts: flat size and mass (5052-H32 aluminium, 2.68 g/cm3)")
say()
say("| Part | Qty | Thickness (mm) | Flat size (mm) | Bends | Mass each (kg) |")
say("|---|---|---|---|---|---|")
m_head_side = m_world_side = 0.0
HEADSIDE = {"boxplate", "trunnion_r", "trunnion_l", "clip", "shield"}
for n, q in QTY.items():
    pi = PARTINFO[n]
    say(f"| {n} | {q if q else '0 (wall kit)'} | {pi['t']:g} | {pi['w']:.1f} x {pi['h']:.1f} | {pi['nb']} | {pi['mass']:.3f} |")
    if n in HEADSIDE:
        m_head_side += q*pi["mass"]
    else:
        m_world_side += q*pi["mass"]
m_fix = 0.45   # ESTIMATE: bolts, studs, pins, washers, nuts, braid, clips
m_sens = 0.10 + 0.10 + 0.30   # ESTIMATES: RG-9, GPS antenna, radiation shade
m_plates = m_head_side + m_world_side
say()
say(f"Plates that tilt with the head: {m_head_side:.2f} kg. Plates fixed to the pole: {m_world_side:.2f} kg.")
say(f"All plates: {m_plates:.2f} kg; fixings about {m_fix:.2f} kg (estimate); sensors and shade about {m_sens:.2f} kg (estimate).")
say(f"**Mount total, without the head: about {m_plates + m_fix + m_sens:.1f} kg** (wall kit extra: wall saddle {PARTINFO['wallsaddle']['mass']:.2f} kg, "
    f"rear clamp {PARTINFO['clamp']['mass']:.2f} kg, and a 0.5 m stub of 48.3 x 3.2 mm tube, about 1.8 kg if steel).")

# ------------------------------------------------------------------ 2. centre of mass and moments
say()
say("## 2. Weight, centre of mass, moment about the tilt pivot")
say()
HEAD_ITEMS = [   # name, kg, (X, Y, Z) head frame; positions are ESTIMATES from the block model
    ("nose (aluminium; centroid of nose.stl)", 1.9, (-0.4, 7.5, -19.5)),
    ("lenses and camera boards", 0.6, (0.0, 10.0, -17.0)),
    ("box (Hammond 1590Z233), geometric centre", 2.7, (0.0, -65.5, -25.1)),
    ("tray and electronics", 1.5, (0.0, -85.0, -25.0)),
    ("windows and fixings", 0.5, (0.0, 30.0, -17.0)),
]
m_items = sum(i[1] for i in HEAD_ITEMS)
cm = [sum(i[1]*i[2][k] for i in HEAD_ITEMS)/m_items for k in range(3)]
margin = 9.0 - m_items
say("| Item | Mass (kg) | Position X, Y, Z (mm, head frame) |")
say("|---|---|---|")
for n, m, p in HEAD_ITEMS:
    say(f"| {n} | {m} | {p[0]:.1f}, {p[1]:.1f}, {p[2]:.1f} |")
say(f"| margin to the 9 kg design weight, placed at the nose (forward: the worse case) | {margin:.1f} | -0.4, 7.5, -19.5 |")
items9 = HEAD_ITEMS + [("margin", margin, (-0.4, 7.5, -19.5))]
cm9 = [sum(i[1]*i[2][k] for i in items9)/9.0 for k in range(3)]
# head-side plates: centroid from their sample points (uniform plates)
def centroid(pts):
    return [sum(p[k] for p in pts)/len(pts) for k in range(3)]
hp_all = []
for pr in head_prisms:
    pts = pr.points(); w = abs(area(pr.poly))*pr.t/len(pts)
    hp_all += [(p, w) for p in pts]
wsum = sum(w for _, w in hp_all)
cm_hp = [sum(p[k]*w for p, w in hp_all)/wsum for k in range(3)]
m_tilt = 9.0 + m_head_side + 0.15     # + pivot-side fixings (estimate)
cm_tilt = [(9.0*cm9[k] + (m_head_side+0.15)*cm_hp[k])/m_tilt for k in range(3)]
say()
say(f"Head alone (7.2 kg of listed items): centre of mass X {cm[0]:.1f}, Y {cm[1]:.1f}, Z {cm[2]:.1f} mm.")
say(f"Head at the 9 kg design weight: Y {cm9[1]:.1f}, Z {cm9[2]:.1f} mm.")
say(f"Everything that tilts (head 9 kg + box plate, trunnions, shield, clips, fixings = {m_tilt:.2f} kg): "
    f"Y {cm_tilt[1]:.1f}, Z {cm_tilt[2]:.1f} mm.")
dy, dz = cm_tilt[1] - P["piv_y"], cm_tilt[2] - P["piv_z"]
say(f"Pivot at Y {P['piv_y']}, Z {P['piv_z']}: the tilting mass sits {dy:.1f} mm in front of it and {dz:.1f} mm above it (head frame).")
say()
say("Moment = weight x horizontal distance from the pivot = m g (dy cos e - dz sin e):")
say()
say("| Elevation | Horizontal lever (mm) | Weight moment (N m) |")
say("|---|---|---|")
Mw = {}
for e in ELEVS_SHOW:
    lever = dy*math.cos(e*DEG) - dz*math.sin(e*DEG)
    Mw[e] = m_tilt*G*lever/1000
    say(f"| {e} deg | {lever:.1f} | {Mw[e]:.2f} |")
Mw_max = max(abs(m_tilt*G*(dy*math.cos(e*DEG) - dz*math.sin(e*DEG))/1000) for e in ELEVS)

# ------------------------------------------------------------------ 3. wind
say()
say("## 3. Wind at 40 m/s")
say()
V = 40.0; RHO = 1.30; CD = 1.5
q = 0.5*RHO*V*V
A_face = (2*(P["box_w"]/2 + P["sh_gap"] + P["t_shield"]))*(280 + P["sh_gap"] + P["t_shield"]) / 1e6
A = 0.085
F = q*CD*A
say(f"- Air density {RHO} kg/m3 (cold air near 0 C; 1.225 at 15 C) *(estimate)*.")
say(f"- Dynamic pressure q = 1/2 rho V^2 = 0.5 x {RHO} x {V:.0f}^2 = **{q:.0f} Pa**.")
say(f"- Largest face: the head seen square-on with its shield, {A_face*1e6:.0f} mm2 = {A_face:.4f} m2; "
    f"rounded up to **A = {A} m2** for the bracket pieces and sensors behind it *(estimate)*.")
say(f"- Drag coefficient **Cd = {CD}** *(estimate; a flat plate square to the wind is about 1.2, a box about 1.05; 1.5 is a cautious choice)*.")
say(f"- Force F = q Cd A = {q:.0f} x {CD} x {A} = **{F:.0f} N** (about {F/G:.1f} kgf).")
# lever from pivot to the centre of the head's side silhouette
yc = (-126 + 79.4)/2; zc = (P["box_z0"] + P["box_z0"] + 280 + P["sh_gap"] + 2)/2
lev_t = math.hypot(yc - P["piv_y"], zc - P["piv_z"])
Mwind_t = F*lev_t/1000
say(f"- Moment at the tilt joint: the whole force is assumed to act square to the line from the pivot to the middle of the head's "
    f"side outline (Y {yc:.0f}, Z {zc:.0f}), lever {lev_t:.0f} mm: **{Mwind_t:.1f} N m** (cautious: real wind on the "
    "big face pushes almost through the pivot).")
Mt = Mwind_t + Mw_max
say(f"- Worst tilt-joint moment, wind plus weight at 20 deg, same direction: {Mwind_t:.1f} + {Mw_max:.1f} = **{Mt:.1f} N m**.")

# pole clamp moments: use the 38 mm pole (pole furthest forward) for levers
pf = polef38
cp_f = max(dy*math.cos(e*DEG) for e in ELEVS) + 0  # forward distance of head centre from pivot, worst
f_cp = lev_t + abs(pf) + 0.0
sad_mid = (P["clamp_u_lo"] + P["clamp_u_hi"])/2
h_cp = max((zc - P["piv_z"])*math.cos(e*DEG) + (yc - P["piv_y"])*math.sin(e*DEG) for e in ELEVS)
M_over_wind = F*(h_cp - sad_mid)/1000
cm_world_f = max(dy*math.cos(e*DEG) - dz*math.sin(e*DEG) for e in ELEVS)
m_all = m_tilt + m_world_side + m_sens + 0.25
M_over_w = m_tilt*G*abs(cm_world_f - pf)/1000
M_over = M_over_wind + M_over_w
T_az = F*f_cp/1000
say(f"- Pole clamp, overturning: wind {F:.0f} N acting up to {h_cp:.0f} mm above the pivot, {h_cp - sad_mid:.0f} mm above the "
    f"middle of the clamp: {M_over_wind:.1f} N m; plus the tilting weight {m_tilt:.1f} kg up to {abs(cm_world_f - pf):.0f} mm "
    f"in front of the pole: {M_over_w:.1f} N m. **Total {M_over:.1f} N m.**")
say(f"- Pole clamp, twisting about the pole (would turn the aim): the whole force at {f_cp:.0f} mm from the pole's axis "
    f"(pivot-to-head-centre {lev_t:.0f} mm plus pole offset {abs(pf):.0f} mm): **{T_az:.1f} N m** (cautious).")

# ------------------------------------------------------------------ 4. strength checks
say()
say("## 4. Do the lock, the joints and the clamp hold?")
say()
pin_F = Mt*1000/P["pin_r"]
A_pin = math.pi*3.0**2
tau_pin = pin_F/A_pin
pin_cap = 300.0*A_pin
bear_pin = pin_F/(6.0*P["t_main"])
say("**Index pin (the positive lock).** One 6 mm stainless clevis pin each side, at radius "
    f"{P['pin_r']} mm. Assume ONE pin takes the whole moment: F = {Mt:.1f} N m / {P['pin_r']/1000} m = **{pin_F:.0f} N**.")
say(f"- Shear in the pin: {pin_F:.0f} N / {A_pin:.1f} mm2 = {tau_pin:.1f} MPa. Shear strength of an austenitic stainless "
    f"pin taken as 300 MPa *(estimate; A2/A4 pins are typically 500-700 MPa tensile)*: capacity {pin_cap/1000:.1f} kN, "
    f"**safety factor {pin_cap/pin_F:.0f}**.")
say(f"- Bearing on the 5 mm aluminium beside the pin: {pin_F:.0f} / (6 x {P['t_main']}) = {bear_pin:.1f} MPa against about "
    f"{1.5*YIELD_AL:.0f} MPa allowed (1.5 x yield, estimate): **safety factor {1.5*YIELD_AL/bear_pin:.0f}**.")
piv_F = (m_tilt*G + F)
say(f"**Pivot bolts (M10).** Total load through the two pivots at most weight + wind = {m_tilt*G:.0f} + {F:.0f} = {piv_F:.0f} N; "
    f"if one bolt took it all, shear = {piv_F:.0f} / 78.5 mm2 = {piv_F/78.5:.1f} MPa (A4-70 shear strength about 400 MPa: "
    f"factor {400/(piv_F/78.5):.0f}); bearing in 5 mm plate {piv_F/(10*P['t_main']):.1f} MPa (factor {1.5*YIELD_AL/(piv_F/(10*P['t_main'])):.0f}).")
# friction backup
T_m10 = 25.0; T_m8 = 12.0; K = 0.2
Fp10 = T_m10/(K*0.010); Fp8 = T_m8/(K*0.008)
mu_al = 0.2
Mf = 2*(mu_al*Fp10*0.012 + mu_al*Fp8*P["slot_r"]/1000)
say(f"**Friction backup (not relied on).** Pivot bolts tightened to {T_m10:.0f} N m and the M8 clamp bolts in the slots to "
    f"{T_m8:.0f} N m give clamping forces of about {Fp10/1000:.1f} kN and {Fp8/1000:.1f} kN (torque = 0.2 x force x diameter, estimate). "
    f"With aluminium-on-aluminium friction 0.2 (estimate) the two sides resist about {Mf:.0f} N m, {Mf/Mt:.0f} times the worst "
    f"moment. This takes the play out of the pin holes; the pin is what stops creep.")
# box mounting bolts
say(f"**Box to box plate (4 x M6, PLACEHOLDER positions).** Shear per bolt (head weight + wind)/4 = "
    f"{(9*G + F)/4:.0f} N; tension from the wind's moment about the box plate (lever about 100 mm over a {P['box_hole_dz']} mm "
    f"bolt spacing) about {F*0.1/(P['box_hole_dz']/1000)/2:.0f} N per bolt. Small for M6 A4-70 (proof load about 9 kN); "
    "the strength of the box's own cast mounting lugs is NOT known.")
# cheek leg (weakest plate section)
b_leg = 70.0; t = P["t_main"]
L_leg = P["sad_u1"]*-1
M_leg = F/2*L_leg/1000
Z_leg = b_leg*t*t/6
sig_leg = M_leg*1000/Z_leg
M_in = (M_over/2)
Z_in = t*b_leg*b_leg/6
sig_in = M_in*1000/Z_in
say(f"**Weakest plate section: each cheek just above the saddle** ({b_leg:.0f} mm wide, {t} mm thick, {L_leg:.0f} mm below the pivot). "
    f"Side wind {F:.0f} N shared by two cheeks, bending them across their thickness (cautious: ignores the box plate tying "
    f"their tops together): M = {F/2:.0f} N x {L_leg/1000} m = {M_leg:.1f} N m; section modulus b t^2/6 = {Z_leg:.0f} mm3; "
    f"stress {sig_leg:.0f} MPa. In-plane (fore-aft wind and weight): {M_in:.1f} N m on t b^2/6 = {Z_in:.0f} mm3 = "
    f"{sig_in:.0f} MPa. Together {sig_leg + sig_in:.0f} MPa against yield {YIELD_AL:.0f} MPa: **safety factor "
    f"{YIELD_AL/(sig_leg + sig_in):.1f}**.")
# twist of the aim under the full side gust
E = 69000.0
Lf = 130.0
I_leg = b_leg*t**3/12
Tz = T_az
Pc = Tz*1000/(2*P["x_in"] + t)
dl = Pc*Lf**3/(12*E*I_leg)
tw = 2*dl/(2*P["x_in"] + t)/DEG
say(f"**Flex of the aim in the full gust (estimate).** The twisting moment {Tz:.1f} N m is carried as opposite sideways forces "
    f"of {Pc:.0f} N on the two cheeks, each bending over a free length of about {Lf:.0f} mm (saddle top to the wide part "
    f"round the pins): deflection P L^3 / (12 E I) = {dl:.2f} mm each, a turn of about **{tw:.2f} deg** that springs back "
    "when the gust passes. Check by pushing on a built unit with a spring balance.")
# saddle lands under clamp preload
Pb = 4000.0; ts = P["t_sad"]
a_ = P["clamp_c"]/2 - P["sad_a"]; b_ = (P["x_in"] - ts/2) - P["clamp_c"]/2; L_ = a_ + b_
M_land = Pb*a_*b_*b_/(L_*L_)
Z_land = 75*ts*ts/6
say(f"**Saddle lands under the clamp bolts.** Each M8 clamp bolt pulled to about {Pb/1000:.0f} kN (about 6 N m with anti-seize, "
    f"estimate). The land between the V and the flange is a short beam held at both ends ({a_:.0f} + {b_:.0f} mm): "
    f"M = P a b^2 / L^2 = {M_land/1000:.1f} N m over an effective width of 75 mm, {ts} mm thick: "
    f"{M_land/Z_land:.0f} MPa, **safety factor {YIELD_AL/(M_land/Z_land):.1f}**. The rear clamp's lands work the same way.")
# clamp friction
mu_p = 0.15
Ptot = 4*Pb
SN = 2*math.sqrt(2)*Ptot
for d in (38, 60):
    Ts = mu_p*SN*d/2/1000
    say(f"**Pole clamp, {d} mm pole.** Four M8 bolts at {Pb/1000:.0f} kN = {Ptot/1000:.0f} kN pressing two 90-degree Vs together; "
        f"each V turns its share into normal force 1.41 times larger, so the pole feels {SN/1000:.1f} kN. Friction 0.15 "
        f"(aluminium on galvanised steel, estimate) gives a turning resistance of {mu_p:.2f} x {SN/1000:.1f} kN x {d/2000:.3f} m "
        f"= {Ts:.0f} N m against the wind's {T_az:.1f} N m: **safety factor {Ts/T_az:.1f}**; sliding down: resistance "
        f"{mu_p*SN/1000:.1f} kN against about {(m_all*G + F)/1000:.2f} kN: factor {mu_p*SN/(m_all*G + F):.0f}.")
say(f"**Pole clamp, overturning.** {M_over:.1f} N m over clamp bolt rows {P['clamp_u_hi'] - P['clamp_u_lo']} mm apart changes "
    f"the bolt pull by {M_over*1000/(P['clamp_u_hi'] - P['clamp_u_lo'])/2:.0f} N per bolt, well under the {Pb:.0f} N preload, "
    "so the clamp does not open.")
# arm
A_s = (P["shade_d"]*P["shade_h"] + 40*(P["post_top"] - P["arm_u"]) + P["rain_d"]*P["rain_h"] + P["gps_d"]*P["gps_h"])/1e6
Fs = q*CD*A_s
M_arm = Fs*0.25
Z_arm = P["arm_h"]*P["t_arm"]**2/6
say(f"**Arm, fore-aft wind on the shade, post and sensors** ({A_s:.3f} m2, {Fs:.0f} N) about 250 mm out: {M_arm:.1f} N m on the "
    f"6 x {P['arm_h']} mm arm across its thickness ({Z_arm:.0f} mm3): {M_arm*1000/Z_arm:.0f} MPa, **factor "
    f"{YIELD_AL/(M_arm*1000/Z_arm):.1f}**.")

# ------------------------------------------------------------------ 5. pin table and accuracy
say()
say("## 5. Setting the elevation: which cheek hole takes the pin")
say()
pairs = {}
for e in ELEVS:
    for i in range(P["fl_pin_n"]):
        for j in range(P["ch_pin_n"]):
            if P["fl_pin_a0"] + P["fl_pin_pitch"]*i + e == P["ch_pin_a0"] + P["ch_pin_pitch"]*j:
                pairs.setdefault(e, []).append((i, j))
missing = [e for e in ELEVS if e not in pairs]
say(f"Every whole degree from 20 to 70 has a hole pair: {'YES' if not missing else 'NO, missing ' + str(missing)}.")
say()
say("| Elevation | Cheek hole | Trunnion hole (A = first) |")
say("|---|---|---|")
for e in ELEVS:
    say(f"| {e} | " + ", ".join(str(j+1) for i, j in pairs[e]) + " | " + ", ".join("ABCDEF"[i] for i, j in pairs[e]) + " |")
say()
say("Aiming accuracy (estimates):")
r = P["pin_r"]
say(f"- Scale: 1-degree ticks at radius {P['scale_r0']} mm are {P['scale_r0']*DEG:.2f} mm apart; readable to about a quarter "
    "of a degree by eye. The pin, not the scale, sets the angle: steps are exactly 1 degree.")
say(f"- Hole positions: laser-cut holes are typically within +/-0.1 mm (estimate). Two pivot holes and two pin holes, "
    f"combined by root-sum-square, give +/-{math.degrees(math.sqrt(4)*0.1/r):.2f} deg.")
say(f"- Play: a 6.0 mm pin in 6.2 mm holes can move {0.4/r/DEG:.2f} deg; the M10 in a 10.5 mm hole lets the pivot shift up to "
    f"0.5 mm, worth up to {0.5/r/DEG:.2f} deg more. Clamping the pivot and slot bolts takes this out; re-setting by hand repeats "
    f"to about +/-{(0.4 + 0.5)/2/r/DEG:.2f} deg. Reaming the pin holes to 6.0 mm H8 cuts the pin play to about "
    f"{0.04/r/DEG:.3f} deg.")
say("- The angle is measured from the pole. A pole leaning 1 deg fore-aft changes the true elevation by up to 1 deg; check "
    "the nose plate with a digital inclinometer when setting up (README). Die-cast and gasket tolerances between the box's "
    "rear face and the nose plate add perhaps +/-0.3 deg (estimate). GMN's software measures the real pointing from the "
    "stars every night, so these fixed offsets matter for planning, not for the data.")

# ------------------------------------------------------------------ 6. geometry checks
say()
say("## 6. Geometry checks, every whole degree from 20 to 70")
say()
CLR = 3.0
def collisions():
    worst = {}
    for e in ELEVS:
        # world points into the head frame
        for nm, pts in list(world_pts.items()) + list(pole_pts.items()):
            for p in pts:
                h = world_to_head(p, e)
                for so in head_solids:
                    if nm.startswith("cheek") and so.name.startswith("trunnion") and so.name[-1] == nm[-1]:
                        continue      # trunnion and cheek touch face to face by design
                    if so.hit(h, CLR):
                        key = (nm, so.name)
                        worst.setdefault(key, []).append(e)
        # head points into the world frame
        for nm, pts in head_pts.items():
            for p in pts:
                w = head_to_world(p, e)
                for so in world_solids + POLES:
                    if so.name.startswith("cheek") and nm.startswith("trunnion") and so.name[-1] == nm[-1]:
                        continue      # trunnion and cheek touch face to face by design
                    if so.hit(w, CLR):
                        worst.setdefault((nm, so.name), []).append(e)
    return worst
coll = collisions()
if not coll:
    say(f"**Parts hitting each other: PASS.** Nothing that tilts comes within {CLR:.0f} mm of anything fixed to the pole "
        "(cheeks, saddle, clamp, arm, post, platform, sensors, shade, a 38 or a 60 mm pole ending 10 mm above the saddle), "
        "and nothing fixed to the pole comes within 3 mm of the box, nose, box plate, trunnions, shield or the plugs under "
        "the lower wall. The trunnion and cheek on each side touch face to face by design and are not counted.")
else:
    say("**Parts hitting each other: FAIL**")
    for k, v in coll.items():
        say(f"- {k[0]} vs {k[1]} at elevations {sorted(set(v))[:6]}...")

# camera views
NOSE_CAMS = [("C1", -21.82, 11.26, (-41.5, 31.5), 45.5, 21.55), ("C2", 21.82, 11.26, (41.5, 31.5), 45.5, 21.55),
             ("C3", -21.82, -11.26, (-41.5, -31.5), 45.5, 21.55), ("C4", 21.82, -11.26, (41.5, -31.5), 45.5, 21.55),
             ("C5", 0.0, 0.0, (0.0, -86.0), 51.6, 24.95)]
AH = math.degrees(math.atan(3.84/8.5)); AV = math.degrees(math.atan(2.16/8.5))
MARG = 3.0
def cam_frame(tr, ti, c, dist):
    ax = [math.sin(tr*DEG)*math.cos(ti*DEG), math.cos(tr*DEG)*math.cos(ti*DEG), math.sin(ti*DEG)]
    hh = [math.cos(tr*DEG), -math.sin(tr*DEG), 0.0]
    vv = [hh[1]*ax[2]-hh[2]*ax[1], hh[2]*ax[0]-hh[0]*ax[2], hh[0]*ax[1]-hh[1]*ax[0]]
    o = [c[0] + dist*ax[0], dist*ax[1], c[1] + dist*ax[2]]
    return ax, hh, vv, o
def view_excess(p, cam):
    """Degrees by which point p (head frame) lies OUTSIDE the nominal view; negative = inside.
    The view is a rectangle of half-angles AH x AV leaving the whole window aperture (radius r)."""
    _, tr, ti, c, dist, r = cam
    ax, hh, vv, o = cam_frame(tr, ti, c, dist)
    d = [p[i]-o[i] for i in range(3)]
    a = sum(d[i]*ax[i] for i in range(3)); h = sum(d[i]*hh[i] for i in range(3)); v = sum(d[i]*vv[i] for i in range(3))
    if a <= 0:
        return 90.0 + math.degrees(math.atan2(-a, max(1e-9, math.hypot(h, v))))   # behind the window
    eh = math.degrees(math.atan2(max(0.0, abs(h) - r), a)) - AH
    ev = math.degrees(math.atan2(max(0.0, abs(v) - r), a)) - AV
    return max(eh, ev)
def cone_angle(p, apex, axis=(0, 1, 0)):
    d = [p[i]-apex[i] for i in range(3)]
    n = math.sqrt(sum(x*x for x in d))
    return math.degrees(math.acos(max(-1, min(1, sum(d[i]*axis[i] for i in range(3))/n))))

all_ours_head = {nm: pts for nm, pts in head_pts.items()}
cam_min = {c[0]: (999, None, None) for c in NOSE_CAMS}
cloud_min = (999, None, None); f1_min = (999, None, None); l1_min = (999, None, None)
S1 = (0.0, 0.0, 20.0); F1 = (0.0, 0.0, 58.0); L1 = (0.0, 0.0, 0.0)
for e in ELEVS:
    groups = list(all_ours_head.items()) + [(nm, [world_to_head(p, e) for p in pts]) for nm, pts in
                                             list(world_pts.items()) + list(pole_pts.items())]
    for nm, pts in groups:
        for p in pts:
            for cam in NOSE_CAMS:
                x = view_excess(p, cam)
                if x < cam_min[cam[0]][0]:
                    cam_min[cam[0]] = (x, nm, e)
            a = cone_angle(p, S1)
            if a < cloud_min[0]: cloud_min = (a, nm, e)
            a = cone_angle(p, F1)
            if a < f1_min[0]: f1_min = (a, nm, e)
            a = cone_angle(p, L1)
            if a < l1_min[0]: l1_min = (a, nm, e)
say()
say(f"**Camera views.** Each camera's view is taken as the full picture rectangle (half-angles {AH:.1f} x {AV:.1f} deg for "
    f"the 8.5 mm lens on the IMX678) leaving every point of its window opening, the safe, wider reading. A part must be at "
    f"least {MARG:.0f} deg outside it. Includes the pole (38 and 60 mm), sensors and shade.")
say()
say("| Camera | Nearest of our parts | At elevation | Degrees outside the view | Result |")
say("|---|---|---|---|---|")
for c in NOSE_CAMS:
    x, nm, e = cam_min[c[0]]
    say(f"| {c[0]} | {nm} | {e} | {x:.1f} | {'PASS' if x >= MARG else 'FAIL'} |")
say()
say(f"**Cloud sensor S1** (port at X 0, Z 20 on the nose plate, looking along the boresight). Conservative 90-degree "
    f"full cone (45 deg half-angle); the part chosen in head-electronics.md 7.1, MLX90614ESF-BCC, has a 35-degree field. "
    f"Nearest of our parts is {cloud_min[0]:.1f} deg from its axis ({cloud_min[1]}, at {cloud_min[2]} deg): "
    f"**{'PASS' if cloud_min[0] >= 45 + MARG else 'FAIL'}** (needs more than {45 + MARG:.0f}).")
say(f"**F1 and L1 ports** (fields of view not fixed): nearest of our parts is {f1_min[0]:.1f} deg (F1) and {l1_min[0]:.1f} deg "
    f"(L1) from their axes. Anything over 90 deg is behind the nose plate's own face, where no port can see.")

# rain sensor: nothing above
RAIN_CONE = 30.0
rtop = [rain_pos[0], rain_pos[1], rain_pos[2] + P["rain_h"]]
rmin = (999, None, None)
gps_top = [gps_pos[0], gps_pos[1], gps_pos[2] + P["gps_h"]]
gbins = {}
head_objs_pts = {"box": BOX.points(), "nose (bounding box)": NOSE.points()}
for e in ELEVS:
    groups = [(nm, [head_to_world(p, e) for p in pts]) for nm, pts in list(head_pts.items()) + list(head_objs_pts.items())]
    groups += [(nm, pts) for nm, pts in world_pts.items() if not nm.startswith("rain")]
    for nm, pts in groups:
        for p in pts:
            d = [p[i]-rtop[i] for i in range(3)]
            if d[2] > 0:
                a = math.degrees(math.atan2(math.hypot(d[0], d[1]), d[2]))
                if a < rmin[0]:
                    rmin = (a, nm, e)
            if not nm.startswith("GPS"):
                d = [p[i]-gps_top[i] for i in range(3)]
                if d[2] > 0:
                    el = math.degrees(math.atan2(d[2], math.hypot(d[0], d[1])))
                    az = int((math.degrees(math.atan2(d[0], d[1])) % 360)//10)
                    if el > gbins.get(az, (0, None))[0]:
                        gbins[az] = (el, nm)
say()
say(f"**Rain sensor.** Nothing of ours, of the box or of the nose may be within {RAIN_CONE:.0f} deg of straight up from the top of "
    f"the rain sensor's envelope at any elevation (own criterion; Hydreon asks only for a clear view of the sky away from "
    f"overhangs). Nearest: {rmin[1]} at {rmin[0]:.1f} deg from vertical (elevation {rmin[2]}): "
    f"**{'PASS' if rmin[0] >= RAIN_CONE else 'FAIL'}**. Drips: the nearest edge that sheds water (the shield's side, x = "
    f"{P['box_w']/2 + P['sh_gap'] + P['t_shield']:.0f} mm) is {rain_pos[0] - P['rain_d']/2 - (P['box_w']/2 + P['sh_gap'] + P['t_shield']):.0f} mm "
    "to the side of the sensor, and nothing is above it.")
worst_g = max(gbins.items(), key=lambda kv: kv[1][0]) if gbins else (None, (0, None))
blocked = sum(1 for az, (el, nm) in gbins.items() if el > 10)
# fraction of the sky above 10 deg that is hidden, by 10-degree azimuth slices
sky = 0.0; hid = 0.0
for az in range(36):
    el = gbins.get(az, (0, None))[0]
    tot = (1 - math.sin(10*DEG)); sky += tot
    if el > 10:
        hid += (math.sin(el*DEG) - math.sin(10*DEG))
say(f"**GPS antenna.** Highest obstruction seen from the top of the antenna, over all elevations: {worst_g[1][0]:.0f} deg above "
    f"its horizon ({worst_g[1][1]}), in the direction {worst_g[0]*10}-{worst_g[0]*10 + 10} deg (0 = forward along the aim, 90 = "
    f"toward the arm's side). Directions with anything above 10 deg: {blocked} of 36 slices of 10 deg. Share of the sky above "
    f"10 deg that is hidden in the worst case: about {100*hid/sky:.0f} %.")

# lid-and-nose assembly forwards
blk = []
for e in ELEVS:
    groups = list(head_pts.items()) + [(nm, [world_to_head(p, e) for p in pts]) for nm, pts in world_pts.items()]
    for nm, pts in groups:
        for p in pts:
            if p[1] > -32 and -117 < p[0] < 117 and P["box_z0"] - 2 < p[2] < P["box_z0"] + 282:
                blk.append((nm, e))
                break
say()
say(f"**Lid and nose off forwards.** No part of the mount is in front of the lid joint (Y > -32 mm) inside the lid's outline "
    f"plus 2 mm, at any elevation: **{'PASS' if not blk else 'FAIL ' + str(sorted(set(blk))[:5])}**. The box plate, trunnions "
    "and shield are all fixed to the base or to the bracket, so the lid's four screws are the only thing holding the working "
    "assembly; the pin, pivot and clamp bolts are not touched.")

# ------------------------------------------------------------------ 7. wall mounting: which aim directions clear the wall
say()
say("## 7. On a wall: which aim directions clear it")
stub_f = 0.0
D_wall = P["wall_flange"] + P["t_sad"]/2 - (P["sad_a"] - (48.3/2 + P["t_sad"]/2)*math.sqrt(2))   # wall face to stub axis
# plan-view outline of everything that turns with the aim, relative to the pole axis (48.3 mm stub)
plan = []
pf48 = EXTRA["POLEF"][2] if abs(P["pole_d"] - 48.3) < 0.01 else polef38
for e in (20, 40, 55, 70):
    for nm, pts in list(head_pts.items()) + list(head_objs_pts.items()):
        plan += [(q[0], q[1] - pf48) for q in (head_to_world(p, e) for p in pts[::3])]
for nm, pts in world_pts.items():
    plan += [(p[0], p[1] - pf48) for p in pts[::3]]
ok = []
for g in range(0, 360, 5):
    # wall behind the stub: the outward normal of the wall is at angle 0; the aim is turned g degrees from it
    c, s = math.cos(g*DEG), math.sin(g*DEG)
    worst = max(-(x*s + y*c) for x, y in plan)   # how far toward the wall (negative outward direction)
    ok.append((g, worst))
def ranges(gs):
    gs = sorted(gs); out_r = []
    for g in gs:
        if out_r and g == out_r[-1][1] + 5:
            out_r[-1][1] = g
        else:
            out_r.append([g, g])
    # join across 360/0
    if len(out_r) > 1 and out_r[0][0] == 0 and out_r[-1][1] == 355:
        out_r[0][0] = out_r[-1][0] - 360; out_r.pop()
    return out_r
good = [g for g, w in ok if w < D_wall - 15]
say()
say(f"The wall saddle holds a 48.3 mm stub of tube with its axis {D_wall:.0f} mm from the wall face. Turning the aim "
    "away from straight out from the wall (0 deg; positive = turned away from the side the sensor arm is on, so the arm swings outward), everything that turns "
    "stays at least 15 mm off the wall for: " + "; ".join(f"{a} to {b} deg" for a, b in ranges(good)) + ".")
say("Furthest reach toward the wall at a few turns (mm from the stub axis, wall at " + f"{D_wall:.0f}" + "): " +
    ", ".join(f"{g} deg: {w:.0f}" for g, w in ok if g % 45 == 0) + ".")
say("The sensor arm (about 400 mm to one side) is what limits the range; fitting it to the other cheek mirrors the range.")

# ------------------------------------------------------------------ write
open(os.path.join(HERE, "check-results.md"), "w").write("\n".join(out) + "\n")

# ------------------------------------------------------------------ parts list
rows = [["Item", "Kind", "Material / grade", "Thickness or size", "Flat size (mm)", "Qty", "Mass each (kg)", "Notes"]]
DESC = {
    "boxplate": "Box plate: bolts to the box base's mounting holes; carries trunnions, shield clips, bonding and cable tab. Flat. Self-clinching studs pressed in by the cutting service (see fixings).",
    "trunnion_r": "Trunnion, right: one 90 deg bend; pivot, 6 index holes, clamp hole, engraved elevation scale on the face outside the bend.",
    "trunnion_l": "Trunnion, left: mirror image of the right one (use its own file).",
    "cheek_r": "Cheek, right: flat; pivot, 12 numbered index holes, curved clamp slot, pointer notch, saddle and arm holes.",
    "cheek_l": "Cheek, left: mirror image of the right one (use its own file).",
    "saddle": "Pole saddle: 90 deg V for the pole, flat lands for the clamp bolts, flanges to the cheeks. 6 bends.",
    "clamp": "Rear clamp: V plate that closes on the back of the pole. 6 bends.",
    "wallsaddle": "Wall saddle (wall kit only): same V and lands, 230 mm stand-off flanges and feet with four wall fixings.",
    "clip": "Shield clip: one 90 deg bend.",
    "shield": "Sun shield: top and two sides, two 90 deg bends; white powder-coat on the OUTSIDE only (keep the inside bare).",
    "arm": "Sensor arm: one 90 deg bend (root tab bolts to the right cheek).",
    "post": "Sensor post: angle, one 90 deg bend.",
    "platform": "Sensor platform: one 90 deg bend; GPS hole and the 19 mm tongue the rain sensor's arm clamps over.",
}
for n, q in QTY.items():
    pi = PARTINFO[n]
    rows.append([n, "laser cut and bent plate", "aluminium 5052-H32", f"{pi['t']:g} mm, inside bend radius {pi['R']:g} mm" if pi['nb'] else f"{pi['t']:g} mm, no bends",
                 f"{pi['w']:.0f} x {pi['h']:.0f}", str(q) if q else "1 (wall kit)", f"{pi['mass']:.3f}", DESC[n]])
FIX = [
    ["Box mounting screws", "fixing", "stainless A4-70", "M6 x 20 (PLACEHOLDER size and length)", "", "4", "", "Through the box base's own mounting holes into the box plate; nyloc nut + 2 washers each"],
    ["Flush-head self-clinching studs", "fixing", "stainless (e.g. PEM FHS type, confirm grade for aluminium with the cutting service)", "M6 x 20", "", "8", "", "Pressed into the box plate for the trunnions (nuts behind); flush on the face against the box"],
    ["Flush-head self-clinching studs", "fixing", "stainless", "M5 x 12", "", "6", "", "In the box plate, for the shield clips"],
    ["Nyloc nuts + washers for the studs", "fixing", "stainless A4", "M6 and M5", "", "8 + 6", "", ""],
    ["Pivot bolts", "fixing", "stainless A4-70 hex bolt", "M10 x 30", "", "2", "", "Nyloc nut, 2 washers each; tighten 25 N m (estimate)"],
    ["Slot clamp bolts", "fixing", "stainless A4-70", "M8 x 25", "", "2", "", "Large (penny) washer under the head over the slot; nyloc; 12 N m (estimate)"],
    ["Index pins", "fixing", "stainless clevis pin with head (ISO 2341-B)", "6 x 20 mm", "", "2", "", "With split pins (ISO 1234, 1.6 x 12, stainless) and a short tether chain each"],
    ["Saddle to cheek bolts", "fixing", "stainless A4-70", "M8 x 25", "", "4", "", "Nyloc + 2 washers"],
    ["Pole clamp bolts", "fixing", "stainless A4-70", "M8 x 100 (full thread)", "", "4", "", "Nyloc + 2 washers; anti-seize on the threads; about 6 N m (estimate)"],
    ["Arm to cheek", "fixing", "stainless A4-70", "M6 x 20", "", "3", "", "Nyloc + washers"],
    ["Post to arm", "fixing", "stainless A4-70", "M6 x 16", "", "4", "", "Nyloc + washers"],
    ["Platform to post", "fixing", "stainless A4-70", "M5 x 12", "", "2", "", "Nyloc + washers"],
    ["Shield to clips", "fixing", "stainless A4 button head", "M5 x 10", "", "12", "", "Nyloc + washers"],
    ["Rain sensor to tongue", "fixing", "stainless", "1/4 inch or M6 x 25 (to suit the RG-9's 1/4 inch holes)", "", "2", "", ""],
    ["P-clips, rubber lined", "fixing", "stainless", "for 8-12 mm cable", "", "8", "", "Cable route; M5 screws"],
    ["Bonding braid", "electrical", "tinned copper braid 16 mm2 with tinned lugs", "0.4 m and 0.5 m", "", "2", "", "Box stud to box plate tab; box plate tab to cheek (crosses the tilt joint with slack)"],
    ["Bonding braid to pole", "electrical", "tinned copper 16 mm2", "0.5 m", "", "1", "", "Cheek to the pole earth clamp"],
    ["Serrated (toothed) washers", "electrical", "stainless", "M6", "", "6", "", "At every bonding joint, on bare metal; anti-oxidant paste"],
    ["Pole earth clamp", "bought", "listed earth clamp for 38-60 mm pipe", "", "", "1", "", "not chosen; to the electrician's choice"],
    ["Air-sensor shade", "bought", "multi-plate radiation shield", "about 130 x 200 mm (PLACEHOLDER envelope)", "", "1", "0.3 (estimate)",
     "Found: R. M. Young 41003 ($164, takes sensors up to 26 mm), Davis 7714 ($145), Campbell RAD10 (no price), or the open 3D-PAWS printed design. Not chosen; its bracket decides the two holes in the arm."],
    ["Rain sensor", "bought (already in the electronics plan)", "Hydreon RG-9", "about 75 x 70 mm (ESTIMATE)", "", "1", "0.1 (estimate)", "Its own arm clamps over a 19 mm strap with two 1/4 inch holes (maker's manual, via search)"],
    ["GPS antenna", "bought (already in the electronics plan)", "screw-mount puck antenna (magnetic ones will not hold on aluminium)", "about 65 x 22 mm (ESTIMATE)", "", "1", "0.1 (estimate)", "12.7 mm hole in the platform is a PLACEHOLDER for its thread"],
    ["Pole clamp kits, U-bolts", "bought", "", "", "", "0", "", "Not used: the two laser-cut V plates and four bolts fit 38-60 mm poles; U-bolts sized for 60 mm cannot grip 38 mm"],
    ["Wall kit: stub tube", "bought", "steel tube 48.3 x 3.2 mm (galvanised) or stainless", "500 mm long", "", "1 (wall kit)", "1.8 (steel)", "Wall kit only"],
    ["Wall kit: wall anchors", "bought", "to suit the wall", "M8", "", "4 (wall kit)", "", "not chosen"],
    ["Wall kit: clamp bolts", "fixing", "stainless A4-70", "M8 x 100", "", "4 (wall kit)", "", "plus a second rear clamp plate"],
]
rows += FIX
import csv
with open(os.path.join(HERE, "parts.csv"), "w", newline="") as fh:
    csv.writer(fh).writerows(rows)
print("wrote check-results.md and parts.csv")
