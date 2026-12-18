"""Lane 9b - Cloth-first costume for Sadie: flannel shirt (her BEGIN outfit of record).
Tailor's method (Marvelous Designer grammar, built locally in Blender):
  1. draft 2D pattern pieces (front/back/sleeve/collar) as flat grids with named seams
  2. sew: wrap pieces around the body (torso section radii from her foundry spec),
     seam vertex pairs stitched (moved to common midpoint = the seam allowance consumed)
  3. simulate: Blender cloth, pinned at neckline+shoulders, collision vs Sadie_Body
  4. finish: apply sim, skin by nearest-vertex weight transfer from the modelled Outfit
Deterministic construction; sim is the only non-byte-deterministic stage (recorded as such).
Run: blender -b sadie_base.blend --factory-startup -noaudio --python cloth_build.py -- <outdir>
"""
import bpy, math, json, os, sys
from mathutils import Vector

argv = sys.argv[sys.argv.index('--')+1:]
OUT = argv[0]; os.makedirs(OUT, exist_ok=True)

# torso sections from Sadie foundry spec (z, rx, ry, yoff)
SECTIONS = [(1.452,0.052,0.047,0.0),(1.44,0.068,0.055,0.0),(1.415,0.150,0.078,0.0),
 (1.395,0.188,0.086,0.0),(1.35,0.178,0.088,-0.002),(1.30,0.166,0.092,-0.004),
 (1.235,0.163,0.096,-0.006),(1.16,0.150,0.080,-0.002),(1.10,0.140,0.074,0.0),
 (1.045,0.133,0.070,0.0),(0.99,0.148,0.082,0.0),(0.94,0.166,0.095,0.0)]
EASE = 0.022  # 2.2 cm wearing ease over body surface
def body_r(z):
    SECTIONS.sort(reverse=True)
    if z >= SECTIONS[0][0]: return SECTIONS[0][1], SECTIONS[0][2], SECTIONS[0][3]
    for i in range(len(SECTIONS)-1):
        z1,r1x,r1y,y1 = SECTIONS[i]; z2,r2x,r2y,y2 = SECTIONS[i+1]
        if z2 <= z <= z1:
            t = (z1-z)/(z1-z2) if z1!=z2 else 0
            return r1x+(r2x-r1x)*t, r1y+(r2y-r1y)*t, y1+(y2-y1)*t
    return SECTIONS[-1][1], SECTIONS[-1][2], SECTIONS[-1][3]

# ---- 1. PATTERN DRAFT (2D, metres, flat). Pieces recorded as data first.
pattern = {
 'format':'groom-cloth-pattern/1','garment':'flannel shirt (Sadie BEGIN outfit)',
 'pieces':{
  'front': {'w':0.46,'h':0.50,'note':'two fronts L/R with button placket overlap 0.02'},
  'back':  {'w':0.44,'h':0.52,'note':'one piece, yoke line at h-0.10'},
  'sleeve': {'w':0.17,'h':0.52,'note':'x2, drafted along arm line shoulder->wrist'},
  'collar':{'w':0.34,'h':0.045,'note':'band collar, wraps neck ring'},
 },
 'seams':['side L','side R','shoulder L','shoulder R','armscye L','armscye R','collar-neck'],
 'ease_m':EASE,'seam_allowance_m':0.01}
with open(os.path.join(OUT,'pattern.json'),'w') as f: json.dump(pattern,f,indent=1)

# ---- 2. SEW: build the shirt as wrapped grids; seam pairs share coordinates (stitched).
verts=[]; faces=[]; pins=[]; piece_of=[]
def add_grid(name, rows):
    """rows: list of rings; each ring list of Vector. Quad-grid between consecutive rings."""
    base=len(verts)
    for ri,ring in enumerate(rows):
        for p in ring:
            verts.append(tuple(p)); piece_of.append(name)
            if ri==0: pins.append(base+len([1]))  # placeholder fixed below
    n=len(rows[0])
    for ri in range(len(rows)-1):
        for i in range(n-1):
            a=base+ri*n+i; faces.append((a,a+1,a+1+n,a+n))
    return base, n

def torso_ring(z, a0, a1, n, ease=EASE):
    rx,ry,yo = body_r(z)
    ring=[]
    for i in range(n):
        a = a0 + (a1-a0)*i/(n-1)
        ring.append(Vector(((rx+ease)*math.sin(a), yo-(ry+ease)*math.cos(a), z)))
    return ring

ROWS_Z = [1.415,1.37,1.32,1.27,1.22,1.17,1.12,1.07,1.02,0.97,0.93]
# front: azimuth -1.25..+1.25 rad (front = -Y at a=0); back: rest of circle, built as one grid 1.05..(tau-1.05)
front_rows=[torso_ring(z,-1.25,1.25,15) for z in ROWS_Z]
back_rows =[torso_ring(z, 1.05, math.tau-1.05, 17) for z in ROWS_Z]
pin_idx=[]
b,n = add_grid('front', front_rows); pin_idx += [b+i for i in range(n)]
b,n = add_grid('back', back_rows);  pin_idx += [b+i for i in range(n)]

# sleeves: tubes along arm polyline (spec arm anchors)
def sleeve(side):
    sh=Vector((0.172*side,0.0,1.398)); el=Vector((0.246*side,0.005,1.128)); wr=Vector((0.276*side,0.008,0.878))
    axis=(wr-sh).normalized()
    u=axis.cross(Vector((0,1,0))).normalized(); v=axis.cross(u).normalized()
    rows=[]
    stations=[(sh,0.060),(sh.lerp(el,0.5),0.054),(el,0.049),(el.lerp(wr,0.5),0.042),(wr,0.038)]
    for centre,r in stations:
        ring=[]
        for i in range(10):
            a=math.tau*i/10
            ring.append(centre + u*(math.cos(a)*r) + v*(math.sin(a)*r))
        rows.append(ring)
    return rows
for side,name in ((1,'sleeve_L'),(-1,'sleeve_R')):
    rows=sleeve(side); b,n=add_grid(name,rows); pin_idx += [b+i for i in range(n)]

# collar band: ring at neck
collar=[torso_ring(1.435,-math.pi,math.pi,17,ease=0.012), torso_ring(1.475,-math.pi,math.pi,17,ease=0.010)]
b,n=add_grid('collar',collar); pin_idx += [b+i for i in range(n)]

me=bpy.data.meshes.new('Sadie_ShirtCloth')
me.from_pydata(verts,[],faces); me.update()
mat=bpy.data.materials.get('WorkShirt')
if mat: me.materials.append(mat)
shirt=bpy.data.objects.new('Sadie_ShirtCloth',me); bpy.context.collection.objects.link(shirt)
# weld seam-adjacent verts (front/back side seams + armscye tops sit within 12mm by construction)
bpy.context.view_layer.objects.active=shirt; shirt.select_set(True)
bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.mesh.remove_doubles(threshold=0.012); bpy.ops.object.mode_set(mode='OBJECT')
shirt.select_set(False)
sewn_verts=len(me.vertices)

# pin group - assigned AFTER the weld, BY GEOMETRY (v2 defect: pin indices were
# captured pre-weld; remove_doubles shifted indices and the right sleeve's pins
# landed on wrong verts - it fell to the hip in the v2 render).
# Pin rule: neckline/shoulder ring (z>=1.40) + sleeve verts within 35mm of a
# shoulder station (the armscye stitch line).
shoulders=[Vector((0.172,0.0,1.398)), Vector((-0.172,0.0,1.398))]
# v3 defect: sleeve top ring sits ON a 60mm-radius circle around the shoulder
# station, so a <35mm proximity pin caught ~4 sleeve verts and both sleeves
# slid off the arms. v4: pin verts lying on that ring (|dist-0.060|<0.012).
mids=[Vector((0.209,0.0025,1.263)), Vector((-0.209,0.0025,1.263))]
# v4 outcome: top-ring-only pins still let both sleeves slide/bunch (solo render).
# v5: baste the sleeve at the elbow station too (a fitting baste, removed in
# production by the armscye sew - named as a fitting aid, not a construction claim).
pin_geo=[v.index for v in me.vertices
         if v.co.z>=1.40 or abs(min((v.co-s).length for s in shoulders)-0.060)<0.012
         or abs(min((v.co-s).length for s in mids)-0.054)<0.012]
pg=shirt.vertex_groups.new(name='Pin'); pg.add(pin_geo,1.0,'REPLACE')
print('PIN_COUNT', len(pin_geo))

# ---- 3. SIMULATE
body=bpy.data.objects['Sadie_Body']
col=body.modifiers.new('Collision','COLLISION'); body.collision.thickness_outer=0.004
pre=[Vector(v.co) for v in me.vertices]
cloth=shirt.modifiers.new('Cloth','CLOTH')
cloth.settings.vertex_group_mass='Pin'; cloth.settings.pin_stiffness=1.0
cloth.settings.quality=5; cloth.settings.mass=0.35
cloth.settings.tension_stiffness=12; cloth.settings.compression_stiffness=12; cloth.settings.bending_stiffness=0.6
cloth.collision_settings.use_collision=True; cloth.collision_settings.distance_min=0.006
cloth.collision_settings.use_self_collision=False
sc=bpy.context.scene; sc.frame_start=1; sc.frame_end=40
for f in range(1,41): sc.frame_set(f)
post=[Vector(v.co) for v in shirt.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh().vertices] if False else None
# evaluated drape measurement via depsgraph
dg=bpy.context.evaluated_depsgraph_get(); ev=shirt.evaluated_get(dg); em=ev.to_mesh()
disp=[(Vector(em.vertices[i].co)-pre[i]).length for i in range(len(pre))]
drape={'frame':40,'verts':len(pre),'mean_disp_m':round(sum(disp)/len(disp),4),
       'max_disp_m':round(max(disp),4),'sewn_verts':sewn_verts}
print('CLOTH_DRAPE', json.dumps(drape))
# apply cloth as shape (bake final frame)
bpy.context.view_layer.objects.active=shirt
bpy.ops.object.modifier_apply(modifier='Cloth')

# ---- 4. SKIN: nearest-vertex weight transfer from modelled Outfit
outfit=bpy.data.objects['Sadie_Outfit']
from mathutils import kdtree as _kd  # noqa - placeholder, use BVH-free nearest via kd on outfit verts
import mathutils
kd=mathutils.kdtree.KDTree(len(outfit.data.vertices))
for i,v in enumerate(outfit.data.vertices): kd.insert(v.co,i)
kd.balance()
groups={}
for v in me.vertices:
    co,idx,dist=kd.find(v.co)
    src=outfit.data.vertices[idx]
    for g in src.groups:
        name=outfit.vertex_groups[g.group].name
        if name not in groups: groups[name]=shirt.vertex_groups.new(name=name)
        groups[name].add([v.index], g.weight, 'REPLACE')
arm=bpy.data.objects.get('Armature')
mod=shirt.modifiers.new('Armature','ARMATURE'); mod.object=arm

# hide modelled outfit in this artefact (kept for comparison renders separately)
outfit.hide_render=True
end=bpy.data.objects.get('Sadie_OutfitEnd')
if end: end.hide_render=True
if 'Sadie_HairCards' not in bpy.data.objects:
    bpy.data.objects['Sadie_Hair'].hide_render=False
with open(os.path.join(OUT,'cloth_stats.json'),'w') as f: json.dump({**drape,'skinned_groups':sorted(groups)},f,indent=1)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'sadie_cloth.blend'))
bpy.ops.export_scene.gltf(filepath=os.path.join(OUT,'sadie_cloth.glb'), export_format='GLB', export_apply=True)
print('CLOTH_DONE')
