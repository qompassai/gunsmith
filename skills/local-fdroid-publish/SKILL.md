---
name: local-fdroid-publish
description: >-
  Take an Android app from source repo to a merged F-Droid submission:
  eligibility, fastlane metadata, fdroiddata recipe, deterministic
  validation gates, and the GitLab MR. Use when the user asks to publish
  or submit an app to F-Droid, write fdroiddata metadata, or check F-Droid
  readiness.
metadata:
  content_label: sfw
---


# F-Droid Publish

## Purpose

Deterministically move an Android app from "source on a public repo" to "merged
fdroiddata MR", with a machine-checkable gate at every step. F-Droid builds
everything from source itself. Signing has two routes: by default F-Droid signs
with its own key; with a reproducible build, F-Droid verifies its build matches
the developer's byte-for-byte and publishes the developer-signed APK instead,
so the app keeps its own signing key. There are no API keys and no upload
credentials either way. The only interaction is a single metadata merge request
on GitLab.

## Workflow

Five gates, in order. Do not advance past a FAIL.

### Gate 1 — Eligibility (Inclusion Policy)

- Public source repo with a real FOSS license file (SPDX id for the recipe).
- Only FOSS dependencies: no Firebase/GMS, no prebuilt proprietary libs. If the
  app can work without them, ship an F-Droid flavor without them.
- Buildable with FOSS command-line tools (Gradle/Ant; Flutter covered by templates).
- If you are not the upstream author, the author has been notified and does not oppose.

### Gate 2 — Upstream metadata (fastlane tree)

F-Droid renders the listing from the app repo itself. Required before inclusion:

```
fastlane/metadata/android/en-US/
├── title.txt                  # ≤ 50 chars
├── short_description.txt      # ≤ 80 chars, single line, no trailing dot
├── full_description.txt       # ≤ 4000 chars
├── images/icon.png            # 512x512 PNG
├── images/phoneScreenshots/   # 1.png, 2.png, ... (strongly recommended)
└── changelogs/<versionCode>.txt  # ≤ 500 chars, named by versionCODE
```

Every release commit needs a tag (e.g. `v1.0` for versionName `1.0`).
Metadata is only re-read at the next tagged release — new screenshots need a new tag.

- **Listing-image format (shared-tree rule):** when this fastlane tree also
  feeds Google Play (the usual case), screenshots and the feature graphic
  must be JPEG or 24-bit PNG with **no alpha channel** (IHDR color type 2,
  bit depth 8). An RGBA file whose alpha is fully opaque still fails Play's
  spec — flatten it before either channel ships. The icon is exempt:
  512x512 PNG, 32-bit with alpha by its own spec; never flatten it.
- **Developer verification (2027):** from 2027, certified Android devices
  enforce developer verification for **every** install source, F-Droid
  included. The package name and the signing key that ships the build
  (for fdroid.org builds, F-Droid's own key) must be registered under a
  verified developer identity, or normal installs break. Surface this at
  first submission — it is the operator's identity act, not part of the
  MR, and it cannot be fixed by editing the recipe.

Run: `bin/fdroid-publish-check --repo <path> --appid <id> --vercode <N>`
(exit 0 = all upstream gates pass). Full tree spec: `references/fastlane-tree.md`.

### Gate 3 — The recipe (`metadata/<appid>.yml`)

Copy `assets/metadata-template.yml` into an fdroiddata fork at
`metadata/<applicationId>.yml` and fill every TODO. Key rules:

- `Categories`: verbatim from `references/categories.md` (116 in the 2.0 set — pick the precise one, e.g. `Puzzle Game`, not `Games`).
- `License`: single SPDX id. `AntiFeatures`: declare honestly (`Tracking`, `NonFreeNet`, ...).
- `Repo`: public `https://` URL, no auth.
- Each `Builds` entry: `versionName`, `versionCode`, and `commit` = **full 40-char SHA** (never a tag or branch).
- `ndk:` only in an official scheme (`r21e` or `21.4.7075529`) — a bare build number is invalid.
- `UpdateCheckMode: Tags` + `AutoUpdateMode: Version` unless there's a reason not to; versions must be literals (F-Droid extracts with regex only).
- Never set `Name`/`Summary`/`Description` when the fastlane tree exists (they override it).

Field details: `references/metadata-fields.md`.

### Gate 4 — Local validation (the deterministic part)

With `fdroidserver` installed (`fdroid --version`; on Arch: the `fdroidserver` package ships the `fdroid` binary):

```bash
cd <fdroiddata-fork>
fdroid readmeta
fdroid rewritemeta <appid>   # must produce no diff — commit the result if it does
fdroid lint <appid>          # must be clean
fdroid checkupdates --allow-dirty <appid>   # must detect the current version
fdroid build -v <appid>      # the real build, closest to what the farm will do
```

Or skip local setup: push the branch to your fork and let fdroiddata's own CI
validate it (CONTRIBUTING.md documents this as the easy path).

Whichever route, read the verdict back from the **built artifact**, not the
recipe: `aapt2 dump badging` on the produced APK must show the
`targetSdkVersion` the app claims (36 for current Play-era apps), and every
64-bit `.so` in it (arm64-v8a, x86_64) must show LOAD-segment alignment
`0x4000` under `readelf -lW` — devices with 16 KB pages refuse misaligned
apps, and Play blocks updates without 16 KB support from Feb 1, 2027.

### Gate 5 — Submission (the only human step)

1. Fork `https://gitlab.com/fdroid/fdroiddata` on GitLab, clone, branch named `<appid>`.
2. Add `metadata/<appid>.yml`, commit `New App: <appid>`, push.
3. Open the MR against `fdroid/fdroiddata:master`, fill the MR template.
4. Respond to reviewer questions. After merge, expect **24–48h** before the app
   appears (signing needs human keystore access). Build logs for failures:
   https://monitor.f-droid.org.

## Output Contract

A submission verdict contains: per-gate PASS/FAIL with evidence (command +
output), the recipe file path, the fork branch name, and anything explicitly
left for the operator (GitLab fork/MR clicks, reviewer replies, Data Safety —
not applicable on F-Droid).

## Operating Rules

1. Never invent a category — use `references/categories.md` verbatim.
2. `commit` is always the full SHA. Tags move; SHAs don't.
3. No secrets exist in this flow. Never ask for or store credentials; the only
   auth is the operator's GitLab account for the fork.
4. F-Droid 2.0 changed the client and the category taxonomy, not the recipe
   format — `Build_Metadata_Reference` is still authoritative for fields.
5. Reproducible builds are best practice, not required — but they decide whose
   signing key ships: reproducible → your own key (F-Droid publishes your signed
   APK after byte-identical verification); otherwise F-Droid's key. The key
   can't change later without breaking updates, so decide at first submission.
6. Report exactly which gate failed and the command that proved it. "Should be
   fine" is not a gate result.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
