# Style-Recipe Schema — estate format of record

A style recipe is one JSON document describing one reusable look:
the mechanism that produces it, the signature that must survive
adaptation, the facets used to retrieve it, the check that can fail
it, its negative control, and the keep/change contract that governs
adapting it to a new scene.

## Field table

| Field | Type | Content |
|---|---|---|
| `id` | string | Stable identifier; lowercase, hyphen-separated, unique in the library. |
| `name` | string | Human name of the look. |
| `mechanism` | string | The physical / rendering mechanism that produces the look, in mechanism terms (never marketing terms). |
| `signature` | string | The one visual signature that must survive adaptation. |
| `form` | string | Geometry class the look assumes. |
| `surface` | string | Material response the look assumes. |
| `optics` | string | Lens / light construction the look assumes. |
| `timing` | string | Beat-by-beat timing, in seconds or frames at the frozen rate. |
| `camera` | string | Camera construction (position, movement class, framing). Retrieval facet. |
| `movement` | string | Subject / scene movement the look is proven on. Retrieval facet. |
| `light` | string | Light construction in mechanism terms. Retrieval facet. |
| `mood` | string | Mood words a requester would use. Retrieval facet. |
| `tags` | array of strings | Retrieval keywords. |
| `check` | string | The named check that can fail, and how it is run (the risk gate). |
| `bypass` | string | The control variant with the signature removed (the negative control). |
| `entry.keep` | array of strings | What must not change when adapting (named code/spec sites). |
| `entry.change` | array of strings | What is expected to change when adapting (named sites). |
| `entry.shared` | array of strings | Shared engines/helpers the recipe rides on. |
| `entry.start` | string | Entry point for the adaptation (named site). |
| `entry.main` | string | Main routine for the adaptation (named site). |
| `build_sha256` | string | 64 lowercase hex characters; see the hash rule below. |

Every field in the table is required. `entry` is a single object
carrying exactly the five subfields `keep`, `change`, `shared`,
`start`, and `main`. A recipe may carry an optional `samples`
array of still / preview pointers; its absence means no stills
exist yet, and tools must say so rather than inventing one.

## Hash rule (`build_sha256`)

`build_sha256` is the SHA-256 of the recipe JSON with the
`build_sha256` field removed and keys sorted. Canonically: take
the parsed recipe object, delete the top-level `build_sha256`
key, serialise with `json.dumps(obj, sort_keys=True,
separators=(",", ":"), ensure_ascii=False)`, encode as UTF-8,
and take the hex SHA-256 digest. The lookup tool's `--validate`
recomputes the digest this way and fails on any mismatch.

## Access pattern

- `find <description>` → candidate recipes (max 3 presented),
  ranked by token overlap over `name`, `tags`, `mood`, and
  `mechanism`.
- `show <id>` → the full recipe.
- `code <id>` → the proven entry points (`entry.start`,
  `entry.main`) plus the shared sites (`entry.shared`).
- `extract <id> <dest>` → an editable working copy written to
  `<dest>` (a byte-equal copy of the library recipe).
- `sample <id>` → the recipe's stills / preview pointers, or an
  honest statement that no stills exist yet.
- `--validate [path]` → schema-conformance check over all
  recipes (or over the file/directory at `path`), including
  `build_sha256` verification; exit non-zero on any failure.

## Production discipline

Suggest ≤3 → the Owner picks one → adapt under the keep/change
contract → test the hardest beat in motion first → render →
independent review → hand over the playable artefact plus the
editable spec.

## Attribution

Schema shape and access pattern adapted from
petergpt/cpp-3d-styles (MIT), HEAD 839fc738. Licence notice:
MIT License — Copyright (c) the cpp-3d-styles contributors;
permission is granted, free of charge, to deal in the work
without restriction, subject to including the copyright and
permission notices. No third-party recipe content is copied;
every estate recipe is written fresh, in Rust / torogao terms.
