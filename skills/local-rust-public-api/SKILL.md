---
name: local-rust-public-api
description: >-
  Decide whether a change to a Rust library breaks the people who use it,
  and so whether the next version is major, minor or patch. Ships a probe
  that compiles a user's code against the old and the new library. Use
  before releasing a library crate, when adding a field, variant, trait
  method or bound to a public item, or when designing an API that must grow
  later. Not for the upload itself (local-crates-publish), choosing
  dependency versions (local-secure-cargo-manifest) or interfaces that are
  not Rust (api-and-interface-design).
license: Apache-2.0
metadata:
  author: Qompass AI
  category: publishing-release
  content_label: sfw
---

# Rust Public API Changes

A library makes a promise: code that builds today builds tomorrow, until the
major number changes. Guessing whether a change keeps that promise goes wrong
often. Compiling a user's code does not guess.

## Probe the change

```
python3 scripts/api_probe.py OLD.rs NEW.rs USER.rs --crate NAME
```

`OLD.rs` and `NEW.rs` are small copies of the public item, before and after.
`USER.rs` is code a user could have written. Exit 1 means it stopped building,
which is a major change. Exit 2 means the probe proved nothing, for example
because the user's code never compiled.

Write the user who depends on the most: the one who matches every variant,
builds the struct by hand, implements the trait, sends the type to a thread.

## What usually breaks

| Change | Breaks users? |
|---|---|
| Remove or rename a public item | Yes. Keep the old path with `pub use` |
| Add a variant to an enum | Yes, unless it was `#[non_exhaustive]` before |
| Add `#[non_exhaustive]` to something that exists | Yes |
| Add a field to a struct whose fields are all public | Yes |
| Add a private field to a struct that had one | No |
| Add a trait method without a default body | Yes |
| Add a trait method with a default body | Usually not. A name can clash |
| Tighten a generic bound, or drop `Clone`, `Send` or `Sync` | Yes |
| Add an inherent method or a function | Usually not |
| Raise `rust-version` | Cargo calls it minor. Say it in the notes |
| Change what a function does under the same signature | The compiler cannot see it. Treat it as major |

`Send` is the quiet one. A private field holding an `Rc` removes it, and
nothing in the signature shows that.

Before version 1.0 the second number does the major number's job: 0.3 to 0.4
may break, 0.3.1 to 0.3.2 may not.

## Design so it can grow

- Keep struct fields private, and build through a function.
- Put `#[non_exhaustive]` on public enums and error types in the first release.
  Added later, it breaks people.
- Keep another crate's types out of your signatures. Their major release
  becomes yours.
- Seal a trait that only you should implement: give it a private supertrait.
- Deprecate first, with the replacement named. Remove in the next major.

The full rules are in the Cargo Book, "SemVer Compatibility":
https://doc.rust-lang.org/cargo/reference/semver.html. It marks some changes
"possibly breaking". Probe those, and write down what you decided.

## Limits

The probe clears only what `USER.rs` uses. It does not read a whole crate, see
behaviour, or check features and other platforms. It runs `rustc` on your own
files, so never hand it code you do not trust.

## Validation note

`python3 tests/test_api_probe.py` compiles 17 cases with the installed
compiler: 6 safe changes that must still build, 8 breaking ones that must
not, and 3 useless probes that must be refused. Each case backs a line of
the table above.

## Provenance

Clean-room adaptation, written 2026-12-17 for Pax's instruction set 7. The
Cargo Book's SemVer chapter is the authority; two collections' SemVer and
API chapters were read to see which questions they answer. No source text,
code or file was copied, and no source code was run.

- https://github.com/full-stack-skills/rust-skills (Apache-2.0, copyright
  the full-stack-skills authors, read at commit 43fa82d)
- https://github.com/leonardomso/rust-skills (MIT, copyright Leonardo
  Maldonado, read at commit 0e94a9e)

Each source skill was audited first with the skill-content audit: CLEAN,
every file used was read. Lane record: `references/CENSUS.md`. Where the
estate's rules differ from the sources, the estate's rules win:

- Claims are proved by compiling, not asserted.
- One source lists adding a defaulted parameter as a safe change. Rust has
  no default parameters, so it is gone.
- Defaulted trait methods and new inherent items are "usually" safe here,
  as the Cargo Book says, not always.
