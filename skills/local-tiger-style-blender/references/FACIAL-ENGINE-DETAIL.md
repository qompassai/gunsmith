# FACIAL-ENGINE-DETAIL — per-engine tables, packages, brokers, RE notes

Detail file for `FACIAL-RIGGING.md`. Open when the main document's
condensed engine sections are not enough: morph-channel API tables, the
full ARKit-52 name list, bundled-package facts, agent-broker routes
(Seahawk, tackle, Blender Lab MCP), and RE-study/adoption notes.
Evidence tags ([S]/[R]/[E]/[A]/[U]) are defined in `FACIAL-RIGGING.md`.
Findings date from the 2026-11-02 Leg 0 programme and its verification
finish unless a later date is given; version basis is in the main
document.

## Blender detail

- **No first-party ARKit table.** A full-text search of the installed
  5.2.3 Python tree (`/usr/share/blender/5.2/scripts/`, gone with the
  Arch build) for `EyeBlinkLeft`, `ARKit`, `arkit` returned no file
  (2026-11-02). The compiled core was not searched; a name table would
  ship as Python or data.
- **Rigify face naming (sample metarig).** Eye `eye.L`; lids
  `lid1.T.L … lid4.T.L` (top), `lid1.B.L … lid4.B.L` (bottom); rigify
  types `face.skin_eye` and `skin.stretchy_chain`
  [S skin_eye.py:676-737, :741, :748]. `face.skin_eye` "manages two
  child eyelid chains" that "must connect at their ends using T/B
  symmetry" [S skin_eye.py:35-37].
- **Corrective shape keys driven by bones** is a common pattern [A]
  (Azoth gap G25 from the 5.2 manual); its mechanics are [U]. Rigify
  itself drives constraint influences with drivers
  [S skin_eye.py:230-231, :342-355].
- **Shape-key API table** (5.2.3 UI source, properties_data_mesh.py):

  | Concept | Term / API | Evidence |
  |---|---|---|
  | Clear, retime | `object.shape_key_clear` (relative), `object.shape_key_retime` (absolute) | [S :369-372] |
  | Container | `Key` datablock: `ob.data.shape_keys` | [S :268] |
  | Create, remove, reorder | `object.shape_key_add(from_mix=False)`, `object.shape_key_remove`, `object.shape_key_move` | [S :333-334, :350-351] |
  | Mode | `use_relative` | [S :278, :356] |
  | One morph | `ShapeKey` ("key block") | [S :269] |
  | Ordered list | `mesh.shape_keys.key_blocks` | [S :268, :329] |
  | Pin, edit-mode preview | `show_only_shape_key`, `use_shape_key_edit_mode` | [S :365-366] |
  | Rest key | Index 0, the Basis (no value slider) | [S :279] |

- **GUI/agent routes.** No brokered GUI route for Blender;
  weight-painting and sculpting shape keys by hand are GUI-only human
  work, and an agent's substitute is a deterministic bpy script.
  Seahawk fronts Unreal only. The official Blender Lab MCP (IDEA-0084)
  is a consumed upstream in lumen's orbit — never a new estate server,
  never merged into `custom.blender`; Azoth read its add-on as an
  unauthenticated localhost socket (port 9876) that `exec`s received
  code [A] and ruled it GUI-lab only, never for agents [A].

- **glTF export parameters** (verified, io_scene_gltf2/__init__.py):
  - `export_apply` default False, warns "prevents exporting shape
    keys" — **never apply modifiers on a face export** [:679-684].
  - `export_frame_step` default 1, range 1–120; >1 can skip a blink's
    closed frame [:704-710].
  - `export_morph` True [:939-943]; `export_morph_animation` True
    [:957-961]; `export_morph_normal` True [:945-949];
    `export_morph_tangent` False [:951-955].
  - `export_morph_reset_sk_data` True: "Reset shape keys between each
    action exported" [:963-970].
  - `export_optimize_animation_size` True: "removing duplicate
    keyframes" [:797-803].
  - `export_try_sparse_sk` True, applied per array [:979-984;
    exp/accessors.py:121-126].

## Unity detail (Editor 6000.6.6f1)

7000.0.0a10 was installed but alpha, not a target (2026-11-02).
Unity CLI 1.0.0-beta.13 (brief; not re-run then).

- **Bundled packages, not installed.** The Editor distribution bundles
  AR Foundation 6.6.2 (`com.unity.xr.arfoundation-6.6.2.tgz`, face
  tracking: `ARFace`, `ARFaceManager`, `XRFaceBlendShape`) and 2D
  Animation 16.0.1 (`com.unity.2d.animation-16.0.1.tgz`, Sprite Swap
  via Sprite Library) under
  `~/Unity/Hub/Editor/6000.6.6f1/Editor/Data/Resources/PackageManager/Editor/`
  [S]. Neither was in the strobe project's manifest, and no primo
  project was known to have either installed (2026-11-02).
- **Humanoid slots.** `HumanBodyBones.LeftEye` = 21, `RightEye` = 22,
  `Jaw` = 23 [S AnimationModule.xml:5389-5424; R Probe 3]. Humanoid
  needs a configured Avatar in T-stance [A]. FBX importer default skin
  weights are 4 bones [A]; `SkinQuality` enum (`Bone1`, `Bone2`,
  `Bone4`, `Auto`) verified [S CoreModule.xml:57132-57156]; keep a lid
  rig within 4 influences per vertex or the importer drops weights [A].
- **Constraints.** `UnityEngine.Animations.RotationConstraint`
  (`GetSource`, `SetSources`, …) exists [S AnimationModule.xml:3000-3029]
  and can couple lid bones to eye bones (the Rigify lid-follow idea)
  without scripting. `LookAtConstraint`: "Constrains the orientation
  of a GameObject based on the position of one or more sources"
  [S AnimationModule.xml:2339-2343].
- **Blendshape API table:**

  | Concept | Term / API | Evidence |
  |---|---|---|
  | Count | `Mesh.blendShapeCount` | [S CoreModule.xml:57123] |
  | Import switches | `ModelImporter.importBlendShapes`, `importBlendShapeNormals`, `importBlendShapeDeformPercent` | [S UnityEditor.CoreModule.xml:36368-36383]; normals need FBX smoothing groups [A] |
  | In-between frames | `Mesh.AddBlendShapeFrame(name, frameWeight, …)` | [R Probe 3]; [S CoreModule.xml:26549] |
  | Names | `Mesh.GetBlendShapeName(index)` | [R Probe 3]; [S CoreModule.xml:26743] |
  | Set weight | `SkinnedMeshRenderer.SetBlendShapeWeight(int, float)`, 0–100 | [S CoreModule.xml:57120-57125; R Probe 3] |

- **Agent routes.** `custom.unity` connector (brief facts, not
  inspected 2026-11-02) uses the unity CLI at `~/.local/bin/unity` and
  Editor batchmode; batchmode can crash in its shutdown path, so judge
  runs by logs and output files, never exit code alone. Capture per
  run: Editor version, project path (scratch copy), argv, log path,
  output sha256, log sentinel. Inspector slider-scrubbing is GUI-only
  human work; the agent substitute is a batchmode `-executeMethod`
  census writing JSON (script in `FACIAL-CENSUS-SCRIPTS.md`).
- **tackle (IDEA-0003)**, the live game-editor broker MCP (Unity
  backend first): rmcp, authenticated WS on 9770, read-only tools [A];
  no facial tool in Azoth's listing [A]. A blendshape-census tool would
  be an add-on to tackle; that recommendation belongs to the
  MCP-recommendations leg.
- **Unity MCP.** Unity deprecated the in-Editor MCP server; `unity mcp`
  in the CLI replaces it [A]. Never run `unity mcp configure` on primo
  outside staging — it writes agent configs [A].

## Unreal Engine detail (5.8.0 source at `/opt/Unreal`)

Upstream latest was 5.8.4 [A, 2026-11-02]. The Unreal MCP plugin is
Experimental [A].

- **ARKit-52 canonical list** — `EARFaceBlendShape`
  [S Engine/Source/Runtime/AugmentedReality/Public/ARTrackable.h:261-335],
  counted exactly 52 from lines 265-322, source order:

  | Group | Count | Names |
  |---|---|---|
  | Brow | 5 | BrowDownLeft, BrowDownRight, BrowInnerUp, BrowOuterUpLeft, BrowOuterUpRight |
  | Cheek | 3 | CheekPuff, CheekSquintLeft, CheekSquintRight |
  | Eye (left) | 7 | EyeBlinkLeft, EyeLookDownLeft, EyeLookInLeft, EyeLookOutLeft, EyeLookUpLeft, EyeSquintLeft, EyeWideLeft |
  | Eye (right) | 7 | EyeBlinkRight, EyeLookDownRight, EyeLookInRight, EyeLookOutRight, EyeLookUpRight, EyeSquintRight, EyeWideRight |
  | Jaw | 4 | JawForward, JawLeft, JawRight, JawOpen |
  | Mouth | 23 | MouthClose, MouthFunnel, MouthPucker, MouthLeft, MouthRight, MouthSmileLeft/Right, MouthFrownLeft/Right, MouthDimpleLeft/Right, MouthStretchLeft/Right, MouthRollLower/Upper, MouthShrugLower/Upper, MouthPressLeft/Right, MouthLowerDownLeft/Right, MouthUpperUpLeft/Right |
  | Nose | 2 | NoseSneerLeft, NoseSneerRight |
  | Tongue | 1 | TongueOut |

  Consumption: `UARFaceGeometry::GetBlendShapeValue(EARFaceBlendShape)`,
  `GetBlendShapes()` (`TMap<EARFaceBlendShape,float>`),
  `GetLocalSpaceEyeTransform(EAREye)`, `LookAtTarget`
  [S :344, :360-379]. (Nine head/eye rotation curves follow the 52
  and mirroring swaps Left/Right — main document.)
- **Plugin.** `AppleARKitFaceSupport`: "Support for Apple's face
  tracking features", `EnabledByDefault: false`,
  `SupportedPrograms: ["LiveLinkHub"]`, Linux among target platforms
  [S Engine/Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/AppleARKitFaceSupport.uplugin:5-27].
- **Retargeting.** Live Link curve → morph-target name matching is
  verified at the curve layer: `MorphTargetCurve` animation curves
  [S AnimCurveTypes.h:32] are collected by name into
  `TMap<FName, float>` and applied to the component
  [S AnimInstanceProxy.cpp:3597-3625; SkeletalMeshComponent.cpp:3383-3405],
  so a curve drives the morph target of the same name. The MetaHuman
  ARKit mapping pose asset and Live Link Face *app* details are [U].
- **Bones / Control Rig / MetaHuman.** Faces mix bones (jaw, eyes,
  head), morphs (skin), and Control Rig (animator's control board).
  Control Rig Python scripting needs an explicit context [A]; IK Rig
  and the retargeter use an op stack and are scriptable [A]. The
  MetaHuman plugin family is installed, including MetaHumanAnimator
  DNA utilities (`IDNAReader`, `DNAUtilities.h`) and MetaHumanLiveLink
  `LiveLinkFaceSource` [S Engine/Plugins/MetaHuman/]; facial-rig
  internals are [U] (DNA payloads are binary content).
- **Morph-target API table:**

  | Concept | Term / API | Evidence |
  |---|---|---|
  | ARKit-keyed map | `TMap<EARFaceBlendShape, float>` (`FARBlendShapeMap`) | [S ARTrackable.h:344] |
  | Curves → morphs | Anim curve ↔ morph target name match | [S AnimCurveTypes.h:32; AnimInstanceProxy.cpp:3597-3625] |
  | FBX import | `bImportMorphTargets`, "True to import morph target meshes from the FBX file" | [S FbxSkeletalMeshImportData.h:89-91] |
  | One morph | Morph target (`UMorphTarget`) on a Skeletal Mesh | [R Probe 4]; [S Animation/MorphTarget.h:227] |
  | Pose Asset | `UPoseAsset`, "Pose Asset that can be blended by weight of curves" | [S PoseAsset.h:311-315] |
  | Set at runtime | `SetMorphTarget(Name, Value)` | [R Probe 4]; [S SkeletalMeshComponent.h:1347] |

- **Seahawk (agent route to a running Editor).** A gatekeeper: look
  before acting, every action checked, every call in an append-only op
  log. Deployment facts read 2026-11-02 from
  `~/.config/seahawk/seahawk.toml` (0600; token values under `[server]`
  exist and are never reproduced): acquisition enabled, quarantine
  `~/.local/share/seahawk-quarantine`; downstream
  `http://127.0.0.1:8123/mcp`, timeout 30 s; oplog
  `~/.local/share/seahawk/oplog.jsonl`. The Unreal MCP plugin's
  documented default port is 8000 [A], so the Editor must be started
  on 8123; Seahawk does not start the Editor (no Editor path/launch
  string in its binary; `seahawk_surface` connects downstream on
  demand, `seahawk_status` does not) [S ~/.local/bin/seahawk strings,
  2026-11-02].
- **Seahawk facial workflow**, in dependency order: `gui.observe`
  (capture Skeletal Mesh editor + morph preview) → `gui.ground`
  (resolve the `EyeBlinkLeft` slider) → `gui.act_verified` (set 1.0,
  re-observe, compare — the second capture is the verification) → op
  log row is the record. Execute-class actions (Python in the Editor)
  are denied unless `decide()` allows; lab-only, scratch project only.
  Prefer the headless `-run=pythonscript` census for listing/measuring;
  GUI only to *see* a blink, never to measure one.
- **Op log** fields: `args_bytes`, `args_sha256`, `class`,
  `downstream_ms`, `error`, `outcome`, `seq`, `tool`, `ts`. Arguments
  are logged as sha256, not plain text. Observed tools:
  `seahawk_acquire` (ok), `seahawk_status`
  (`refused:seahawk_unauthorized`, `missing_token`). Wire names
  verified from the binary: `seahawk_acquire`, `seahawk_oplog`,
  `seahawk_status`, `seahawk_surface`, brokered `gui.observe`,
  `gui.ground`, `gui.act_verified`, `code.feedback` (8 curated tools);
  downstream Unreal tool names are enumerated at connect time, not
  fixed. Unreal MCP lab rules [A]: analytics off; never
  `GenerateClientConfig` into a repo; no auth layer, so loopback and
  lab-only; serial game-thread execution.

## RE study and adoption notes

- **Blender.** The estate does not RE Blender games (not a game
  runtime). Phase 1 covers seven classes — Ren'Py, RPG Maker MV,
  Unity IL2CPP, Unity Mono, Godot, GameMaker, Electron — none Blender
  [E PHASE1-REPORT]. Blender's role is lumen's mesh/rig side; Torogao
  references rigs by id and never embeds them [E UNIFIED-ENGINE-MAP
  §5]. Study target: Rigify `face.skin_eye`, read statically (D-457).
  Transfer honesty: channel separation (aperture ≠ gaze ≠ iris scale)
  transfers directly to a 2D-part rig as parameters; the sphere
  surface only by analogy (arc lid path + clip mask, no surface
  constraint).
- **Unity.** `SpriteMask`'s sorting-range model is the clearest 2D
  precedent for Torogao's clip-plus-order primitive. Hypnosis Master
  (Unity IL2CPP) ships in encrypted bundles: face mechanics
  **unmeasured**, a recorded negative [E PHASE1] — do not invent its
  face behaviour for any parity gate (D-470). RJ318915 (Unity Mono)
  shows face-first progression via `eyeLv0–4` materials plus a slider
  [E PHASE1; UNIFIED-ENGINE-MAP §6 slice 4]; Torogao adopts the
  tier→expression binding (slice 4, D-221). The whole-eye swap is also
  the cleanest construction for extreme eye states ("Hard swap");
  tier swap is measured, blink use is adaptation. Transfer: swap and
  mask direct (2D in both); look-at weights analogy (head/eye weight
  split → parameter-coupling table; Torogao has no IK pass).
- **Unreal.** No Unreal games studied; no UE class in Phase 1
  [E PHASE1-REPORT]; no UE-specific fathom tooling [A]. Adopt the
  ARKit-52 names as Torogao face-parameter vocabulary plus the
  nine-curve split, feeding the §G4 `rig_set_expression` seam and
  slice 4 tier→expression ids; a rig declares which of the 52 it
  implements so `project_validate` can report missing blink/look
  channels. Whether Apple's identifiers may be used as parameter names
  is a naming/licensing question for Pax/Owner — flagged, not ruled.
  Adapt `EARFaceTrackingDirection` as an explicit mirror flag on
  imported face-performance data. Study target: engine source, static
  (D-457). Transfer: vocabulary and channel separation direct; morph
  semantics analogy (2D keyforms per channel).
