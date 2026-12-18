# Godot golden tests — suite design

Detail file for `TIGER_STYLE_GODOT.md`. Version basis Godot 4.7.2.stable, probes 2026-11-02; legend B/R/S/D/U is defined in the main guide. Open when building or running the converter golden suite.

The test set is half validation and half adversarial. Every case runs
on a scratch copy under the Bounds in `TIGER_STYLE_GODOT.md`. **The cases below are the
suite design; the probe runs of 2026-11-02 exercised the behaviours
most of them assert** (per-case mapping in the leg's `REPORT-godot.md`, outside this
package). Cases not yet run as a packaged suite are marked designed-not-run there, not silently claimed.

Adversarial (6), alphabetical:

1. `adv-dash-path`: a project path or script path beginning with `-`.
   The runner rejects it before exec (argv safety); Godot is never
   invoked.
2. `adv-hang-script`: a tool script whose `_init()` raises a runtime
   error before `quit()`. Expected: the deadline kills it (exit 124),
   the run is reported failed, and stderr's `SCRIPT ERROR` is in the
   record. **This behaviour is R-verified** (the `rterr` probe).
3. `adv-missing-preset`: an export run in a project with no
   `export_presets.cfg`. Expected exit 1 with the named error.
   **R-verified.**
4. `adv-missing-template`: a runnable export with a preset but no
   templates. Expected exit 1 naming both template paths.
   **R-verified** on primo (its standing state on 2026-11-02).
5. `adv-output-equals-input`: a converter whose output path equals
   its input project path. The runner refuses; the input tree's
   hashes are unchanged.
6. `adv-zero-byte-asset`: a 0-byte WAV/PNG in the assets. The import
   pass must surface it as an error in the record, not as a silent
   skip. (Azoth's probe log is the evidence this failure is quiet:
   his 0-byte WAV produced an import ERROR and a stub `.import`.)

Validation (6), alphabetical:

1. `val-census`: `gdcensus@1` on the fixture project reproduces the
   golden census (classes present, physics tick rate, main scene).
2. `val-check-only`: a clean script exits 0 under `--check-only`; a
   syntax-broken twin exits 1. **R-verified as probes.**
3. `val-config-roundtrip`: `spec2cfg@1` output is byte-identical
   across two runs and parses back to the spec's values.
   **R-verified as a probe.**
4. `val-import`: `--import` on the fixture assets produces the
   `.import` sidecars and the imported artifacts with the expected
   types (`texture` → `CompressedTexture2D`, `wav` →
   `AudioStreamWAV`). **R-verified as a probe.**
5. `val-pack-runs`: `gd2pck@1`'s pack runs standalone under
   `--main-pack` and the main scene's quit code propagates.
   **R-verified as a probe (exit 7).**
6. `val-scene-roundtrip`: `spec2scene@1` then load + instantiate
   reproduces the spec's tree (names, types, properties) after
   `unique_id` normalization. **R-verified as a probe.**

The fixture project is generated from a checked-in spec by the
converters themselves, never hand-made: a minimal `project.godot`,
one main scene, one tool script, one PNG, one WAV.
