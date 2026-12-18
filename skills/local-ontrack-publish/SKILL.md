---
name: local-ontrack-publish
description: >-
  Publish the Owner's ONTrack app (ai.qompass.ontrack) to Google Play and
  F-Droid: build/sign flow, its networked-app Data Safety posture, and its
  fdroiddata recipe. Use when asked to publish, release, ship, or check
  release readiness for ONTrack / ontrack. Companion to light-show-publish;
  generic F-Droid mechanics live in fdroid-publish.
metadata:
  content_label: sfw
---


# ONTrack Publish

## Purpose

Ship `ai.qompass.ontrack` (Rust field-service route optimizer) to Google Play
and F-Droid. The repo carries the detailed checklists — this skill is the
index, the contrasts with light-show that cause mistakes, and the lessons
ONTrack's own submission prep already paid for.

## Fixed facts

- Repo: `qompassai/ontrack`; primo mirror `~/.GH/Qompass/ONTrack`.
- Package `ai.qompass.ontrack`; current release 2.0.0 / versionCode **201**,
  tag `v2.0.0`. Every upload needs a strictly higher versionCode.
- Pins: minSdk 26, targetSdk/compileSdk **36**, NDK `28.0.12674087`, JDK 17.
- Source-of-truth docs in the repo: `docs/PLAY_STORE.md` (runbook),
  `docs/SUBMISSION_CHECKLIST_PLAY_STORE.md`,
  `docs/SUBMISSION_CHECKLIST_FDROID.md`, `docs/PRIVACY_POLICY.md`,
  recipe at `fdroiddata/ai.qompass.ontrack.yml`. When this skill and the
  repo checklists disagree, the checklists win — then fix this skill.

## How ONTrack differs from light-show (read before reusing habits)

1. **ONTrack is networked; light-show is offline.** ONTrack declares
   INTERNET, ACCESS_NETWORK_STATE, ACCESS_COARSE/FINE_LOCATION,
   RECORD_AUDIO, READ_EXTERNAL_STORAGE (maxSdk 32), and sends address /
   coordinate data to Nominatim, OSRM, and an `ip-api.com` fallback, with an
   optional user-supplied Google Maps key. **Never copy light-show's "No
   data collected/shared" Data Safety answers here.** ONTrack's answers are
   transcribed from `playstore/google-play.json` (`dataCollected` /
   `permissions`), which was rewritten to list every data type actually
   collected (addresses, location, on-device voice).
2. **F-Droid AntiFeatures:** ONTrack's recipe declares
   `NonFreeNet` (honest: online geocoding/routing is the default; the
   offline haversine mode exists but is not the default). If the default
   backend ever changes (e.g. Google Maps becomes default), re-check the
   anti-feature before submitting.
3. **Signing is build-time, not upload-time.** Gradle signs the release AAB
   using credentials resolved env-first, then from
   `~/.gradle/gradle.properties` (`ONTRACK_KEYSTORE`, `ONTRACK_KEY_ALIAS`,
   `ONTRACK_KEYSTORE_PASS`, `ONTRACK_KEY_PASS`) pointing at the canonical
   XDG keystore location
   `$XDG_DATA_HOME/keystores/ontrack/google-play-upload.jks`
   (RSA 4096, created by `scripts/keystore.sh` per `docs/PLAY_STORE.md`
   §2 — the unified pattern the Owner ruled 2026-10-13: script for creation
   (light-show shape: canonical default, no-clobber, 600, `--dry-run`,
   prints the gradle.properties block), configuration for lookup. The doc
   prescribed `~/.android/ontrack-upload.jks` until 2026-10-13; that file was never
   created, and no `gradle.properties` exists yet. Two stray keystores
   from 2026-05-25 exist on primo — `~/ontrack-release.keystore` (644) and
   `~/.local/share/keystores/ontrack.keystore` (600); the Owner ruled
   2026-10-13 that NEITHER is enrolled anywhere and neither is the
   keeper — he creates a fresh key at the canonical path himself).
   Contrast light-show,
   whose AAB is built unsigned and signed by the Owner's separate step. Either
   way: keystore and passwords never enter the repo, and losing the keystore
   ends updates under that listing.
4. **versionCode is a literal** (201), bumped by hand in
   `crates/ontrack-mobile/android/app/build.gradle.kts` — unlike
   light-show's cargo-apk-derived code. Keep `build.gradle.kts`,
   `playstore/google-play.json`, and tags in agreement.

## Workflow

### Build and verify (agent)

1. Toolchain per `docs/PLAY_STORE.md` §1 (rustup Android targets, cargo-ndk,
   SDK platform 36 + NDK 28, JDK 17; `sdkmanager --licenses` accepted).
2. Build: `bash scripts/build-android.sh` →
   `crates/ontrack-mobile/android/app/build/outputs/bundle/release/app-release.aab`
   (signed, per above). `scripts/sign.sh` verifies APK/AAB signatures.
3. `scripts/test.sh` (cargo test --workspace + device/emulator build) at
   least once before shipping; smoke-test the signed build on a real device
   or emulator — install, launch, plan a route end-to-end.
4. F-Droid proof still owed: run the recipe's `sudo:`/`init:`/`build:` steps
   **from a fresh clone at the tag**, nothing pre-installed, and confirm the
   output exists at exactly the recipe's `output:` path
   (`crates/ontrack-mobile/android/app/build/outputs/apk/release/app-release-unsigned.apk`,
   repo-root-relative — the recipe has no `subdir:`). Local
   `fdroid build ai.qompass.ontrack -l -v` if fdroidserver is available.
   Generic validation flow: `fdroid-publish` skill, Gate 4.
5. **Release gates read from the artifact, never from config** (the
   light-show lesson, applied here):
   - **Target API:** `targetSdkVersion` read back from the built AAB/APK
     (`bundletool dump manifest` / `aapt2 dump badging`) must be **36** —
     the `build.gradle.kts` declaration is not evidence. (All current
     artifacts verified 36 on 2026-10-27.)
   - **16 KB page size:** every 64-bit `.so` in the artifact (arm64-v8a,
     x86_64) must show LOAD-segment alignment `0x4000` under
     `readelf -lW`. Play blocks updates without 16 KB support from
     **Feb 1, 2027**; produce the per-.so table for the release notes.
   - **Listing images:** screenshots and the feature graphic must be JPEG
     or 24-bit PNG with **no alpha channel** (IHDR color type 2, bit
     depth 8) in both listing trees (`fastlane/metadata/android/en-US/images/`
     and `playstore/`). An RGBA file with fully-opaque alpha still fails;
     flatten it. The icon stays 32-bit with alpha — never flatten it.
   - **Developer verification (2027):** the package name
     `ai.qompass.ontrack` and the signing key must be registered under
     the Owner's verified developer identity. Verification goes global in 2027
     on certified devices for **every** install source, F-Droid builds
     included. Confirm the registration stands recorded; the agent never
     performs it.
   - **Closed test (conditional):** only if the Owner's Play account is
     *personal* and was created *after Nov 13, 2023* → 12 testers opted
     in for 14 consecutive days before production access. **Account type
     is not on record — establish it from the Console first; assume
     neither way.**

### Google Play (Console: Owner-only)

- One-time: create the app ("OnTrack", free, no ads); invite the shared
  service account (created 2026-09-29, shared with light-show) as
  release-manager for this app too — the invite is per-app.
- App content values are prepared: Data safety from
  `playstore/google-play.json`; content rating (expect Everyone); target
  audience 18+ (TDS internal field tool); Government No; News No; app
  access: no login wall.
- **Privacy policy URL** `https://qompass.ai/ontrack/privacy` must be live
  and host text matching `docs/PRIVACY_POLICY.md` *before* submission —
  Play rejects when the URL 404s or the hosted text contradicts the Data
  Safety answers.
- Listing copy is drafted in `playstore/google-play.json` (`listing`);
  feature graphic at `playstore/feature-graphic.png` (1024×500).
  **Known gap: phone screenshots.** Only one exists
  (`screenshots/ontrack-home.png`); Play requires ≥2 of the actual running
  app (4–8 recommended). Capture from a real build (recipe in
  `docs/book/playstore/release-checklist.md`) before the Console sitting.
- Release path: Internal testing first → install via testing link → route
  end-to-end → promote Closed → Open → Production.

### F-Droid (validation: agent · MR: the Owner)

- Generic process: `fdroid-publish` skill. ONTrack specifics: copy
  `fdroiddata/ai.qompass.ontrack.yml` to `metadata/ai.qompass.ontrack.yml`
  in a fdroiddata fork; recipe `commit:` is the **full 40-char SHA** of the
  validated tree (tags move, SHAs don't), `UpdateCheckMode: Tags` watches
  `vX.Y.Z` tags for future versions; `ndk:` must be an official scheme
  version (`28.0.12674087`) — a bare number or env-var name is invalid.
- Every future release = new tag + a new `Builds:` entry. F-Droid does not
  discover versions from `main`.
- Expect at least one reviewer round on a first submission.

## Traps already paid for (do not repeat)

- **License drift:** AGPL-3.0 in one file, BSD-3-Clause in another, an
  invalid SPDX id in a third — all normalized to Apache-2.0 across
  `LICENSE.md`, `Cargo.toml`, `CITATION.cff`, `.zenodo.json`. Any new file
  carrying a license field gets checked against Apache-2.0 before commit.
- **Committed prebuilt `.so` files** under `jniLibs/` made the app
  un-submittable (F-Droid must compile from source; it would have
  repackaged the blobs). They were removed from git and gitignored. Never
  re-add build outputs under `jniLibs/`.
- **Stray root Gradle scaffolding** from an unrelated tool (root
  `settings.gradle.kts`, `gradlew`) confused build auto-detection. The only
  Android project lives under `crates/ontrack-mobile/android/` — keep root
  clean.
- **`local.properties` is personal** (SDK paths): gitignored, was removed
  from tracking. Never commit a local copy.

## Who does what

| Step | Agent | Owner-only |
| --- | --- | --- |
| Build, signature verify, tests, F-Droid recipe dry-run | ✓ | |
| Screenshot capture from a real build | ✓ (with a device/emulator) | |
| Upload keystore creation; gradle.properties secrets | | ✓ |
| Play Console: app creation, forms, uploads, rollout | values prepared | ✓ |
| Privacy URL goes live at qompass.ai/ontrack/privacy | | ✓ (site owner) |
| fdroiddata MR submission + reviewer replies | recipe ready | ✓ |

## Output Contract

A publish run reports: version/versionCode and tag; AAB path + signature
verification result; test results; the F-Droid recipe SHA pinned and the
clean-checkout dry-run verdict (or that it is still owed); screenshot count
vs the ≥2 requirement; which Owner-only gates remain.

## Operating Rules

1. The repo checklists are the living documents; this skill routes to them
   and carries only what's expensive to rediscover.
2. Data Safety answers come from the build's actual behavior and
   `playstore/google-play.json` — never from another app's answers.
3. Agents never create the keystore, never write keystore passwords
   anywhere, and never submit Console forms or the fdroiddata MR.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
