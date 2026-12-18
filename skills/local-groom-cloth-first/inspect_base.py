import bpy, json, sys
out={}
out['objects']=[]
for o in bpy.data.objects:
    d={'name':o.name,'type':o.type}
    if o.type=='MESH':
        d['verts']=len(o.data.vertices); d['polys']=len(o.data.polygons)
        d['materials']=[m.name if m else None for m in o.data.materials]
        d['vgroups']=[g.name for g in o.vertex_groups][:20]
        d['mods']=[(m.name,m.type) for m in o.modifiers]
        import mathutils
        bb=[o.matrix_world @ mathutils.Vector(c) for c in o.bound_box]
        d['zmin']=round(min(v.z for v in bb),3); d['zmax']=round(max(v.z for v in bb),3)
    if o.type=='ARMATURE':
        d['bones']=[b.name for b in o.data.bones]
    out['objects'].append(d)
print(json.dumps(out,indent=1))
