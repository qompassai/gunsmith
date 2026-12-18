"""Lane 9a - Groom discipline build for Sadie (bob_messy, copper).
Industry method (XGen/Ornatrix grammar, built locally in Blender):
  scalp -> guide strands -> interpolated mass with clumping -> baked hair cards
  cards carry: UV (u across, v root=0 -> tip=1), root/tip via UV, card_id + clump_id
  as mesh attributes, skinning 100% Head bone (estate armature).
Deterministic: fixed seed, no random module global state leaks.
Run: blender -b sadie_base.blend --factory-startup -noaudio --python groom_build.py -- <outdir>
"""
import bpy, math, random, sys, json, os
from mathutils import Vector

argv = sys.argv[sys.argv.index('--')+1:]
OUT = argv[0]
os.makedirs(OUT, exist_ok=True)
rng = random.Random(20261204)

# --- scalp: sphere cap fitted to Sadie head sections (spec: head cap z 1.684,
#     widest section rx 0.069 at z 1.568; front = -Y)
HEAD_C = Vector((0.0, 0.005, 1.585))
RADII = (0.072, 0.062, 0.075)  # x, y, z ellipsoid radii of scalp surface

def scalp_point(theta, phi):
    """theta: azimuth 0=front(-Y) going around; phi: polar from crown (0=top)."""
    x = RADII[0]*math.sin(phi)*math.sin(theta)
    y = -RADII[1]*math.sin(phi)*math.cos(theta) + 0.005
    z = HEAD_C.z + RADII[2]*math.cos(phi)
    return Vector((x, y, z))

def strand_dir(theta, phi, messy):
    """Bob: strands fall down/out from scalp, tips curl slightly inward."""
    n = Vector((math.sin(phi)*math.sin(theta)/RADII[0],
                -math.sin(phi)*math.cos(theta)/RADII[1],
                math.cos(phi)/RADII[2])).normalized()
    down = Vector((0,0,-1))
    d = (n*0.22 + down*1.0).normalized()
    d.x += messy[0]; d.y += messy[1]
    return d.normalized()

# --- guides: 56 guides in 8 clumps of 7, distributed over cap, hairline at phi<=~1.85
guides = []   # each: dict(root, pts[list], clump)
CLUMPS = 8
for c in range(CLUMPS):
    c_theta = (c / CLUMPS) * math.tau + 0.2
    for k in range(7):
        theta = c_theta + rng.uniform(-0.32, 0.32)
        # phi: fringe front shorter reach, back longer; bob length by phi band
        phi = rng.uniform(0.25, 1.80)
        root = scalp_point(theta, phi)
        front = math.cos(theta)  # 1 at front
        length = 0.085 + 0.055*math.sin(phi) + rng.uniform(-0.012, 0.018)
        if front > 0.6: length *= 0.55          # fringe: short
        messy = (rng.uniform(-0.05,0.05), rng.uniform(-0.03,0.03))
        d = strand_dir(theta, phi, messy)
        pts = []
        SEG = 6
        for s in range(SEG+1):
            t = s/SEG
            p = root + d*(length*t) + Vector((0,0,-0.016*t*t))  # gravity sag
            # hug: pull the strand back toward the scalp ellipsoid as it falls
            rel = p - HEAD_C
            target = Vector((rel.x*RADII[0]/max(RADII[0],abs(rel.x)) if rel.x else 0, rel.y, rel.z))
            p.x += math.sin(t*2.6 + theta)*0.004*t  # messy wave
            # inward curl at tips: shrink x/y toward head axis in the lower third
            if t > 0.6:
                k = (t-0.6)/0.4*0.16
                p.x *= (1-k*0.35); p.y = 0.005 + (p.y-0.005)*(1-k*0.35)
            pts.append(p)
        guides.append({'root': root, 'pts': pts, 'clump': c, 'theta': theta, 'phi': phi})

# guide curves object (the groom asset of record, XGen-guide analogue)
cu = bpy.data.curves.new('Sadie_Guides', 'CURVE'); cu.dimensions='3D'; cu.bevel_depth=0.0006
for g in guides:
    sp = cu.splines.new('POLY'); sp.points.add(len(g['pts'])-1)
    for i,p in enumerate(g['pts']): sp.points[i].co = (p.x,p.y,p.z,1.0)
guides_obj = bpy.data.objects.new('Sadie_Guides', cu); bpy.context.collection.objects.link(guides_obj)

# --- interpolation + clumping: 6 children per guide, pulled toward clump centroid curve
clump_centroids = {}
for c in range(CLUMPS):
    members=[g for g in guides if g['clump']==c]
    cen=[]
    for s in range(7):
        avg=sum((g['pts'][s] for g in members), Vector((0,0,0)))/len(members)
        cen.append(avg)
    clump_centroids[c]=cen

children=[]
for gi,g in enumerate(guides):
    for ch in range(12):
        off = Vector((rng.uniform(-0.013,0.013), rng.uniform(-0.013,0.013), rng.uniform(-0.004,0.004)))
        pts=[]
        for s,p in enumerate(g['pts']):
            q = p + off*(1.0 - 0.55*(s/6.0))            # spread at root, converge at tip
            cen = clump_centroids[g['clump']][s]
            q = q.lerp(cen, 0.18*(s/6.0))               # clump pull grows toward tip
            pts.append(q)
        children.append({'pts':pts,'clump':g['clump'],'guide':gi})

cu2 = bpy.data.curves.new('Sadie_Interpolated', 'CURVE'); cu2.dimensions='3D'; cu2.bevel_depth=0.00035
for ch in children:
    sp = cu2.splines.new('POLY'); sp.points.add(len(ch['pts'])-1)
    for i,p in enumerate(ch['pts']): sp.points[i].co=(p.x,p.y,p.z,1.0)
interp_obj = bpy.data.objects.new('Sadie_Interpolated', cu2); bpy.context.collection.objects.link(interp_obj)

# --- bake to cards: one ribbon card per child strand, width tapering root->tip
verts=[]; faces=[]; uvs=[]; card_ids=[]; clump_ids=[]
CARD_W = 0.017
for ci,ch in enumerate(children):
    pts=ch['pts']; base=len(verts)
    for s,p in enumerate(pts):
        t=s/(len(pts)-1)
        # ribbon faces roughly outward from head centre
        radial = Vector((p.x, p.y-0.005, 0.0))
        if radial.length < 1e-5: radial = Vector((1,0,0))
        radial.normalize()
        side = radial.cross(Vector((0,0,1)))
        if side.length < 1e-5: side = Vector((1,0,0))
        side.normalize()
        w = CARD_W*(1.0-0.72*t)
        verts.append(tuple(p - side*w/2)); verts.append(tuple(p + side*w/2))
        uvs.append((0.0,t)); uvs.append((1.0,t))
        card_ids += [ci, ci]; clump_ids += [ch['clump'], ch['clump']]
    for s in range(len(pts)-1):
        a=base+2*s; faces.append((a,a+1,a+3,a+2))

me = bpy.data.meshes.new('Sadie_HairCards')
me.from_pydata(verts, [], faces); me.update()
uvl = me.uv_layers.new(name='UVMap')
for i,uv in enumerate(uvs): uvl.data[i].uv = uv
a_card = me.attributes.new(name='card_id', type='INT', domain='POINT')
for i,v in enumerate(card_ids): a_card.data[i].value=v
a_clump = me.attributes.new(name='clump_id', type='INT', domain='POINT')
for i,v in enumerate(clump_ids): a_clump.data[i].value=v

# v1 lesson: factory 'Hair' material reads palette via COLOR_0; v1 cards had none
# and rendered white-striped. v3: author COLOR_0 on every card vertex (Hair copper
# lerped toward HairShine near the root) and reuse the factory Hair material.
HAIR=(0.702,0.361,0.2); SHINE=(0.915,0.604,0.504)
colattr = me.color_attributes.new(name='Color', type='FLOAT_COLOR', domain='POINT')
for i,uv in enumerate(uvs):
    t=uv[1]; k=max(0.0,1.0-t*2.2)*0.45
    colattr.data[i].color=(HAIR[0]+(SHINE[0]-HAIR[0])*k, HAIR[1]+(SHINE[1]-HAIR[1])*k,
                           HAIR[2]+(SHINE[2]-HAIR[2])*k, 1.0)
hair_mat = bpy.data.materials.get('Hair')
if hair_mat: me.materials.append(hair_mat)
cards_obj = bpy.data.objects.new('Sadie_HairCards', me); bpy.context.collection.objects.link(cards_obj)

# skin: 100% Head
arm = bpy.data.objects.get('Armature')
vg = cards_obj.vertex_groups.new(name='mixamorig:Head')
vg.add(list(range(len(verts))), 1.0, 'REPLACE')
mod = cards_obj.modifiers.new('Armature','ARMATURE'); mod.object = arm

stats = {'guides': len(guides), 'clumps': CLUMPS, 'children': len(children),
         'cards': len(children), 'card_verts': len(verts), 'card_faces': len(faces)}
print('GROOM_STATS', json.dumps(stats))
with open(os.path.join(OUT,'groom_stats.json'),'w') as f: json.dump(stats,f,indent=1)

# hide original shell hair for the groom artefact (kept in file, renamed comparison)
orig = bpy.data.objects.get('Sadie_Hair')
if orig: orig.hide_render = True
end = bpy.data.objects.get('Sadie_OutfitEnd')
if end: end.hide_render = True
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'sadie_groom.blend'))
bpy.ops.export_scene.gltf(filepath=os.path.join(OUT,'sadie_groom.glb'), export_format='GLB',
                          export_apply=True, export_yup=True)
print('GROOM_DONE')
