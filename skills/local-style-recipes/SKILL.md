---
name: local-style-recipes
description: >-
  Finds, shows, and adapts a proven look from the estate style
  library when a user asks for a style recipe, a look recipe, or
  a style library entry, when a torogao-motion-clip or lumen
  style needs a proven starting look, or when a user says find a
  look for a scene, beat, or render.
license: MIT
metadata:
  content_label: sfw
---

# Style Recipes — the estate look library

## References index

- `references/style-recipe-schema.md` — the schema of record:
  every required field, the `build_sha256` hash rule, the access
  pattern, and the source attribution. Open it before writing or
  validating a recipe.
- `recipes/` — the library itself: one JSON document per look,
  each conforming to the schema.
- `scripts/style_recipes.py` — the lookup tool (stdlib only);
  see the access pattern below.

## What the library is

A style recipe freezes a look that has already been proven on a
build: the rendering mechanism that produces it, the one visual
signature that must survive adaptation, the facets a requester
would describe it by, the named check that can fail it, and a
bypass variant with the signature removed as its negative
control. Recipes are written fresh for the estate, in Rust /
torogao terms — the library holds mechanisms and contracts, not
screenshots of someone else's work.

A recipe is not a preset to apply blindly. Its `entry.keep` /
`entry.change` contract names the code and spec sites that must
not move during an adaptation and the sites that are expected
to move, so an adaptation is a bounded edit with a reviewable
diff, not a fresh invention.

## Access pattern

All access goes through `scripts/style_recipes.py`:

```sh
python3 scripts/style_recipes.py find "wet night streets"   # ≤3 candidates
python3 scripts/style_recipes.py show wet-streets-at-night  # full recipe
python3 scripts/style_recipes.py code wet-streets-at-night  # entry + shared sites
python3 scripts/style_recipes.py extract wet-streets-at-night /path/to/work.json
python3 scripts/style_recipes.py sample wet-streets-at-night
python3 scripts/style_recipes.py --validate                 # schema + hash gate
```

`find` ranks by token overlap over each recipe's name, tags,
mood, and mechanism, and presents at most three candidates.
`extract` writes a byte-equal editable copy; the library copy
is never edited in place during an adaptation. `sample` prints
the recipe's still / preview pointers and says plainly when a
recipe has no stills yet.

## Production discipline

1. Suggest at most three candidates from `find`; the Owner
   picks one.
2. Adapt under the recipe's keep/change contract — `entry.keep`
   sites do not change, `entry.change` sites are the expected
   edit surface, `entry.shared` helpers are ridden on, not
   forked.
3. Test the hardest beat in motion first, at the recipe's
   stated timing, before polishing easy beats.
4. Render the adapted look.
5. Review independently: run the recipe's named `check`, and
   render the `bypass` variant — if the bypass is
   indistinguishable from the adapted look, the signature did
   not survive and the adaptation has failed.
6. Hand over the playable artefact plus the editable spec
   (the extracted recipe, updated if the adaptation proved a
   new variant worth banking as its own recipe).

## Adding a recipe

Write the JSON fresh against `references/style-recipe-schema.md`
— every field present, mechanism stated in mechanism terms,
`build_sha256` computed by the hash rule in that reference —
then run `--validate`; it must exit 0 before the recipe counts
as part of the library.
