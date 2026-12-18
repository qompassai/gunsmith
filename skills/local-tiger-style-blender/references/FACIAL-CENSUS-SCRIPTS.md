# FACIAL-CENSUS-SCRIPTS — headless facial censuses (Blender, Unity, Unreal)

Detail file for `FACIAL-RIGGING.md`: the three census procedures
(2026-11-02, run-verified where tagged), with Blender paths updated to
the current primo build. Open when running or adapting a shape-key /
blendshape / morph-target census. Evidence tags are defined in
`FACIAL-RIGGING.md`; canonical Blender argv and banned flags live in
the skill `SKILL.md` and win over anything here.

## Blender — shape-key census

Blender binary: the estate full build at primo
`/opt/Blender/bin/blender` (source @ v5.3.0, IK-load-clean, the
`custom.blender` connector pin; qualified 2026-12-16 under AN1 —
see `TOOLCHAIN-DESCRIPTOR.md` in this skill's references). The
Arch build and official builds the original procedure named no
longer exist on primo.

Plain version: you will run Blender with no window, give it a small Python
script, and read one JSON line it prints. Three habits keep this safe and
honest:

- `-Y`: never auto-run scripts embedded in a file (a `.blend` is executable
  content).
- `--factory-startup`: ignore your personal settings.
- `timeout`: stop it if it hangs.

Mechanism: `-b` runs without UI, arguments execute left to right,
`--python-exit-code 1` makes a Python exception exit 1 instead of 0
[A, measured on 5.2.3], and everything after `--` belongs to your
script. The flag set ran clean in the verification finish
[R VERIFY-facial-runs.md Probe 1].

**1. Check the version.** Expect `Blender 5.3.0`.

```bash
/opt/Blender/bin/blender --version
```

**2. Census the shape keys of a GLB.** Save as `~/scratch/facial/sk_census.py`:

```python
import json, sys
import bpy

path = sys.argv[sys.argv.index("--") + 1]
bpy.ops.import_scene.gltf(filepath=path)  # operator id [R VERIFY-facial-runs.md Probe 1]
out = []
for ob in sorted(bpy.data.objects, key=lambda o: o.name):
    keys = ob.data.shape_keys if ob.type == 'MESH' else None
    if keys is None:
        continue
    basis = keys.key_blocks[0]
    for kb in keys.key_blocks[1:]:
        rel = kb.relative_key or basis
        peak = max(((p.co - q.co).length for p, q in zip(kb.data, rel.data)), default=0.0)
        out.append({"object": ob.name, "key": kb.name, "relative_to": rel.name,
                    "slider_min": kb.slider_min, "slider_max": kb.slider_max,
                    "vertex_group": kb.vertex_group, "peak_delta": round(peak, 6)})
print("SK_CENSUS " + json.dumps(out, sort_keys=True))
print("OK sk_census")
```

```bash
timeout --kill-after=10s 120s /opt/Blender/bin/blender -b -Y \
  --factory-startup --offline-mode -noaudio -t 2 --python-exit-code 1 \
  -P ~/scratch/facial/sk_census.py -- /abs/path/model.glb \
  > ~/scratch/facial/sk_census.log 2>&1; echo "exit=$?"
```

To verify it worked, check all three:

- `exit=0`;
- `grep -c '^OK sk_census$' ~/scratch/facial/sk_census.log` prints 1;
- `grep '^SK_CENSUS ' … | cut -c11- | jq length` prints the key count.

To read the result, look at the blink keys (`EyeBlinkLeft/Right`). A key
whose `peak_delta` is smaller than the open eye's height cannot close the
eye. That is a **lid under-travel** finding, made before any render. The
attributes `kb.data`, `p.co`, and `kb.slider_min/max` are verified in UI
code [S properties_data_mesh.py:287-291]; the `.data[].co` access is
[R VERIFY-facial-runs.md Probe 1] (peak deltas computed for all 28 keys).

**3. Look at the reference eye rig (optional).** Read
`skin_eye.py` in the 5.3.0 tree's Rigify add-on
(`addons_core/rigify/rigs/face/skin_eye.py` under the build's scripts
directory). In the 5.2.3 source, lines 126-139, 221-227, 318-355, and
387-394 were the whole eye mechanism; re-verify line numbers on
5.3.0. Generating a Rigify metarig headless is designed, not run
(UNVERIFIED register in `FACIAL-RIGGING.md`); it crashed rc 139 on
the old Arch build and passed on the official 5.2.3 build [A].

## Unity — blendshape census

Plain version: you will copy a Unity project to a scratch folder, add one
small C# file, and run the Editor with no window. It writes a JSON file
listing every blendshape.

Mechanism: `-batchmode` runs without UI, `-executeMethod` calls a static
method, and `-logFile` keeps the log. `-quit` can hang, so you wrap
everything in `timeout`. These flags come from Azoth's citations of the
6000.6 manual [A]; they were run in the verification finish [R
VERIFY-facial-runs.md Probe 3].

**1. Check the Editor exists.** The data directory is verified [S]; the
binary path is [R VERIFY-facial-runs.md Probe 3] (the binary at that path
ran all three batchmode invocations).

```bash
ls ~/Unity/Hub/Editor/6000.6.6f1/Editor/
```

**2. Add the census script** at
`<scratch-project>/Assets/Editor/FaceCensus.cs`:

```csharp
using System.IO; using System.Linq; using UnityEditor; using UnityEngine;
public static class FaceCensus {
  public static void Run() {
    var rows = AssetDatabase.FindAssets("t:Mesh").Select(AssetDatabase.GUIDToAssetPath)
      .OrderBy(p => p).SelectMany(p => AssetDatabase.LoadAllAssetsAtPath(p).OfType<Mesh>()
      .SelectMany(m => Enumerable.Range(0, m.blendShapeCount)
        .Select(i => $"{p}\t{m.name}\t{i}\t{m.GetBlendShapeName(i)}")));
    File.WriteAllLines("/abs/scratch/facial/unity_census.tsv", rows);
    Debug.Log("OK face_census");
  }
}
```

The result is sorted, because `FindAssets` order is not guaranteed [A].

**3. Run it.**

```bash
timeout --kill-after=30s 900s ~/Unity/Hub/Editor/6000.6.6f1/Editor/Unity \
  -batchmode -nographics -projectPath /abs/scratch/proj-copy \
  -executeMethod FaceCensus.Run -logFile /abs/scratch/facial/unity.log -quit; echo "exit=$?"
```

To verify it worked, check both: `grep -c 'OK face_census'
/abs/scratch/facial/unity.log` is ≥ 1, and the TSV exists and is non-empty.
A non-zero exit *with* both present is a shutdown crash, not a census
failure. Caveat [R VERIFY-facial-runs.md Probe 3]: on a project with no
blendshape-bearing mesh the census completes (`OK face_census`) with a
0-byte TSV — "non-empty" holds only when such a mesh exists.

## Unreal Engine — morph-target census

Plain version: you can do two useful things today without opening the
Editor. First, read the canonical list of 52 face channels straight from
the source tree. Second, run a headless Python script that lists a
character's morph targets.

**1. Read and count the ARKit channels.** This needs no engine run. Expect
`52`.

```bash
sed -n '265,322p' /opt/Unreal/Engine/Source/Runtime/AugmentedReality/Public/ARTrackable.h \
  | grep -cE '^\s+[A-Z][A-Za-z]+,$'
```

The line numbers are for primo's 5.8.0 tree. If the count is not 52, the
file changed: read lines 261-335 by eye.

**2. Run a headless morph census.** Flags are per Azoth's 5.8 doc citations
[A]; the Python API names are [R VERIFY-facial-runs.md Probe 4]. Save as
`~/scratch/facial/ue_morph_census.py`:

```python
import json
import unreal

paths = sorted(unreal.EditorAssetLibrary.list_assets("/Game", recursive=True))
rows = []
for p in paths:
    asset = unreal.EditorAssetLibrary.load_asset(p)
    if isinstance(asset, unreal.SkeletalMesh):
        names = sorted(str(n) for n in asset.get_all_morph_target_names())  # [R VERIFY-facial-runs.md Probe 4]
        rows.append({"asset": p, "morphs": names})
unreal.log("UE_MORPH_CENSUS " + json.dumps(rows, sort_keys=True))
unreal.log("OK ue_morph_census")
```

```bash
timeout --kill-after=60s 1800s /opt/Unreal/Engine/Binaries/Linux/UnrealEditor-Cmd \
  /abs/scratch/ProjCopy/ProjCopy.uproject -run=pythonscript \
  -script=/home/phaedrus/scratch/facial/ue_morph_census.py \
  -nullrhi -unattended -stdout -abslog=/abs/scratch/facial/ue.log; echo "exit=$?"
```

To verify it worked, check `grep -c 'OK ue_morph_census'
/abs/scratch/facial/ue.log` ≥ 1. The census and supplementary runs both
exited 0 [R VERIFY-facial-runs.md Probe 4], but judge by the log line
regardless. Run only on a scratch *copy*: before launch, enumerate any
`Content/Python/init_unreal.py`, which auto-runs [A] (engine-plugin
auto-run corroborated [R VERIFY-facial-runs.md Probe 4]).
