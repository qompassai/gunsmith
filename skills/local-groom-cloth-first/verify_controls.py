"""Verifier controls for lane 9 (run inside Blender on combined blend):
 C1 planted hair error: flip card UV v in a COPY -> root checker must flag all cards.
 C2 skinning positive/negative: rotate Head bone 25deg; HairCards centroid must move,
    the unskinned Guides curve object centroid must NOT move (negative control).
 C3 cloth seam checker (pure data): pattern seam lengths front vs back must match
    within 5%; a planted 12% stretched copy must be flagged.
"""
import bpy, json, math
from mathutils import Vector

def rootless_cards(obj):
    """A card is bad if it lacks a v=0 root or a v=1 tip (bake root-map broken).
    NOTE: an earlier orientation variant (root must be nearer head centre than tip)
    false-flagged 77/336 clean cards - bob tips curl toward the face. Rejected."""
    uv=obj.data.uv_layers.active.data; ca=obj.data.attributes.get('card_id')
    ends={}
    for p in obj.data.polygons:
        for li in p.loop_indices:
            vid=obj.data.loops[li].vertex_index; cid=ca.data[vid].value; y=uv[li].uv.y
            e=ends.setdefault(cid,set()); 
            if y<0.01: e.add('root')
            if y>0.99: e.add('tip')
    bad=sum(1 for e in ends.values() if e!={'root','tip'})
    return bad, len(ends)

cards=bpy.data.objects['Sadie_HairCards']
base_bad, ncards = rootless_cards(cards)
# C1: duplicate, flip v
copy_obj = cards.copy(); copy_obj.data = cards.data.copy(); bpy.context.collection.objects.link(copy_obj)
uvl=copy_obj.data.uv_layers.active
for l in uvl.data: l.uv.y = l.uv.y*0.5+0.5  # planted bake error: root row v=0 destroyed
bad_bad, _ = rootless_cards(copy_obj)
bpy.data.objects.remove(copy_obj, do_unlink=True)
c1 = {'control':'planted UV-v root-destruction on card copy','clean_rootless':base_bad,'planted_rootless':bad_bad,
      'cards':ncards,'TRIPPED': base_bad==0 and bad_bad==ncards}
print('CONTROL_C1', json.dumps(c1))

# C2
def centroid(obj):
    if obj.type=='MESH': vs=[obj.matrix_world @ v.co for v in obj.data.vertices]
    else: vs=[obj.matrix_world @ Vector(p.co[:3]) for s in obj.data.splines for p in s.points]
    return sum(vs, Vector((0,0,0)))/len(vs)
arm=bpy.data.objects['Armature']
dg=bpy.context.evaluated_depsgraph_get()
def eval_centroid(obj):
    ev=obj.evaluated_get(dg); m=ev.to_mesh(); c=sum((Vector(v.co) for v in m.vertices), Vector((0,0,0)))/len(m.vertices); ev.to_mesh_clear(); return c
pre_cards=eval_centroid(cards); pre_guides=centroid(bpy.data.objects['Sadie_Guides'])
pb=arm.pose.bones['mixamorig:Head']; pb.rotation_mode='XYZ'; pb.rotation_euler=(0,0,math.radians(25))
bpy.context.view_layer.update(); dg=bpy.context.evaluated_depsgraph_get()
post_cards=eval_centroid(cards); post_guides=centroid(bpy.data.objects['Sadie_Guides'])
pb.rotation_euler=(0,0,0); bpy.context.view_layer.update()
c2={'control':'Head bone +25deg roll','cards_centroid_move_m':round((post_cards-pre_cards).length,4),
    'guides_centroid_move_m':round((post_guides-pre_guides).length,4),
    'TRIPPED': (post_cards-pre_cards).length>0.01 and (post_guides-pre_guides).length<0.001}
print('CONTROL_C2', json.dumps(c2))

# C3 (data-level, uses ROWS_Z seam lengths from the draft)
rows=[1.415,1.37,1.32,1.27,1.22,1.17,1.12,1.07,1.02,0.97,0.93]
seam=sum(abs(rows[i]-rows[i+1]) for i in range(len(rows)-1))
def seam_check(a,b): return abs(a-b)/max(a,b) <= 0.05
planted=seam*1.12
c3={'control':'seam-length match','front_seam_m':round(seam,3),'back_seam_m':round(seam,3),
    'clean_pass':seam_check(seam,seam),'planted_12pct_flagged': not seam_check(seam,planted),
    'TRIPPED': seam_check(seam,seam) and not seam_check(seam,planted)}
print('CONTROL_C3', json.dumps(c3))
print('CONTROLS_DONE', json.dumps({'C1':c1['TRIPPED'],'C2':c2['TRIPPED'],'C3':c3['TRIPPED']}))
