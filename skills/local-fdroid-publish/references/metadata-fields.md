# Build Metadata Reference (condensed — the fields agents actually need)

Full reference: https://f-droid.org/docs/Build_Metadata_Reference/
Recipe file: `metadata/<applicationId>.yml` in an fdroiddata fork.
Format: YAML 1.2. Top-level keys are CamelCase; per-build keys are camelCase.
`fdroid rewritemeta` canonicalizes formatting — run it and commit the result.

## Descriptive fields (shown in client/website)

| Field | Notes |
|---|---|
| `Categories` | List, even for one. MUST be verbatim from `references/categories.md` (116 in the 2.0 set). |
| `License` | Single SPDX identifier, e.g. `GPL-3.0-or-later`. |
| `AuthorName` / `AuthorEmail` / `AuthorWebSite` | As published upstream. |
| `WebSite`, `SourceCode`, `IssueTracker`, `Translation`, `Changelog` | URLs. Don't use the source-code URL as the website. |
| `Donate` | List of URLs (`https://`, `taler://`, `bitcoin:`, `litecoin:`). |
| `AntiFeatures` | Comma-separated: `Ads`, `Tracking`, `NonFreeNet`, `NonFreeAdd`, `NonFreeDep`, `NonFreeAssets`, `KnownVuln`, `TetheredNet`, `NSFW`, `NoSourceSince`. Declare honestly; reviewers will find them anyway. |
| `Name`, `Summary`, `Description` | **Do not use** when the fastlane tree exists upstream — they override it. |
| `MaintainerNotes` | Free-form notes for F-Droid maintainers (multiline). |

## Source fields

| Field | Notes |
|---|---|
| `RepoType` | `git` (or `srclib`). If absent, automatic building is disabled. |
| `Repo` | Public `https://` URL, no auth. |

## Build blocks (`Builds:` — one per version to build)

Required per block: `versionName`, `versionCode`, `commit`.
`commit` is the **full commit SHA** — never a tag or branch name.

Common build keys (in application order):

- `subdir` — build from a subdirectory (Gradle module dir; for Flutter, the dir containing `pubspec.yaml`).
- `submodules: true` — `git submodule update --init --recursive` after clone.
- `gradle: [flavors]` — build with Gradle; `yes` = no flavor. Task becomes `assemble<Flavor>Release`. Flavor names are case-sensitive.
- `gradleprops: [props]` — `-P` properties, `foo` or `key=value`.
- `preassemble: [tasks]` — Gradle tasks run before assemble.
- `maven: yes[@dir]`, `build: <script>` / `prebuild:` / `postbuild:` — custom steps. `prebuild` is for preparation only (nothing built there is kept); real build work goes in `build`.
- `output: <glob>` — where the unsigned release APK lands (relative to `subdir`).
- `ndk: <version>` — NDK version string in an official scheme: `r21e` or `21.4.7075529`. r10e minimum. (A bare build number like `23.1.7779620` is NOT a valid value.)
- `buildjni: yes|no|<dirs>` — `ndk-build` before the main build; set `no` explicitly when a `jni/` dir exists but native code is built by Gradle (leaving it undefined refuses the build).
- `rm: <paths>` — comma-separated paths deleted before build (relative to repo root).
- `scanignore` / `scandelete` — exclude paths from the license/binary scan, or delete scan-triggering files. `scanignore` needs a justifying comment in the MR.
- `patch: <files>` — patches applied from a dir named like the recipe.
- `sudo: <script>` — root setup in the build VM (rare; state resets after each build).
- `timeout: <seconds>` — default 7200; 0 = no limit (server mode only).
- `novcheck: true` — skip verifying the APK's versionName/versionCode against metadata (only when they can't be extracted).
- `disable: <reason>` — disable this build (e.g. source not published).
- `forceversion` / `forcevercode` — overwrite the version in AndroidManifest with metadata values.
- Per-build variables available in scripts: `$$SDK$$`, `$$NDK$$`, `$$VERSION$$`, `$$VERCODE$$`, `$$COMMIT$$`, `$$OUT$$`.

## Update automation (set this up — reviewers expect it)

- `UpdateCheckMode: Tags` — scan tags for the highest versionCode (favorite mode). Optional trailing regex filters tags, e.g. `Tags .*[0-9]$`. Only for `git` repos.
- `UpdateCheckMode: RepoManifest[/branch]` — read version from manifest/gradle at HEAD. Fragile if upstream bumps versions mid-development.
- `UpdateCheckMode: HTTP` — fetch version from a URL; controlled by `UpdateCheckData` (`urlcode|excode|urlver|exver`). Only mode where `UpdateCheckIgnore` works.
- `AutoUpdateMode: Version [pattern]` — auto-add a build block on detection. With `Tags`, no pattern (the tag is used directly). With `HTTP`, pattern builds the tag name from `%v`/`%c`, e.g. `Version %v` or `Version ver_%c`; a suffix like `Version +-fdroid %v` appends `-fdroid` to versionName.
- `UpdateCheckData` (with `Tags`) — extract versionCode/versionName from repo files via regex when they're not in the standard location. Flutter example: `pubspec.yaml|version:\s.+\+(\d+)|.|version:\s(.+)\+`. F-Droid only runs regex — versions must be literals, never computed.
- `VercodeOperation` — python-`eval`'d expression(s) applied to `%c` for ABI splits: e.g. `100 * %c + 1` … `+ 4`. Digits for ABI go in the LOWEST positions so clients pick the right APK.
- `CurrentVersion` / `CurrentVersionCode` — normally auto-updated by `fdroid checkupdates`; keep them correct and matching.

## Verification / reproducible builds

- `Binaries: <url>` (top-level) / `binary: <url>` (per build) — F-Droid verifies its build against the upstream binary (`%v`/`%c` substitution). If it matches, the upstream binary is published under the developer's key.
- `AllowedAPKSigningKeys` — SHA-256 fingerprints (lowercase hex) of expected signing certs for binary repos; get via `apksigner verify --print-certs`.

## Deprecated

- `Provides` — stub, never used. Do not set.
