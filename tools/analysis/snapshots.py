#!/usr/bin/env python3
"""A66: find player-state and camera offsets in revived-probe 0.0.2 snapshots (snapshots.bin).

Reads the probe's records (ped 0x800 bytes, dominant and gameplay camera directors 0x600 bytes each, every
250 ms) and reports candidates:
- ped velocity: 3 consecutive f32 that track d(position)/dt (from the probe's own position read);
- ped heading: f32 pairs on the unit circle, or angles, that follow the walking direction;
- camera position: f32 triples near the player position, in each director;
- camera rotation: three unit, mutually orthogonal f32 rows (stride 12 or 16), and which of them turn with the mouse.

The snapshots are raw game memory and stay on the tester's PC; this script prints offsets and numbers only, which is
what goes into docs/findings/ and docs/game-facts.md.

Usage: snapshots.py snapshots.bin [--json out.json]
"""
import json
import math
import struct
import sys

MAGIC = 0x52504E53
HEADER = struct.Struct("<IId3Q3d")
PED_BYTES, DIR_BYTES = 0x800, 0x600
RECORD = HEADER.size + PED_BYTES + 2 * DIR_BYTES


def load(path):
    data = open(path, "rb").read()
    recs = []
    for off in range(0, len(data) - RECORD + 1, RECORD):
        magic, seq, ms, ped, dom, gp, x, y, z = HEADER.unpack_from(data, off)
        if magic != MAGIC:
            raise SystemExit(f"bad magic at {off:#x}")
        body = off + HEADER.size
        recs.append({
            "seq": seq, "ms": ms, "ped": ped, "dom": dom, "gp": gp, "pos": (x, y, z),
            "ped_b": data[body:body + PED_BYTES],
            "dom_b": data[body + PED_BYTES:body + PED_BYTES + DIR_BYTES],
            "gp_b": data[body + PED_BYTES + DIR_BYTES:body + PED_BYTES + 2 * DIR_BYTES],
        })
    return recs


def f32(b, o):
    v = struct.unpack_from("<f", b, o)[0]
    return v if math.isfinite(v) else float("nan")


def corr(a, b):
    n = len(a)
    if n < 3:
        return 0.0
    ma, mb = sum(a) / n, sum(b) / n
    va = sum((x - ma) ** 2 for x in a)
    vb = sum((y - mb) ** 2 for y in b)
    if va < 1e-12 or vb < 1e-12:
        return 0.0
    return sum((x - ma) * (y - mb) for x, y in zip(a, b)) / math.sqrt(va * vb)


def velocities(recs):
    """Central-difference velocity of the probe's position, per record (m/s)."""
    out = [None] * len(recs)
    for i in range(1, len(recs) - 1):
        dt = (recs[i + 1]["ms"] - recs[i - 1]["ms"]) / 1000.0
        if dt <= 0:
            continue
        p0, p1 = recs[i - 1]["pos"], recs[i + 1]["pos"]
        out[i] = tuple((p1[k] - p0[k]) / dt for k in range(3))
    return out


def find_velocity(recs, vel):
    idx = [i for i, v in enumerate(vel) if v is not None]
    if len(idx) < 8:
        return []
    found = []
    for o in range(0, PED_BYTES - 12 + 1, 4):
        cs, scales = [], []
        for k in range(3):
            a = [f32(recs[i]["ped_b"], o + 4 * k) for i in idx]
            b = [vel[i][k] for i in idx]
            if any(math.isnan(x) for x in a):
                cs = []
                break
            cs.append(corr(a, b))
            sb = sum(abs(x) for x in b)
            scales.append(sum(abs(x) for x in a) / sb if sb > 1e-6 else 0)
        if cs and min(cs[0], cs[1]) > 0.8:
            found.append({"offset": hex(o), "corr_xyz": [round(c, 3) for c in cs], "scale_xyz": [round(s, 3) for s in scales]})
    return sorted(found, key=lambda f: -min(f["corr_xyz"][:2]))[:10]


def walking_heading(vel):
    """atan2 of the horizontal velocity where the player moves faster than 1 m/s."""
    out = [None] * len(vel)
    for i, v in enumerate(vel):
        if v and math.hypot(v[0], v[1]) > 1.0:
            out[i] = math.atan2(v[1], v[0])
    return out


def angle_diff(a, b):
    d = (a - b + math.pi) % (2 * math.pi) - math.pi
    return abs(d)


def find_heading(recs, vel):
    want = walking_heading(vel)
    idx = [i for i, h in enumerate(want) if h is not None]
    if len(idx) < 4:
        return {"note": "not enough walking samples", "pairs": [], "angles": []}
    pairs, angles = [], []
    for o in range(0, PED_BYTES - 8 + 1, 4):
        # (cos, sin)-like pairs: unit length on every record.
        a = [(f32(r["ped_b"], o), f32(r["ped_b"], o + 4)) for r in recs]
        if all(not math.isnan(x) and not math.isnan(y) and abs(math.hypot(x, y) - 1) < 0.02 for x, y in a):
            for name, f in (("atan2(b,a)", lambda x, y: math.atan2(y, x)), ("atan2(-a,b)", lambda x, y: math.atan2(-x, y)),
                            ("atan2(a,b)", lambda x, y: math.atan2(x, y)), ("atan2(-b,a)", lambda x, y: math.atan2(-y, x))):
                err = sum(angle_diff(f(*a[i]), want[i]) for i in idx) / len(idx)
                if err < 0.35:
                    pairs.append({"offset": hex(o), "as": name, "mean_err_deg": round(math.degrees(err), 1)})
        # Plain angles (radians), heading or heading - pi/2.
        v = [f32(r["ped_b"], o) for r in recs]
        if all(not math.isnan(x) and abs(x) <= 2 * math.pi + 0.1 for x in v) and max(v) - min(v) > 0.3:
            for shift in (0, math.pi / 2, -math.pi / 2, math.pi):
                err = sum(angle_diff(v[i] + shift, want[i]) for i in idx) / len(idx)
                if err < 0.35:
                    angles.append({"offset": hex(o), "plus_rad": round(shift, 3), "mean_err_deg": round(math.degrees(err), 1)})
    return {"pairs": sorted(pairs, key=lambda p: p["mean_err_deg"])[:10], "angles": sorted(angles, key=lambda p: p["mean_err_deg"])[:10]}


def find_camera(recs, key):
    """Position triples near the player, and orthonormal row sets, in one director's bytes."""
    pos_hits, rot_hits = [], []
    n = len(recs)
    if n == 0 or all(r[key[:-2]] == 0 for r in recs):
        return {"note": f"{key}: no director", "positions": [], "rotations": []}
    for o in range(0, DIR_BYTES - 12 + 1, 4):
        d = []
        for r in recs:
            p = r["pos"]
            t = [f32(r[key], o + 4 * k) for k in range(3)]
            if any(math.isnan(x) for x in t):
                d = None
                break
            d.append(math.dist(t, p))
        if d and max(d) < 25 and sum(d) / n < 12:
            pos_hits.append({"offset": hex(o), "mean_dist_m": round(sum(d) / n, 2), "max_dist_m": round(max(d), 2)})
    for stride in (12, 16):
        for o in range(0, DIR_BYTES - 2 * stride - 12 + 1, 4):
            ok = True
            spin = 0.0
            first = None
            for r in recs:
                rows = [[f32(r[key], o + stride * j + 4 * k) for k in range(3)] for j in range(3)]
                if any(math.isnan(x) for row in rows for x in row):
                    ok = False
                    break
                lens = [math.sqrt(sum(x * x for x in row)) for row in rows]
                dots = [sum(rows[a][k] * rows[b][k] for k in range(3)) for a, b in ((0, 1), (0, 2), (1, 2))]
                if any(abs(l - 1) > 0.02 for l in lens) or any(abs(dp) > 0.02 for dp in dots):
                    ok = False
                    break
                if first is None:
                    first = rows
                spin = max(spin, max(math.acos(max(-1, min(1, sum(rows[j][k] * first[j][k] for k in range(3))))) for j in range(3)))
            if ok and first is not None:
                rot_hits.append({"offset": hex(o), "stride": stride, "max_turn_deg": round(math.degrees(spin), 1)})
    return {"positions": pos_hits[:12], "rotations": sorted(rot_hits, key=lambda h: -h["max_turn_deg"])[:12]}


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    recs = load(sys.argv[1])
    recs = [r for r in recs if r["ped"]]
    if not recs:
        raise SystemExit("no records with a player ped")
    vel = velocities(recs)
    speeds = [math.hypot(v[0], v[1]) for v in vel if v]
    report = {
        "records": len(recs),
        "seconds": round((recs[-1]["ms"] - recs[0]["ms"]) / 1000, 1),
        "ped_changes": len({r["ped"] for r in recs}),
        "max_speed_mps": round(max(speeds), 2) if speeds else 0,
        "walking_samples": sum(1 for s in speeds if s > 1.0),
        "velocity": find_velocity(recs, vel),
        "heading": find_heading(recs, vel),
        "camera_dominant": find_camera(recs, "dom_b"),
        "camera_gameplay": find_camera(recs, "gp_b"),
        "dominant_is_gameplay": sum(1 for r in recs if r["dom"] == r["gp"]) / len(recs),
    }
    text = json.dumps(report, indent=1)
    if "--json" in sys.argv:
        open(sys.argv[sys.argv.index("--json") + 1], "w").write(text)
    print(text)


if __name__ == "__main__":
    main()
