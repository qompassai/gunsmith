# Source materials & texture repair — diagnosis reference (M-4 annex)

The rung's materials half: VTF/VMT diagnosis-and-repair
discipline for Source models, codified 2026-11-30 from the
PteJack/SFM study programme's Wave 3 extraction records
(`~/workspace/ptejack-sfm-tutorials-20261129/extractions/`).
Per-flag VMT spellings are config and live in the extraction
records; this reference carries the *diagnosis law* — the
order in which a Source material symptom is worked. Bloch:
SFW mechanism; provenance per row.

## The three laws

1. **First-found wins (A-8, A-22, A-32).** Source resolves a
   material by search order over the game folders in
   `gameinfo.txt` SearchPaths. A symptom is usually not a
   broken file but the *wrong copy found first*. Control the
   order, or own the folder.
2. **The console names the path (A-17, A-18).** A missing
   material/model is a path/name resolution failure that SFM's
   console reports exactly (path + filename it requires).
   Diagnose from a **cold session, no map loaded**: SFM caches
   model/material errors for the whole session, so a diagnosis
   inside the session that first showed the error reads the
   cache, not the files. Fix order: path first, then names,
   then restart to clear the cache. Each material's VMT→VTF
   chain resolves independently — a partial fix is progress
   evidence, not a new fault.
3. **Opacity is declared at compile time (A-11).** A model
   whose textures carry alpha and whose VMTs use
   `$translucent`/`$alphatest` renders as glass unless the QC
   declares `$mostlyopaque`. The cure is on the model side
   (decompile → add `$mostlyopaque` → recompile), not in the
   VMTs. (Community caveat, labelled as such in A-11's record:
   genuinely transparent materials may still mishandle ambient
   occlusion in SFM; per-material `$ambientocclusion 0` is the
   quoted workaround — discussion content, not guide text.)

## Symptom table

| Symptom | Cause class | Fix | Record |
|---|---|---|---|
| Whole model checkerboarded (purple/black) | VMTs installed one folder too deep; console names the wanted path | Move VMTs to the exact named path | A-17 |
| Still checkerboarded after path fix | VMTs misnamed → the VTF names they call for don't match shipped files | Rename VMTs to the called-for names; move/rename VTFs to match | A-17 |
| Still checkerboarded, files verified on disk | Session error cache | Restart SFM (cold session) | A-17 |
| Model is bones only / invisible geometry | Model-file resolution failure, same console procedure | A-18's procedure (A-17's applied to model files) | A-18 |
| Ported model renders see-through | Alpha textures + `$translucent`/`$alphatest` VMTs, QC lacks `$mostlyopaque` | Add `$mostlyopaque` to the QC, recompile (step order outstanding — see below) | A-11 |
| Workshop "fixed" materials have no effect | Stock SearchPaths rank the game folder above `workshop`; the broken original is found first | One of three permanence levels: reorder SearchPaths / overwrite originals (CRC validation silently restores them — non-permanent) / **own mod folder with priority (author's preferred; validation-proof, survives the Workshop item's deletion, no auto-update)** | A-22, A-32 |
| Item still black / unpaintable after subscribing to a fix | Same hierarchy problem from the symptom side | A-32's five fixes; Fixes 1/3 = A-22 Methods 1/3 aimed at the `tf` folder | A-32 |
| Per-instance skins needed on one model | Override Materials = per-instance material substitution | A-29's procedure (video-carried; steps cross-covered in full text by A-33) | A-29, A-33 |
| CS:GO weapon reskin | VMT reskinning workflow | A-33 record | A-33 |
| Paintable team skins don't take | `$colortint_base` contract on the material | A-19 record (built from the author's Workshop pages — labelled in the record; guide step text outstanding) | A-19 |
| Hat textures unpaintable | Texture repair for paintability | A-41 record (video-led; its series is playlist C9, untranscribed) | A-41 |
| Animated texture / counter (StatTrak class) | Animated VTF + float attribute + animation channel | A-21 record (from the author's Workshop item — labelled) | A-21 |
| Animated material state (de-materialize class) | `$alpha`-driven visibility automation; `$alpha`-only limit + Paste-as-Reference workaround (corroboration-labelled) | A-38 record | A-38 |
| Shader-editor texturing questions (Blender side) | Node/shader texturing in Blender 2.8x, incl. eyeball driver setups (4 drivers per eyeball material + scale-offset expression) | A-7 record (diagnosis-table form) | A-7 |

## Load-bearing verbatim items

- **Never move anything above `Game |gameinfo_path|.` in
  SearchPaths — that entry must stay first or SFM crashes**
  (A-32, Fix 1). A crash condition, not a preference.
- `$mostlyopaque` is a **QC** declaration (A-11) — searching
  for it in VMTs is the classic wrong drawer.
- A production depends on nothing that lives only in the
  Workshop cache: copy depended-on materials into your own
  mod folder (A-22 Method 3 = the A-37 asset-protection
  discipline applied to materials).

## Named remainders (from the Wave 3 record)

- A-11's step order: the guide page truncates at 24 lines
  across three waves; diagnosis + fix identity are established,
  the author's step sequence is not.
- A-19/A-21/A-38 records rest partly on author/community
  sources (labelled in each file) because the guide pages did
  not surface; they are corroboration-class, not guide-text.
- VTF decode/encode itself is tooling (VTFEdit, the GIMP VTF
  plugin — community reference tools, C2-6's route), not an
  estate build; this annex is diagnosis + workflow, and no
  VTF codec is implied to exist in the rung.
