# Text-effects preset model (`text-effects-preset/1`)

The estate parameter model for TextPro-style 3D text effects, built
2026-12-10 under the Gumroad run-2 ruling on TextPro Free
(ADAPT-AS-ADJUSTED: the preset/parameter model only). Machine files
live beside this document in `text-effects-preset/`:

- `schema.json` — the parameter schema: 17 sections, 112 interface
  parameters with types, ranges and reference defaults, plus the
  content, finishing and material parameter spaces.
- `presets/<NAME>.json` — the six shipped presets (BASIC, ACTION,
  BOLD, Gold, Rewayet, SILVER) as complete parameter vectors.
- `roundtrip_check.py` — the checker: reconstructs every preset from
  the model and compares it against the extraction evidence.

## What a TextPro preset actually is (the mechanism)

A preset file carries exactly one object, one mesh and one vfont —
and the object is a **mesh**, not a live text object. The text is
generated inside a Geometry Nodes group carried by the object's
NODES modifier: a String-to-Curves node fed by the content string,
then a fixed effect stack (base fill, duplicate, waves, inset,
neon, outline, remesh, logo, timer, path trim, wires, pins, clone,
LEDs, bump & bevel, bevel). The mesh datablock is only a 4-vertex
carrier plane. A WeightedNormal modifier finishes every preset with
identical settings.

Three consequences drive the model's shape:

1. **The parameter surface is the group's interface** — 112 named
   inputs (types, ranges, defaults extracted per socket). The six
   presets share the interface exactly; they differ in the values,
   and only barely: across all six files the interface vectors are
   identical except one boolean (`timer.timer`: BASIC true, the
   other five false).
2. **The real per-preset variation lives elsewhere**: the content
   string and its flags (object ID properties `sna_text_input`,
   `sna_use_caps`, `sna_reverse_text`, `sna_hv_toggle`), the font
   binding inside the graph, the material bindings, and the
   materials themselves. The model carries all of these.
3. **The internal graph is one shared template.** Node-for-node,
   its parameter state is identical across presets except a short
   classified delta per preset (font binding, the two Set Material
   bindings, three reroute socket-typings, one enum serialisation
   order). BASIC is template generation A; the other five carry an
   extra Timer branch (generation B). The graph itself — topology
   and links — does **not** cross into the estate (clean-room
   boundary, below); the model records parameters, not the graph.

## Sections and groupings

The 17 schema sections follow the add-on's own panel organisation
(Presets, Content, Fill, Duplicate, Wiggle, Inner Stroke, Neon,
Outline, Finishing, Logo Elements, Timer, Path Anim, Wires, Pins,
Clone, LEDs, Bump & Bevel, Bevel), segmented from the interface's
toggle-led stretches. Parameter ids are `<section>.<slug>`; the
artefact's spellings are preserved in `name` (e.g. `base.thikness`).

## Materials

Every preset material is the same 22-node template; roles are
`base_color`, `inner_stroke`, `neon`, `outline` (artefact spelling
"Outine"), `wires`, `pins`, `leds`. BASIC carries all seven roles;
the other presets carry one or two. Material parameters are encoded
as **deviations from fresh-node defaults** of the estate Blender
build, keyed by node name: a node absent from a material's
deviations equals its fresh defaults, so fresh + deviations
reconstructs the material's full parameter state exactly (proven by
the round-trip checker).

## Clean-room boundary (GPL-3)

The source artefact is GPL-3. What crossed: parameter names, types,
ranges, defaults and preset values; panel/section organisation;
material role names. What did not cross: any add-on code, the GN or
material graph topology, font binaries (instances carry the font
**name** only, as `font_ref` — the consumer supplies its own font),
the texture set, and author-machine file paths (provenance only,
not reproduced). Two presets' caveats ride along: Rewayet's
`font_ref` ("GE Jarida Heavy") names a font that is not among the
six bundled with the artefact, and its content is Arabic with
`reverse_text` set.

## Consumption

A consumer drives the model by applying an instance's values onto
a compatible text-effect stack: set the 112 interface values, the
content properties, the font/material bindings, the finishing
modifier, and each material's deviation set. The worked example of
record (build record in the Gumroad run-2 programme) scrambled a
copy of BOLD, re-applied the BOLD instance from the model JSON
alone through the estate Blender build, and re-dumped it: the full
parameter state — interface, content, bindings, finishing,
materials, internal graph parameters — came back exactly equal to
the original preset's. Note the preset files store their object as
an unlinked datablock (their scene is empty): link it into the
scene collection before any resave or the save purges it, and give
the vfont a fake user before unlinking its binding.
