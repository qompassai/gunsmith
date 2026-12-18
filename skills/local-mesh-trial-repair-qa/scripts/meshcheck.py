#!/usr/bin/env python3
"""meshcheck — STL/3MF trial-repair QA (report format mesh-trial-repair/1).

Ports MeshMend's trial-repair verdict discipline (Keith-CY/meshmend-mcp,
MIT) into estate form: stdlib-only, local, fail-closed. The check step is
read-only — it trial-repairs an in-memory copy and derives a four-way
repairability verdict from what the trial repair would and would not fix.
The original file is never opened for writing. The repair step writes a
NEW binary STL only when the verdict gates it in, and refuses to write
over its input.

Usage:
    meshcheck.py check FILE [--span-cap-mm 20.0] [--json]
    meshcheck.py repair FILE OUT [--cap-holes] [--span-cap-mm 20.0]

The check step's trial repair always includes flat-hole capping within
the span cap: the verdict states what the full conservative repair would
achieve, and the report's trial_repair block shows how many loops the
trial capped. The repair step's write caps holes only with --cap-holes
(MeshMend's opt-in), so a written repair never silently adds material.

Exit codes: 0 verdict reached / repair written; 2 usage or missing file;
3 verdict unreadable; 4 repair refused (verdict gate or output == input).

Limits (MeshMend's, carried over): 30 MiB, 250k triangles.
"""

import hashlib
import io
import json
import math
import struct
import sys
import zipfile
import xml.etree.ElementTree as ET

MAX_BYTES = 30 * 1024 * 1024
MAX_TRIANGLES = 250_000
SELF_INTERSECTION_FACE_CAP = 20_000
DEFAULT_SPAN_CAP_MM = 20.0

VERDICTS = ("ok", "repairable", "partly_repairable", "needs_manual_review",
            "unreadable")


class Unreadable(Exception):
    """Fail-closed parse/limit failure; `reason` is the typed cause."""

    def __init__(self, reason):
        super().__init__(reason)
        self.reason = reason


# ---------------------------------------------------------------- parsing

def parse_stl(data):
    """Return (faces_raw, stored_normals, fmt). faces_raw: list of 3-tuples
    of (x, y, z) float triples. Raises Unreadable."""
    if len(data) >= 84:
        (count,) = struct.unpack_from("<I", data, 80)
        if len(data) == 84 + 50 * count:
            faces, normals = [], []
            off = 84
            for _ in range(count):
                vals = struct.unpack_from("<12f", data, off)
                normals.append(tuple(vals[0:3]))
                faces.append((tuple(vals[3:6]), tuple(vals[6:9]),
                              tuple(vals[9:12])))
                off += 50
            return faces, normals, "stl-binary"
        # A binary file whose size disagrees with its header count is
        # truncated or corrupt; do not fall through to the ASCII parser,
        # which could mistake the header text for a solid.
        if data[:5] != b"solid":
            raise Unreadable("truncated_or_corrupt_binary_stl")
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        raise Unreadable("not_stl")
    if "facet" not in text or "vertex" not in text:
        raise Unreadable("not_stl")
    faces, normals = [], []
    cur_normal, cur_verts = None, []
    for line in text.splitlines():
        parts = line.split()
        if not parts:
            continue
        if parts[0] == "facet" and len(parts) == 5 and parts[1] == "normal":
            cur_normal = tuple(float(p) for p in parts[2:5])
            cur_verts = []
        elif parts[0] == "vertex" and len(parts) == 4:
            cur_verts.append(tuple(float(p) for p in parts[1:4]))
        elif parts[0] == "endfacet":
            if cur_normal is None or len(cur_verts) != 3:
                raise Unreadable("ascii_stl_malformed_facet")
            normals.append(cur_normal)
            faces.append(tuple(cur_verts))
            cur_normal, cur_verts = None, []
    if not faces:
        raise Unreadable("ascii_stl_no_facets")
    return faces, normals, "stl-ascii"


MF_NS = "http://schemas.microsoft.com/3dmanufacturing/core/2015/02"
UNIT_TO_MM = {
    "micron": 0.001,
    "millimeter": 1.0,
    "centimeter": 10.0,
    "inch": 25.4,
    "foot": 304.8,
}


def _parse_transform(text):
    """3MF transform: 12 floats, row-major 4x3, row-vector convention
    (p' = p * M, translation in m30..m32). Identity when absent."""
    if not text:
        return None
    vals = [float(p) for p in text.split()]
    if len(vals) != 12:
        raise Unreadable("3mf_bad_transform")
    return vals


def _apply_transform(m, v):
    if m is None:
        return v
    x, y, z = v
    return (
        x * m[0] + y * m[3] + z * m[6] + m[9],
        x * m[1] + y * m[4] + z * m[7] + m[10],
        x * m[2] + y * m[5] + z * m[8] + m[11],
    )


def _compose(outer, inner):
    """Row-vector composition: apply inner first, then outer."""
    if inner is None:
        return outer
    if outer is None:
        return inner
    lin = [0.0] * 9
    for r in range(3):
        for c in range(3):
            lin[r * 3 + c] = (inner[r * 3 + 0] * outer[0 * 3 + c]
                              + inner[r * 3 + 1] * outer[1 * 3 + c]
                              + inner[r * 3 + 2] * outer[2 * 3 + c])
    tra = _apply_transform(outer, (inner[9], inner[10], inner[11]))
    return lin + list(tra)


def parse_3mf(data):
    """Return (faces_raw, None, '3mf'). Units converted to mm; build-item
    and component transforms applied. Raises Unreadable."""
    try:
        zf = zipfile.ZipFile(io.BytesIO(data))
    except zipfile.BadZipFile:
        raise Unreadable("not_3mf")
    names = zf.namelist()
    model_name = None
    for cand in ("3D/3dmodel.model", "3D/3DModel.model"):
        if cand in names:
            model_name = cand
            break
    if model_name is None:
        for name in names:
            if name.lower().endswith(".model"):
                model_name = name
                break
    if model_name is None:
        raise Unreadable("3mf_no_model_part")
    try:
        root = ET.fromstring(zf.read(model_name))
    except ET.ParseError:
        raise Unreadable("3mf_model_xml_malformed")
    unit = root.get("unit", "millimeter")
    if unit not in UNIT_TO_MM:
        raise Unreadable("3mf_unknown_unit")
    scale = UNIT_TO_MM[unit]
    ns = {"m": MF_NS}

    objects = {}
    for obj in root.iter(f"{{{MF_NS}}}object"):
        oid = obj.get("id")
        mesh_el = obj.find("m:mesh", ns)
        comp_el = obj.find("m:components", ns)
        if mesh_el is not None:
            verts = []
            for v in mesh_el.find("m:vertices", ns):
                verts.append((float(v.get("x")) * scale,
                              float(v.get("y")) * scale,
                              float(v.get("z")) * scale))
            tris = []
            tri_parent = mesh_el.find("m:triangles", ns)
            if tri_parent is not None:
                for t in tri_parent:
                    tris.append((int(t.get("v1")), int(t.get("v2")),
                                 int(t.get("v3"))))
            objects[oid] = ("mesh", verts, tris)
        elif comp_el is not None:
            comps = []
            for c in comp_el:
                comps.append((c.get("objectid"),
                              _parse_transform(c.get("transform"))))
            objects[oid] = ("components", comps)
        else:
            raise Unreadable("3mf_object_without_mesh_or_components")

    faces = []

    def emit(oid, transform, depth):
        if depth > 8:
            raise Unreadable("3mf_component_nesting_too_deep")
        entry = objects.get(oid)
        if entry is None:
            raise Unreadable("3mf_dangling_object_reference")
        if entry[0] == "mesh":
            _, verts, tris = entry
            for a, b, c in tris:
                if max(a, b, c) >= len(verts):
                    raise Unreadable("3mf_triangle_index_out_of_range")
                faces.append((_apply_transform(transform, verts[a]),
                              _apply_transform(transform, verts[b]),
                              _apply_transform(transform, verts[c])))
        else:
            for child_id, child_m in entry[1]:
                emit(child_id, _compose(transform, child_m), depth + 1)

    build = root.find("m:build", ns)
    if build is None:
        raise Unreadable("3mf_no_build")
    for item in build:
        emit(item.get("objectid"),
             _parse_transform(item.get("transform")), 0)
    if not faces:
        raise Unreadable("3mf_no_triangles")
    return faces, None, "3mf"


def load_mesh(path, data):
    lower = path.lower()
    if lower.endswith(".stl"):
        return parse_stl(data)
    if lower.endswith(".3mf"):
        return parse_3mf(data)
    raise Unreadable("unsupported_format")


# ---------------------------------------------------------------- geometry

def weld(faces_raw):
    verts, index, faces = [], {}, []
    for tri in faces_raw:
        face = []
        for v in tri:
            key = (v[0], v[1], v[2])
            i = index.get(key)
            if i is None:
                i = len(verts)
                index[key] = i
                verts.append(key)
            face.append(i)
        faces.append(tuple(face))
    return verts, faces


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def face_normal(verts, face):
    a, b, c = (verts[i] for i in face)
    return cross(sub(b, a), sub(c, a))


def signed_volume(verts, faces):
    total = 0.0
    for face in faces:
        a, b, c = (verts[i] for i in face)
        total += dot(a, cross(b, c)) / 6.0
    return total


class Census:
    def __init__(self):
        self.triangles = 0
        self.vertices_welded = 0
        self.shells = 0
        self.volume_mm3 = 0.0
        self.watertight = False
        self.degenerate_faces = 0
        self.duplicate_faces = 0
        self.boundary_edges = 0
        self.holes = 0
        self.nonmanifold_edges = 0
        self.nonmanifold_vertices = 0
        self.winding_conflicts = 0
        self.inside_out_shells = 0
        self.normal_mismatch_faces = 0
        self.self_intersections = 0
        self.self_intersections_measured = True

    @property
    def total(self):
        return (self.degenerate_faces + self.duplicate_faces
                + self.boundary_edges + self.nonmanifold_edges
                + self.nonmanifold_vertices + self.winding_conflicts
                + self.inside_out_shells + self.normal_mismatch_faces
                + self.self_intersections)


def _edge_key(u, v):
    return (u, v) if u < v else (v, u)


def census(verts, faces, stored_normals):
    """Full defect census. Topology is analysed over the stage-B face set:
    non-degenerate, first-occurrence faces (degenerate and duplicate faces
    are counted in their own classes and excluded from edge analysis)."""
    cz = Census()
    cz.triangles = len(faces)
    cz.vertices_welded = len(verts)

    seen, stage_b = set(), []
    for i, face in enumerate(faces):
        if len(set(face)) < 3 or face_normal(verts, face) == (0.0, 0.0, 0.0):
            cz.degenerate_faces += 1
            continue
        key = tuple(sorted(face))
        if key in seen:
            cz.duplicate_faces += 1
            continue
        seen.add(key)
        stage_b.append(i)

    # edge map: key -> list of (face_index, from, to)
    edge_map = {}
    for i in stage_b:
        face = faces[i]
        for k in range(3):
            u, v = face[k], face[(k + 1) % 3]
            edge_map.setdefault(_edge_key(u, v), []).append((i, u, v))

    # shells: union-find over faces sharing an edge
    parent = {i: i for i in stage_b}

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    for occ in edge_map.values():
        first = occ[0][0]
        for other, _, _ in occ[1:]:
            ra, rb = find(first), find(other)
            if ra != rb:
                parent[ra] = rb
    shell_faces = {}
    for i in stage_b:
        shell_faces.setdefault(find(i), []).append(i)
    cz.shells = len(shell_faces)
    for members in shell_faces.values():
        vol = signed_volume(verts, [faces[i] for i in members])
        cz.volume_mm3 += vol
        if vol < 0.0:
            cz.inside_out_shells += 1

    boundary = {}
    for key, occ in edge_map.items():
        if len(occ) == 1:
            cz.boundary_edges += 1
            boundary[key] = occ[0]
        elif len(occ) > 2:
            cz.nonmanifold_edges += 1
        elif occ[0][1] == occ[1][1]:
            # two faces traverse the shared edge in the same direction
            cz.winding_conflicts += 1
    cz.watertight = cz.boundary_edges == 0

    # holes: boundary components that form closed cycles
    b_adj = {}
    for (u, v) in boundary:
        b_adj.setdefault(u, []).append(v)
        b_adj.setdefault(v, []).append(u)
    visited = set()
    for start in b_adj:
        if start in visited:
            continue
        stack, comp, closed = [start], [], True
        visited.add(start)
        while stack:
            x = stack.pop()
            comp.append(x)
            if len(b_adj[x]) != 2:
                closed = False
            for y in b_adj[x]:
                if y not in visited:
                    visited.add(y)
                    stack.append(y)
        if closed and comp:
            cz.holes += 1

    # non-manifold vertices: the link of a vertex (edges opposite it in its
    # incident faces) must be one cycle (interior) or one path (boundary)
    incident = {}
    for i in stage_b:
        face = faces[i]
        for k in range(3):
            incident.setdefault(face[k], []).append(i)
    for v, inc in incident.items():
        link_adj = {}
        for i in inc:
            others = [x for x in faces[i] if x != v]
            a, b = others
            link_adj.setdefault(a, []).append(b)
            link_adj.setdefault(b, []).append(a)
        degs = [len(a) for a in link_adj.values()]
        n_comp, seen_v = 0, set()
        for s in link_adj:
            if s in seen_v:
                continue
            n_comp += 1
            stack = [s]
            seen_v.add(s)
            while stack:
                x = stack.pop()
                for y in link_adj[x]:
                    if y not in seen_v:
                        seen_v.add(y)
                        stack.append(y)
        is_cycle = all(d == 2 for d in degs)
        is_path = sum(1 for d in degs if d == 1) == 2 and max(degs) <= 2
        if n_comp != 1 or not (is_cycle or is_path):
            cz.nonmanifold_vertices += 1

    # stored normals disagreeing with winding (STL only; zero stored
    # normals are uninformative and not counted)
    if stored_normals is not None:
        for i in stage_b:
            sn = stored_normals[i]
            if sn != (0.0, 0.0, 0.0) and dot(sn, face_normal(verts,
                                                             faces[i])) < 0.0:
                cz.normal_mismatch_faces += 1

    if len(stage_b) > SELF_INTERSECTION_FACE_CAP:
        cz.self_intersections_measured = False
    else:
        cz.self_intersections = count_self_intersections(verts,
                                                          [faces[i]
                                                           for i in stage_b])
    return cz, stage_b


# ------------------------------------------------------- self-intersection

def _tri_tri_intersect(p1, p2, p3, q1, q2, q3):
    """Möller-style triangle/triangle intersection via plane-straddle and
    interval overlap. Coplanar pairs are not counted."""
    n2 = cross(sub(q2, q1), sub(q3, q1))
    if n2 == (0.0, 0.0, 0.0):
        return False
    d1 = [dot(n2, sub(p, q1)) for p in (p1, p2, p3)]
    if all(d > 0 for d in d1) or all(d < 0 for d in d1):
        return False
    n1 = cross(sub(p2, p1), sub(p3, p1))
    if n1 == (0.0, 0.0, 0.0):
        return False
    d2 = [dot(n1, sub(q, p1)) for q in (q1, q2, q3)]
    if all(d > 0 for d in d2) or all(d < 0 for d in d2):
        return False
    if all(d == 0.0 for d in d1) or all(d == 0.0 for d in d2):
        return False  # coplanar pairs are not counted

    def interval(pts, dists, origin, direction):
        ts = []
        for a in range(3):
            b = (a + 1) % 3
            if dists[a] == 0.0:
                ts.append(dot(sub(pts[a], origin), direction))
            elif (dists[a] < 0) != (dists[b] < 0):
                t = dists[a] / (dists[a] - dists[b])
                p = tuple(pts[a][k] + t * (pts[b][k] - pts[a][k])
                          for k in range(3))
                ts.append(dot(sub(p, origin), direction))
        return (min(ts), max(ts)) if ts else None

    direction = cross(n1, n2)
    axis = max(range(3), key=lambda k: abs(direction[k]))
    unit = tuple(1.0 if k == axis else 0.0 for k in range(3))
    i1 = interval((p1, p2, p3), d1, p1, unit)
    i2 = interval((q1, q2, q3), d2, p1, unit)
    if i1 is None or i2 is None:
        return False
    return i1[0] <= i2[1] and i2[0] <= i1[1]


def count_self_intersections(verts, faces):
    """Intersecting face pairs (pairs sharing a welded vertex are skipped).
    Uniform-grid broadphase over face AABBs."""
    aabbs = []
    for face in faces:
        pts = [verts[i] for i in face]
        aabbs.append(([min(p[k] for p in pts) for k in range(3)],
                      [max(p[k] for p in pts) for k in range(3)]))
    if not faces:
        return 0
    extents = [max(aabbs[i][1][k] - aabbs[i][0][k]
                   for i in range(len(faces))) for k in range(3)]
    cell = max(extents) or 1.0
    grid = {}
    for i, (lo, hi) in enumerate(aabbs):
        for gx in range(int(math.floor(lo[0] / cell)),
                        int(math.floor(hi[0] / cell)) + 1):
            for gy in range(int(math.floor(lo[1] / cell)),
                            int(math.floor(hi[1] / cell)) + 1):
                for gz in range(int(math.floor(lo[2] / cell)),
                                int(math.floor(hi[2] / cell)) + 1):
                    grid.setdefault((gx, gy, gz), []).append(i)
    pairs = set()
    for members in grid.values():
        for a in range(len(members)):
            for b in range(a + 1, len(members)):
                i, j = members[a], members[b]
                pairs.add((i, j) if i < j else (j, i))
    count = 0
    for i, j in pairs:
        if set(faces[i]) & set(faces[j]):
            continue
        lo1, hi1 = aabbs[i]
        lo2, hi2 = aabbs[j]
        if any(lo1[k] > hi2[k] or lo2[k] > hi1[k] for k in range(3)):
            continue
        if _tri_tri_intersect(*(verts[x] for x in faces[i]),
                              *(verts[x] for x in faces[j])):
            count += 1
    return count


# ------------------------------------------------------------ trial repair

def trial_repair(verts, faces, cap_holes, span_cap_mm):
    """MeshMend's conservative operation set, on an in-memory copy:
    drop degenerate and duplicate faces, unify winding per adjacency
    component, flip inside-out shells outward, and (opt-in) cap flat
    boundary loops whose span is within the cap. No vertex welding beyond
    the exact-coordinate join already applied, no non-manifold splitting,
    no self-intersection repair. Returns (verts, faces, capped_loops)."""
    kept, seen = [], set()
    for face in faces:
        if len(set(face)) < 3 or face_normal(verts, face) == (0.0, 0.0, 0.0):
            continue
        key = tuple(sorted(face))
        if key in seen:
            continue
        seen.add(key)
        kept.append(tuple(face))

    # winding unification: BFS over faces sharing a manifold edge
    edge_map = {}
    for i, face in enumerate(kept):
        for k in range(3):
            u, v = face[k], face[(k + 1) % 3]
            edge_map.setdefault(_edge_key(u, v), []).append((i, u))
    adjacency = {i: [] for i in range(len(kept))}
    for occ in edge_map.values():
        if len(occ) == 2:
            (f1, u1), (f2, u2) = occ
            # same traversal direction -> opposite flip parity required
            adjacency[f1].append((f2, u1 == u2))
            adjacency[f2].append((f1, u1 == u2))
    flip = [None] * len(kept)
    for start in range(len(kept)):
        if flip[start] is not None:
            continue
        flip[start] = False
        stack = [start]
        while stack:
            f = stack.pop()
            for g, same_dir in adjacency[f]:
                want = flip[f] ^ same_dir
                if flip[g] is None:
                    flip[g] = want
                    stack.append(g)
    repaired = []
    for i, face in enumerate(kept):
        if flip[i]:
            face = (face[0], face[2], face[1])
        repaired.append(face)

    # flip inside-out shells outward (shells via shared edges)
    edge_map2 = {}
    for i, face in enumerate(repaired):
        for k in range(3):
            edge_map2.setdefault(_edge_key(face[k], face[(k + 1) % 3]),
                                 []).append(i)
    parent = list(range(len(repaired)))

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    for occ in edge_map2.values():
        for other in occ[1:]:
            ra, rb = find(occ[0]), find(other)
            if ra != rb:
                parent[ra] = rb
    shells = {}
    for i in range(len(repaired)):
        shells.setdefault(find(i), []).append(i)
    for members in shells.values():
        if signed_volume(verts, [repaired[i] for i in members]) < 0.0:
            for i in members:
                f = repaired[i]
                repaired[i] = (f[0], f[2], f[1])

    capped = 0
    if cap_holes:
        # recompute boundary after the fixes above
        edge_map3 = {}
        for i, face in enumerate(repaired):
            for k in range(3):
                u, v = face[k], face[(k + 1) % 3]
                edge_map3.setdefault(_edge_key(u, v), []).append((i, u, v))
        boundary_edges = [(u, v) for (u, v), occ in edge_map3.items()
                          if len(occ) == 1]
        # shell face counts (capping a lone sheet into a fake solid is
        # refused: the loop's shell must have at least 4 faces)
        shell_size = {}
        for root, members in shells.items():
            shell_size[root] = len(members)
        face_shell = {}
        for root, members in shells.items():
            for i in members:
                face_shell[i] = root
        # order boundary edges into loops via directed traversal
        outgoing = {}
        for (key, occ) in edge_map3.items():
            if len(occ) == 1:
                _, u, v = occ[0]
                outgoing.setdefault(u, []).append(v)
        used = set()
        verts = list(verts)
        for start in list(outgoing):
            for first in outgoing[start]:
                if (start, first) in used:
                    continue
                loop = [start, first]
                used.add((start, first))
                ok_loop = True
                while loop[-1] != start:
                    nxts = [w for w in outgoing.get(loop[-1], [])
                            if (loop[-1], w) not in used]
                    if len(nxts) != 1:
                        ok_loop = False
                        break
                    used.add((loop[-1], nxts[0]))
                    loop.append(nxts[0])
                    if len(loop) > 4096:
                        ok_loop = False
                        break
                if not ok_loop or len(loop) < 4:
                    continue
                ring = loop[:-1]
                span = 0.0
                for a in range(len(ring)):
                    for b in range(a + 1, len(ring)):
                        span = max(span, math.dist(verts[ring[a]],
                                                   verts[ring[b]]))
                if span > span_cap_mm:
                    continue
                # the loop's shell must be a real body, not a lone sheet
                shell_of_loop = None
                for (key, occ) in edge_map3.items():
                    if len(occ) == 1 and occ[0][1] == ring[0] \
                            and occ[0][2] == ring[1]:
                        shell_of_loop = face_shell.get(occ[0][0])
                        break
                if shell_of_loop is None \
                        or shell_size.get(shell_of_loop, 0) < 4:
                    continue
                centroid = tuple(
                    sum(verts[i][k] for i in ring) / len(ring)
                    for k in range(3))
                ci = len(verts)
                verts.append(centroid)
                # fan triangles traverse each boundary edge opposite to
                # the existing face, matching the directed loop order
                for a in range(len(ring)):
                    u, v = ring[a], ring[(a + 1) % len(ring)]
                    repaired.append((ci, v, u))
                capped += 1
    return verts, repaired, capped


# ----------------------------------------------------------------- verdict

def derive_verdict(before, after):
    if before.total == 0 and before.watertight \
            and before.self_intersections_measured:
        return "ok"
    if after.total == 0 and after.watertight:
        return "repairable"
    if after.total < before.total:
        return "partly_repairable"
    return "needs_manual_review"


# ------------------------------------------------------------------ output

def report_dict(path, data, fmt, before, after, verdict, capped,
                span_cap_mm):
    return {
        "format_version": "mesh-trial-repair/1",
        "file": path.replace("\\", "/").rsplit("/", 1)[-1],
        "sha256": hashlib.sha256(data).hexdigest(),
        "format": fmt,
        "units": "mm",
        "bytes": len(data),
        "triangles": before.triangles,
        "vertices_welded": before.vertices_welded,
        "shells": before.shells,
        "volume_mm3": round(before.volume_mm3, 3),
        "watertight": before.watertight,
        "defects": {
            "degenerate_faces": before.degenerate_faces,
            "duplicate_faces": before.duplicate_faces,
            "boundary_edges": before.boundary_edges,
            "holes": before.holes,
            "nonmanifold_edges": before.nonmanifold_edges,
            "nonmanifold_vertices": before.nonmanifold_vertices,
            "winding_conflicts": before.winding_conflicts,
            "inside_out_shells": before.inside_out_shells,
            "normal_mismatch_faces": before.normal_mismatch_faces,
            "self_intersections": (before.self_intersections
                                   if before.self_intersections_measured
                                   else "not_measured"),
            "total": before.total,
        },
        "trial_repair": {
            "capped_loops": capped,
            "span_cap_mm": span_cap_mm,
            "defects_after": after.total,
            "watertight_after": after.watertight,
        },
        "verdict": verdict,
    }


def report_text(rep):
    d, t = rep["defects"], rep["trial_repair"]
    lines = [
        "mesh-trial-repair/1",
        f"file: {rep['file']}",
        f"sha256: {rep['sha256']}",
        f"format: {rep['format']}",
        "units: mm",
        f"bytes: {rep['bytes']}",
        f"triangles: {rep['triangles']}",
        f"vertices_welded: {rep['vertices_welded']}",
        f"shells: {rep['shells']}",
        f"volume_mm3: {rep['volume_mm3']:.3f}",
        f"watertight: {'yes' if rep['watertight'] else 'no'}",
        "defects:",
        f"  degenerate_faces: {d['degenerate_faces']}",
        f"  duplicate_faces: {d['duplicate_faces']}",
        f"  boundary_edges: {d['boundary_edges']}",
        f"  holes: {d['holes']}",
        f"  nonmanifold_edges: {d['nonmanifold_edges']}",
        f"  nonmanifold_vertices: {d['nonmanifold_vertices']}",
        f"  winding_conflicts: {d['winding_conflicts']}",
        f"  inside_out_shells: {d['inside_out_shells']}",
        f"  normal_mismatch_faces: {d['normal_mismatch_faces']}",
        f"  self_intersections: {d['self_intersections']}",
        f"  total: {d['total']}",
        "trial_repair:",
        f"  capped_loops: {t['capped_loops']}",
        f"  span_cap_mm: {t['span_cap_mm']}",
        f"  defects_after: {t['defects_after']}",
        f"  watertight_after: {'yes' if t['watertight_after'] else 'no'}",
        f"verdict: {rep['verdict']}",
    ]
    return "\n".join(lines) + "\n"


def unreadable_report(path, data, reason):
    return {
        "format_version": "mesh-trial-repair/1",
        "file": path.replace("\\", "/").rsplit("/", 1)[-1],
        "sha256": hashlib.sha256(data).hexdigest() if data else None,
        "verdict": "unreadable",
        "reason": reason,
    }


def unreadable_text(rep):
    return ("mesh-trial-repair/1\n"
            f"file: {rep['file']}\n"
            f"sha256: {rep['sha256']}\n"
            "verdict: unreadable\n"
            f"reason: {rep['reason']}\n")


def write_binary_stl(verts, faces):
    out = io.BytesIO()
    out.write(b"\0" * 80)
    out.write(struct.pack("<I", len(faces)))
    for face in faces:
        n = face_normal(verts, face)
        length = math.sqrt(dot(n, n))
        if length > 0:
            n = tuple(c / length for c in n)
        out.write(struct.pack("<12fH", *(n + verts[face[0]]
                                        + verts[face[1]]
                                        + verts[face[2]]), 0))
    return out.getvalue()


# --------------------------------------------------------------------- CLI

def _load(path):
    try:
        with open(path, "rb") as fh:
            data = fh.read()
    except FileNotFoundError:
        print(f"error: no such file: {path}", file=sys.stderr)
        raise SystemExit(2)
    if len(data) > MAX_BYTES:
        raise Unreadable("over_size_limit")
    return data


def _check(path, cap_holes, span_cap_mm):
    """Returns (exit_code, report_dict, context) where context carries the
    repaired in-memory mesh for the repair step."""
    data = _load(path)
    try:
        faces_raw, stored_normals, fmt = load_mesh(path, data)
        if len(faces_raw) > MAX_TRIANGLES:
            raise Unreadable("over_triangle_limit")
    except Unreadable as exc:
        return 3, unreadable_report(path, data, exc.reason), None
    verts, faces = weld(faces_raw)
    before, _ = census(verts, faces, stored_normals)
    rverts, rfaces, capped = trial_repair(verts, faces, True, span_cap_mm)
    after, _ = census(rverts, rfaces, None)
    verdict = derive_verdict(before, after)
    rep = report_dict(path, data, fmt, before, after, verdict, capped,
                      span_cap_mm)
    ctx = {"verts": rverts, "faces": rfaces, "verdict": verdict,
           "cap_holes": cap_holes}
    return 0, rep, ctx


def main(argv):
    if len(argv) < 3 or argv[1] not in ("check", "repair"):
        print("usage: meshcheck.py check FILE [--span-cap-mm N] [--json]\n"
              "       meshcheck.py repair FILE OUT [--cap-holes] "
              "[--span-cap-mm N]", file=sys.stderr)
        return 2
    mode, path = argv[1], argv[2]
    rest = argv[3:]
    cap_holes = "--cap-holes" in rest
    as_json = "--json" in rest
    span_cap_mm = DEFAULT_SPAN_CAP_MM
    out_path = None
    i = 0
    while i < len(rest):
        if rest[i] == "--span-cap-mm" and i + 1 < len(rest):
            span_cap_mm = float(rest[i + 1])
            i += 2
        elif not rest[i].startswith("--") and mode == "repair" \
                and out_path is None:
            out_path = rest[i]
            i += 1
        else:
            i += 1
    if mode == "repair" and out_path is None:
        print("error: repair needs an output path", file=sys.stderr)
        return 2

    code, rep, ctx = _check(path, cap_holes, span_cap_mm)
    if rep["verdict"] == "unreadable":
        print(json.dumps(rep, indent=2) if as_json
              else unreadable_text(rep), end="")
        return 3

    if mode == "check":
        print(json.dumps(rep, indent=2) if as_json else report_text(rep),
              end="")
        return 0

    # repair mode: the verdict gates the write
    if rep["verdict"] not in ("ok", "repairable"):
        print(f"repair refused: verdict {rep['verdict']} does not gate a "
              f"write (only ok / repairable do)", file=sys.stderr)
        return 4
    import os
    if os.path.abspath(out_path) == os.path.abspath(path):
        print("repair refused: output path is the input path; the "
              "original is never overwritten", file=sys.stderr)
        return 4
    # rebuild the repaired copy honouring the write step's own capping
    # opt-in (check's trial repair always caps within the span cap so the
    # verdict reflects full repairability; the write caps only on request)
    data = _load(path)
    faces_raw, _, _ = load_mesh(path, data)
    verts, faces = weld(faces_raw)
    wverts, wfaces, _ = trial_repair(verts, faces, cap_holes, span_cap_mm)
    with open(out_path, "wb") as fh:
        fh.write(write_binary_stl(wverts, wfaces))
    print(json.dumps(rep, indent=2) if as_json else report_text(rep),
          end="")
    print(f"repaired: {out_path} ({len(wfaces)} triangles)",
          file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
