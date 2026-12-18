# mesh3mf — 3MF tools: fixture generator + assembly emitter

Two zero-dependency Rust binaries sharing one deterministic
package core (hand-rolled STORE ZIP writer, own CRC32, string-built
model XML, in `src/lib.rs`):

- **`mesh3mf-gen`** — deterministic generator for the estate 3MF
  component fixture family: the validation ground truth for the
  recursive component parser in `../../scripts/meshcheck.py`.
  Until this crate existed, no estate 3MF carried component-object
  nesting, so that parser path was HELD-UNTESTED (see
  `~/workspace/meshmend-adapt-20261127/RECORD.md`).
- **`mesh3mf-emit`** — emitter for real estate assemblies: STL
  sources + a JSON manifest in, a spec-conformant 3MF assembly
  out (see the emitter section below).

The ZIP container is hand-rolled (STORE entries, own CRC32, fixed
1980-01-01 DOS date/time in every header) and the model XML is
built as strings with attribute escaping, so the same inputs hash
identically on any machine — verified byte-for-byte across primo
and this sandbox for both binaries.

## The family

| Fixture | Construction |
|---|---|
| `k_flat_assembly.3mf` | two instances of the clean cube under one components-object, second translated +20 mm x |
| `l_nested_assembly.3mf` | components-object inside a components-object (depth 2), composed translations |
| `m_defect_through_component.3mf` | component wrapping the holed cube — verdict must aggregate through the layer |
| `n_component_cycle.3mf` | adversarial: 1 contains 2 contains 1 — checker must terminate fail-closed |
| `o_dangling_reference.3mf` | adversarial: component naming a nonexistent objectid |
| `p_mirror_transform.3mf` | mirror transform (determinant −1) over the clean cube |

Ground truth lives in `expectations.json` (hand-derived from the
constructions in `src/fixtures.rs`, written before any checker
run). Census semantics: **flattened world-space instantiation** —
one census, one verdict (ruling pinned in `../../SKILL.md`).

## Build and regenerate

Primo is the build server of record (its cargo config carries the
linker this crate needs):

```sh
cargo build --release        # pinned: nightly-2026-10-30
cargo clippy --all-targets   # all + pedantic deny, in Cargo.toml
cargo test
./target/release/mesh3mf-gen fixtures/
```

## mesh3mf-emit — the assembly emitter

```sh
./target/release/mesh3mf-emit MANIFEST.json OUT.3mf
```

Inputs: STL sources (binary or ASCII; the reader mirrors
`meshcheck.py`'s `parse_stl`) and a strict JSON manifest naming
meshes, objects (mesh bodies or component instances, nested),
and build items — format and a worked example in
`../../SKILL.md` ("Emitting 3MF assemblies"). Geometry is emitted
once per mesh object and instanced by components; transforms ride
on component/item elements (mirror transforms included); anything
unrepresentable is refused with a typed error and no output file.
Validated 49/49 against independently computed ground truth,
including a real-assembly demonstration over the Kimodo G1 ankle
link STL. Build record:
`~/workspace/mesh3mf-emitter-20261127/RECORD.md`.

## Validate

```sh
python3 ~/workspace/mesh3mf-rust-20261127/validate_components.py \
  --gen ./target/release/mesh3mf-gen \
  --checker ../../scripts/meshcheck.py \
  --fixtures fixtures --expectations expectations.json \
  --work /tmp/mesh3mf-validate
```

Build record: `~/workspace/mesh3mf-rust-20261127/RECORD.md`.
