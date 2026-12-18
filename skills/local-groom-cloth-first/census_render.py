"""Census + render for a lane-9 artefact blend. Args: <blendlabel> <outdir>
Assumes file already loaded (blender -b file.blend)."""
import bpy, json, os, sys, math
from mathutils import Vector
import mathutils
argv=sys.argv[sys.argv.index('--')+1:]
LABEL, OUT = argv[0], argv[1]; os.makedirs(OUT, exist_ok=True)
res={}
for name in ('Sadie_HairCards','Sadie_ShirtCloth','Sadie_Hair','Sadie_Outfit'):
    o=bpy.data.objects.get(name)
    if not o: continue
    d={'verts':len(o.data.vertices),'polys':len(o.data.polygons),'hidden_render':o.hide_render}
    if name=='Sadie_HairCards':
        uv=o.data.uv_layers.active.data
        npoly=len(o.data.polygons)
        bad=0; cards=set(); clumps=set()
        ca=o.data.attributes.get('card_id'); cl=o.data.attributes.get('clump_id')
        if ca:
            from collections import defaultdict
            minv={}
            for vtx in o.data.vertices:
                cid=ca.data[vtx.index].value
                # vertex uv: find a loop using this vertex
            for p in o.data.polygons:
                for li in p.loop_indices:
                    vid=o.data.loops[li].vertex_index
                    cid=ca.data[vid].value
                    y=uv[li].uv.y
                    if cid not in minv or y<minv[cid]: minv[cid]=y
            bad=sum(1 for cid,y in minv.items() if y>0.01)  # cards whose root v != 0
        if ca: cards={a.value for a in ca.data}
        if cl: clumps={a.value for a in cl.data}
        d.update({'cards':len(cards),'clumps':len(clumps),'rootless_polys':bad,
                  'zmin':round(min(v.co.z for v in o.data.vertices),3),
                  'zmax':round(max(v.co.z for v in o.data.vertices),3)})
    if name=='Sadie_ShirtCloth':
        body=bpy.data.objects['Sadie_Body']
        kd=mathutils.kdtree.KDTree(len(body.data.vertices))
        for i,v in enumerate(body.data.vertices): kd.insert(v.co,i)
        kd.balance()
        dists=[kd.find(v.co)[2] for v in o.data.vertices]
        dists_s=sorted(dists)
        d.update({'zmin':round(min(v.co.z for v in o.data.vertices),3),
                  'body_dist_p5':round(dists_s[len(dists)//20],4),
                  'body_dist_median':round(dists_s[len(dists)//2],4),
                  'verts_within_2mm_of_body':sum(1 for x in dists if x<0.002),
                  'verts_over_80mm_from_body':sum(1 for x in dists if x>0.08)})
    res[name]=d
print('CENSUS', json.dumps(res))
with open(os.path.join(OUT, f'census_{LABEL}.json'),'w') as f: json.dump(res,f,indent=1)

# ---- renders (EEVEE, construction class)
sc=bpy.context.scene
sc.render.engine='BLENDER_EEVEE'
sc.render.resolution_x=640; sc.render.resolution_y=800
sc.eevee.taa_render_samples=16
world=bpy.data.worlds.get('World') or bpy.data.worlds.new('World')
sc.world=world; world.use_nodes=True
world.node_tree.nodes['Background'].inputs[0].default_value=(0.85,0.85,0.85,1)
world.node_tree.nodes['Background'].inputs[1].default_value=1.0
cam=bpy.data.objects.get('LaneCam')
if not cam:
    cd=bpy.data.cameras.new('LaneCam'); cam=bpy.data.objects.new('LaneCam',cd); sc.collection.objects.link(cam)
sc.camera=cam
sun=bpy.data.objects.get('LaneSun')
if not sun:
    sd=bpy.data.lights.new('LaneSun','SUN'); sun=bpy.data.objects.new('LaneSun',sd); sc.collection.objects.link(sun)
sun.rotation_euler=(math.radians(50),0,math.radians(30)); sun.data.energy=3.0
def shot(name, loc, look, lens=50):
    cam.location=loc; cam.data.lens=lens
    d=(Vector(look)-Vector(loc)).to_track_quat('-Z','Y'); cam.rotation_euler=d.to_euler()
    sc.render.filepath=os.path.join(OUT, f'{LABEL}_{name}.png')
    bpy.ops.render.render(write_still=True)
shot('full', (0.0,-1.55,0.95),(0,0,0.9))
shot('head', (0.28,-0.52,1.62),(0,-0.01,1.55), 70)
print('RENDER_DONE')
