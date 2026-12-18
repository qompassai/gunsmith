#!/usr/bin/env python3
"""Secondary motion: analytic spring chains for hair / cloth joints.

Method (deterministic, no learned components, no live simulation in
any renderer — the output is frozen curve data), following the
VRMC_springBone parameter discipline (stiffness / drag / gravity /
colliders):

  For every chain of non-body joints in the rig (Hair_*, Cloth_*):
  each joint's CARRIED pose is its rigid-follow pose (where it would
  sit if the chain rigidly followed the animated body). Each joint
  beyond the root is a point mass on a rigid link from its parent:
  per frame (fixed substeps) it is Verlet-integrated with damping
  and gravity, pulled by a spring toward its carried position, its
  deflection from the carried direction clamped per class, then
  projected back onto the link-length sphere around its parent's
  simulated position. The root joint's position is parent-determined;
  its rotation lags through the second joint's simulated position.

  Joint world rotations are swing-only constructions: the shortest
  arc taking the rest bone direction to the simulated bone
  direction, applied to the rest world rotation (rest twist is
  re-anchored every frame, so twist cannot accumulate).

  Skirt chains additionally get a capsule push-out against the two
  leg capsules (UpLeg->Leg, Leg->Foot of the animated body) — what
  stops the dress reading as a rigid cone when the legs move through
  its rest volume. Penetration is counted before (carried) and after
  (simulated) for the record.

Clip locals are recovered with the same dA algebra the bake uses:
  L_j = A_par^T @ dA_par^T @ W_j ,  W_j = dA_j @ A_j.
Everything is float64 numpy, fixed-step, seedless: twin runs are
byte-identical by construction.
"""
import numpy as np

# gravity participation per chain class (fraction of 9.81 m/s^2);
# method constants, named here and cited in the record.
GRAVITY = {"hair": 0.25, "braid": 0.45, "skirt": 0.55,
           "hood": 0.30, "sash": 0.50, "other": 0.35}
G = np.array([0.0, -9.81, 0.0])


def quat_to_mat(q):
    x, y, z, w = q
    n = np.sqrt(x * x + y * y + z * z + w * w)
    x, y, z, w = x / n, y / n, z / n, w / n
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def mat_to_quat(R):
    t = np.trace(R)
    if t > 0:
        s = np.sqrt(t + 1.0) * 2
        w = 0.25 * s
        x = (R[2, 1] - R[1, 2]) / s
        y = (R[0, 2] - R[2, 0]) / s
        z = (R[1, 0] - R[0, 1]) / s
    elif R[0, 0] > R[1, 1] and R[0, 0] > R[2, 2]:
        s = np.sqrt(1.0 + R[0, 0] - R[1, 1] - R[2, 2]) * 2
        w = (R[2, 1] - R[1, 2]) / s
        x = 0.25 * s
        y = (R[0, 1] + R[1, 0]) / s
        z = (R[0, 2] + R[2, 0]) / s
    elif R[1, 1] > R[2, 2]:
        s = np.sqrt(1.0 + R[1, 1] - R[0, 0] - R[2, 2]) * 2
        w = (R[0, 2] - R[2, 0]) / s
        x = (R[0, 1] + R[1, 0]) / s
        y = 0.25 * s
        z = (R[1, 2] + R[2, 1]) / s
    else:
        s = np.sqrt(1.0 + R[2, 2] - R[0, 0] - R[1, 1]) * 2
        w = (R[1, 0] - R[0, 1]) / s
        x = (R[0, 2] + R[2, 0]) / s
        y = (R[1, 2] + R[2, 1]) / s
        z = 0.25 * s
    q = np.array([x, y, z, w])
    return q / np.linalg.norm(q)


def swing_quat(a, b):
    """Shortest-arc rotation taking unit vector a to unit vector b,
    returned as a rotation matrix."""
    a = a / np.linalg.norm(a)
    b = b / np.linalg.norm(b)
    d = float(np.clip(np.dot(a, b), -1.0, 1.0))
    if d > 1 - 1e-12:
        return np.eye(3)
    if d < -1 + 1e-12:
        axis = np.cross(a, [1.0, 0.0, 0.0])
        if np.linalg.norm(axis) < 1e-6:
            axis = np.cross(a, [0.0, 0.0, 1.0])
        axis /= np.linalg.norm(axis)
        return quat_to_mat(np.array([axis[0], axis[1], axis[2], 0.0]))
    axis = np.cross(a, b)
    s = np.sqrt((1 + d) * 2)
    q = np.array([axis[0] / s, axis[1] / s, axis[2] / s, 0.5 * s])
    return quat_to_mat(q)


def partial_swing(a, b, t):
    """Fraction t of the shortest-arc rotation from a to b (matrix)."""
    a = a / np.linalg.norm(a)
    b = b / np.linalg.norm(b)
    d = float(np.clip(np.dot(a, b), -1.0, 1.0))
    if d > 1 - 1e-12:
        return np.eye(3)
    axis = np.cross(a, b)
    sn = np.linalg.norm(axis)
    if sn < 1e-12:
        return np.eye(3)
    axis /= sn
    ang = np.arccos(d) * t
    q = np.array([axis[0] * np.sin(ang / 2), axis[1] * np.sin(ang / 2),
                  axis[2] * np.sin(ang / 2), np.cos(ang / 2)])
    return quat_to_mat(q)


def chain_class(name):
    if name.startswith("Hair_"):
        return "braid" if "Braid" in name else "hair"
    if name.startswith("Cloth_Skirt"):
        return "skirt"
    if name.startswith("Cloth_Hood"):
        return "hood"
    if name.startswith("Cloth_Sash"):
        return "sash"
    return "other"


def discover_chains(hier_list, body_joints):
    parent = {h["name"]: h["parent"] for h in hier_list}
    chains = []
    for h in hier_list:
        n = h["name"]
        if n in body_joints:
            continue
        p = parent[n]
        if p is None or p in body_joints:
            chain = [n]
            cur = n
            while True:
                kids = [x for x in parent if parent[x] == cur
                        and x not in body_joints]
                if len(kids) != 1:
                    break
                chain.append(kids[0])
                cur = kids[0]
            chains.append(chain)
    return chains


def _depth(n, hier):
    d = 0
    while hier[n] is not None:
        n = hier[n]
        d += 1
    return d


def solve(solved, trans, rig, cfg_sec, body_order, driven_all):
    """solved: dict joint -> (N,4) clip-local quats (body, from the
    retarget solver); trans: (N,3) hips translation; rig: extended
    rig dict; cfg_sec: char config 'secondary' table; body_order:
    body joints whose world positions are needed (chain-root parents
    + leg joints); driven_all: joints that have clip locals.
    Returns (channels, stats)."""
    hier = {h["name"]: h["parent"] for h in rig["hierarchy"]}
    rest = rig["rest"]
    A = {n: quat_to_mat(np.array(d["quat_xyzw"], dtype=np.float64))
         for n, d in rest.items()}
    P = {n: np.array(d["pos"], dtype=np.float64)
         for n, d in rest.items()}
    N = len(trans)
    rate = 30.0
    sub = int(cfg_sec.get("substeps", 4))
    dt = 1.0 / (rate * sub)

    # ---- body world deltas and rotations (bake algebra); only
    # joints the solver actually solved carry clip locals here —
    # driven_all is the (larger) chain-discovery exclusion set.
    order = sorted(solved.keys(), key=lambda n: _depth(n, hier))
    dA = {}
    W = {}
    for n in order:
        par = hier[n]
        loc = solved[n]
        arr = np.empty((N, 3, 3))
        for f in range(N):
            L = quat_to_mat(loc[f])
            if par is None:
                d = L @ A[n].T
            else:
                d = dA[par][f] @ A[par] @ L @ A[n].T
            arr[f] = d
        dA[n] = arr
        W[n] = np.array([arr[f] @ A[n] for f in range(N)])

    def world_pos(jname, f):
        par = hier[jname]
        if par is None:
            return P[jname].copy()
        pp = world_pos(par, f)
        off = A[par].T @ (P[jname] - P[par])
        return pp + W[par][f] @ off

    body_pos = {}
    for n in body_order:
        body_pos[n] = np.array([world_pos(n, f) for f in range(N)])
    shift = trans - P["mixamorig:Hips"][None, :]
    for n in body_order:
        if n != "mixamorig:Hips":
            body_pos[n] = body_pos[n] + shift
    body_pos["mixamorig:Hips"] = trans.copy()

    leg_segs = []
    for s in ("Left", "Right"):
        leg_segs.append((f"mixamorig:{s}UpLeg", f"mixamorig:{s}Leg"))
        leg_segs.append((f"mixamorig:{s}Leg", f"mixamorig:{s}Foot"))
    leg_caps = [(body_pos[a], body_pos[b]) for a, b in leg_segs]
    r_leg = float(cfg_sec.get("leg_capsule_radius_m", 0.085))
    clearance = float(cfg_sec.get("skirt_clearance_m", 0.02))

    def seg_dist(p, a, b):
        ab = b - a
        t = np.clip(np.dot(p - a, ab) / max(np.dot(ab, ab), 1e-12),
                    0.0, 1.0)
        q = a + t * ab
        return np.linalg.norm(p - q), q

    chains = discover_chains(rig["hierarchy"], set(driven_all))
    out_locals = {}
    stats = {"chains": {}, "pen_pre": 0, "pen_post": 0}
    for chain in chains:
        cls = chain_class(chain[0])
        prm = cfg_sec.get(cls, cfg_sec["hair"])
        k_spring = float(prm["stiffness"])
        damp = float(prm["damping"])
        max_defl = np.radians(float(prm["max_deg"]))
        grav = G * GRAVITY.get(cls, 0.35)
        root = chain[0]
        root_par = hier[root]
        # rest geometry: offsets in each joint's parent rest frame,
        # link lengths, rest bone directions (parent -> joint)
        offs = {}
        link = {}
        rest_dir = {}
        for n in chain:
            par = hier[n]
            v = P[n] - P[par]
            link[n] = float(np.linalg.norm(v))
            rest_dir[n] = v / link[n]
            offs[n] = A[par].T @ v
        # ---- carried (rigid-follow) positions + rotations
        carried = {n: np.empty((N, 3)) for n in chain}
        carried_rot = {n: np.empty((N, 3, 3)) for n in chain}
        for f in range(N):
            cp = body_pos[root_par][f]
            cr = W[root_par][f]
            for idx, n in enumerate(chain):
                if idx > 0:
                    cp = carried[chain[idx - 1]][f]
                    cr = carried_rot[chain[idx - 1]][f]
                carried[n][f] = cp + cr @ offs[n]
                carried_rot[n][f] = cr @ (A[hier[n]].T @ A[n])
        # ---- simulation
        sim = {n: carried[n][0].copy() for n in chain}
        prev = {n: carried[n][0].copy() for n in chain}
        sim_series = {n: np.empty((N, 3)) for n in chain}
        pen_pre = pen_post = 0
        for f in range(N):
            for idx, n in enumerate(chain):
                if idx == 0:
                    sim[n] = carried[n][f]
                    prev[n] = sim[n].copy()
                    sim_series[n][f] = sim[n]
                    continue
                par = chain[idx - 1]
                par_pos = sim[par]
                p = sim[n]
                pv = prev[n]
                for _ in range(sub):
                    v = (p - pv) * np.exp(-damp * dt)
                    pn = p + v + grav * dt * dt
                    s = 1.0 - np.exp(-k_spring * dt)
                    pn = pn + (carried[n][f] - pn) * s
                    # deflection clamp vs carried direction
                    d_car = carried[n][f] - par_pos
                    d_sim = pn - par_pos
                    nc, ns = np.linalg.norm(d_car), np.linalg.norm(d_sim)
                    if nc > 1e-9 and ns > 1e-9:
                        ang = np.arccos(np.clip(
                            np.dot(d_car, d_sim) / (nc * ns), -1, 1))
                        if ang > max_defl:
                            Rm = partial_swing(d_car, d_sim,
                                               max_defl / ang)
                            pn = par_pos + Rm @ d_car * (ns / nc)
                    # skirt-leg push-out
                    if cls == "skirt":
                        for (ca, cb) in leg_caps:
                            d, q = seg_dist(pn, ca[f], cb[f])
                            if d < r_leg + clearance:
                                dirv = pn - q
                                nd = np.linalg.norm(dirv)
                                if nd < 1e-9:
                                    dirv, nd = np.array([0.0, 0.0, 1.0]), 1.0
                                pn = q + dirv / nd * (r_leg + clearance)
                    # link-length projection
                    d = pn - par_pos
                    nd = np.linalg.norm(d)
                    if nd > 1e-9:
                        pn = par_pos + d / nd * link[n]
                    pv = p
                    p = pn
                prev[n] = pv
                sim[n] = p
                sim_series[n][f] = p
            if cls == "skirt":
                for n in chain[1:]:
                    for (ca, cb) in leg_caps:
                        d0, _ = seg_dist(carried[n][f], ca[f], cb[f])
                        d1, _ = seg_dist(sim_series[n][f], ca[f], cb[f])
                        if d0 < r_leg:
                            pen_pre += 1
                        if d1 < r_leg:
                            pen_post += 1
        stats["chains"][root] = {"class": cls, "joints": len(chain)}
        stats["pen_pre"] += pen_pre
        stats["pen_post"] += pen_post
        # ---- rotations: swing rest dir -> simulated dir
        Wsim = {n: np.empty((N, 3, 3)) for n in chain}
        dAsim = {n: np.empty((N, 3, 3)) for n in chain}
        for idx, n in enumerate(chain):
            for f in range(N):
                if idx == len(chain) - 1:
                    par = chain[idx - 1] if idx > 0 else root_par
                    par_pos = sim_series[par][f] if idx > 0 \
                        else body_pos[root_par][f]
                    d_sim = sim_series[n][f] - par_pos
                    rd = rest_dir[n]
                else:
                    child = chain[idx + 1]
                    d_sim = sim_series[child][f] - sim_series[n][f]
                    rd = rest_dir[child]
                Wj = swing_quat(rd, d_sim) @ A[n]
                Wsim[n][f] = Wj
                dAsim[n][f] = Wj @ A[n].T
        # ---- clip locals
        for idx, n in enumerate(chain):
            par = hier[n]
            dA_par = dA[par] if par in dA else dAsim[par]
            locs = np.empty((N, 4))
            for f in range(N):
                Lj = A[par].T @ dA_par[f].T @ Wsim[n][f]
                locs[f] = mat_to_quat(Lj)
            for f in range(1, N):
                if np.dot(locs[f], locs[f - 1]) < 0:
                    locs[f] = -locs[f]
            out_locals[n] = locs
    channels = []
    for n, locs in out_locals.items():
        keys = []
        for f in range(N):
            keys.append({"frame": f,
                         "interp": "step" if f == N - 1 else "linear",
                         "key_type": "keyframe",
                         "value": [float(c) for c in locs[f]]})
        channels.append({"target": {"kind": "joint", "name": n,
                                    "property": "rotation"},
                         "keys": keys})
    stats["channels"] = len(channels)
    stats["joints_driven"] = len(out_locals)
    return channels, stats
