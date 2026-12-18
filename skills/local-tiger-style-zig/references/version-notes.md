# Tiger Style for Zig — Version Verification Notes (§2 detail)

Detail for §2 of [TIGER_STYLE_ZIG.md](TIGER_STYLE_ZIG.md). Open when
auditing the guide's version claims or pinning an editor setup; the
actionable rules are in §2 itself and in the per-pin delta files.

## Verification of the 0.16/0.17 rows

Facts in the 0.16 and 0.17 rows of the §2 table were verified against
the real toolchains in the 2026-10-15 version-awareness pass: primo's
Zig 0.16.0 standard library (where `DebugAllocator`, `std.Io`, and
`b.addTranslateC` are present and `GeneralPurposeAllocator` is gone) and
a checksum-verified official Zig 0.17.0 tarball (whose bundled language
reference contains no `@cImport` and whose `zig test --help` lists the
`-ffuzz` instrumentation flag). The guide's "verified on 0.17.0"
statements are records of that pass; the current primo pin is in the
guide header.

The error-union, optional, and `defer`/`errdefer` model the core
contracts rest on was verified unchanged on the 0.16.0 and 0.17.0
toolchains (the §31 reference module compiles and passes under both, in
both its current and legacy spellings where the version allows; see
[reference-module.md](reference-module.md)), and the 0.16 release audit
found that release's breaking changes confined to I/O, container, and
process APIs rather than error semantics [Z2].

## ZLS pairing history

The §2 pairing warning rests on the 2026-10-15 check of the ZLS
releases page [Z7]: no 0.17.0 tag there, and the development branch had
disabled build-system support while tracking the 0.17 changes
(configuration/execution split, Build Server Protocol).

Source labels [Z2], [Z7] refer to §41 of the guide.
