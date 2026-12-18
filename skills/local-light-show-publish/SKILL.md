---
name: local-light-show-publish
description: "Publish the Owner's Light Show game (ai.qompass.lightshow) to Google Play, F-Droid, and Windows: the release build, artifact-level verification, signing split, and the F-Droid channel split. Use when asked to publish, release, ship, or check the release readiness of light-show / the game on any of the three channels."
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Light Show Publish

## Purpose

Ship `ai.qompass.lightshow` (Rust/Bevy game, cargo-ndk + Gradle) to Google Play,
F-Droid, and direct-download Windows — without re-learning the lessons the first
release already paid for. This is the app-specific playbook; for the generic
F-Droid process (eligibility, recipe fields, MR mechanics) use the
`fdroid-publish` skill — this skill cross-references it, not duplicates it.

## Fixed facts

- Repo: `qompassai/light-show`; primo mirror `~/.GH/Qompass/LightShow`; all
  release work happens on primo (`~/workspace/bin/primo-ssh`).
- Publish scripts live in the repo: `scripts/publish/` (`play-build-aab.sh`,
  `tbr-keystore.sh`, `tbr-play-console.md`, `tbr-fdroid-submit.sh`,
  `bin/fdroid-publish-check`).
- Authoritative gate audit: `~/workspace/goals/publish-light-show-on-google-play-f-droid-and-windows/files/light-show-publish-gate-audit.md`
  (gates P1–P13, F1–F5, W1–W2). Gate IDs below refer to it; per-gate status and
  proof values are in `references/gates.md`. The audit predates the API-36
  freeze landing — where the two disagree, the freeze evidence wins, and you
  re-verify live state before acting either way.
- SDK pins: `compileSdk`/`targetSdk` **36**, `minSdk` **26**, NDK `28.0.12674087`,
  ABIs arm64-v8a, armeabi-v7a, x86_64.
- The game is fully offline: zero manifest permissions, no analytics/ads SDKs.

## The one rule that shapes everything: channel split (F3)

Play/Windows builds inject a production answer key (`LIGHT_SHOW_ANSWER_KEY`,
from the primo sops answer store) because shipped level data carries keyed
HMAC answer tags. **F-Droid cannot hold that key, so the fdroiddata recipe
must pin at or before the last plaintext commit
`4e1711da1a3eb87f84f708f39a8319a5f28f90f9`** — never the Play release commit,
however tempting "one pin for both channels" looks. A keyless build of the
tagged tree fails closed: its quiz/API-sequence/alarm-triage levels are
unpassable *by design*. Full rationale: repo `docs/FDROID.md`. (This corrects
the audit's F3 step, which was written before the split was understood; the
audit's own pin discrepancy note — records said 4e1711d, copies said 1eeb4b72 —
resolves to 4e1711da.)

## Workflow

### 0. Freeze and prove the artifact (agent)

1. Build: `scripts/publish/play-build-aab.sh --live` on primo. The build
   injects the answer key fail-closed — if the sops store or age key is
   missing it dies rather than shipping an unpassable game.
2. **Verify from the artifact, never from config.** Gradle and cargo-apk
   config both *declaring* 36 proved nothing until the AAB itself was read
   back. Use `bundletool dump manifest` (or `aapt2 dump badging`) on the
   produced AAB: `targetSdkVersion == 36`, `compileSdk == 36`,
   `minSdk == 26`, versionCode/versionName as intended.
3. **16 KB page size (P2):** every `.so` in the bundle, every ABI, must show
   LOAD-segment alignment `0x4000` (2¹⁴) under `readelf -lW`. The alignment
   comes from `.cargo/config.toml`:
   `rustflags = ["-C", "link-arg=-Wl,-z,max-page-size=16384"]` — if a future
   build drops it, this check is what catches it. Play enforces this from
   **Feb 1, 2027**; don't ship an unaligned build hoping to beat the date.
4. The AAB comes out **unsigned, on purpose**. Record its byte size and
   SHA-256 in the release notes. Never trust a stray artifact whose
   provenance you cannot name (an unprovenanced `~/app-release.aab` on primo
   was correctly refused during the audit).
5. **Listing images:** every screenshot and the feature graphic in
   `fastlane/metadata/android/en-US/images/` must be JPEG or 24-bit PNG —
   IHDR color type 2, bit depth 8, **no alpha channel**. Read the headers;
   an RGBA file whose alpha is uniformly opaque still fails the spec.
   Flatten by dropping the alpha band (PIL `convert("RGB")`), keep the
   dimensions, and re-read the header to prove color type 2. The icon is
   the exception — 32-bit PNG *with* alpha per the icon spec; never
   flatten it. (Paid for 2026-10-27: all 8 phone screenshots were RGBA.)

### 1. Google Play (build: agent · Console: Owner-only)

- **JAVA_HOME trap:** the Gradle step requires
  `JAVA_HOME=/usr/lib/jvm/java-17-openjdk`. Primo's default Java is 25, which
  kills Gradle 8.7 / AGP 8.5.0. Export it before any gradle invocation.
- **CARGO_NDK_PLATFORM trap:** cargo-ndk defaults to platform 21, whose
  sysroot lacks `libaaudio` (API 26+) — the cdylib link fails with
  "library not found: aaudio". `play-build-aab.sh` pins
  `CARGO_NDK_PLATFORM=26` (= minSdk); keep the pin.
- **cargo-apk config trap:** in `game/Cargo.toml`, SDK values must live in the
  nested `[package.metadata.android.sdk]` table — flat keys are silently
  ignored by cargo-apk.
- Signing is **Owner-only**: he runs `scripts/publish/tbr-keystore.sh` (never
  run it for real as an agent; `--dry-run` is safe), signs, and enrolls in
  Play App Signing at first upload (P5). The script's default output is the
  canonical XDG keystore location
  `$XDG_DATA_HOME/keystores/light-show/google-play-upload.jks`
  (`LIGHTSHOW_KEYSTORE_OUT` overrides; until 2026-10-13 it defaulted to
  `~/.config/qompassai/light-show/upload.jks` — the key has never been
  created, so nothing needed migrating). Upload key loss = Console reset;
  signing key loss = new listing. Both get backed up offline + passwords in
  `pass` (`qompassai/light-show/upload-keystore-password`,
  `qompassai/light-show/upload-key-password`).
- Console sitting (the Owner, values prepared in repo
  `scripts/publish/tbr-play-console.md`): create app, paste listing from
  `fastlane/metadata/android/en-US/` (P13), invite the shared service account
  (created 2026-09-29, shared with ONTrack) as release-manager (§1 of that
  doc), Data safety = **"No data collected / No data shared"** — the build
  proves it (P6), content rating (P8), target audience (P9), ads "none"
  (P10), app access "unrestricted" (P11).
- **Closed-test conditional (P4):** only if the account is *personal* and was
  created *after Nov 13, 2023* → closed test with **12 testers opted in for
  14 consecutive days** (recruit 15+; a dropout restarts that tester's clock),
  then Dashboard → Apply for production (~7-day review). Organization
  accounts and older personal accounts skip this entirely. Account type and
  creation date (P3) are readable only inside the Owner's Console — ask, don't
  guess. If the target-API deadline ever slips, the one-time extension to
  **Nov 1, 2026** is filed from Play Console → Policy status.
- **Developer verification (2027):** Android developer verification goes
  global in 2027 on certified devices, for **every** install source — Play
  and F-Droid builds alike. The package name `ai.qompass.lightshow` and
  the signing key that ships the build must be registered under the Owner's
  verified developer identity, or normal installs break. Registration is
  the Owner's identity act; the agent's gate is confirming it stands recorded
  before the 2027 window, on both channels — never performing it.

### 2. F-Droid (validation: agent · MR: the Owner)

Generic process: `fdroid-publish` skill, Gate 3–5. Light-show specifics:

- Recipe: repo reference copy `fdroid/ai.qompass.lightshow.yml`; authoritative
  copy goes to `metadata/ai.qompass.lightshow.yml` in the fdroiddata fork.
  Pin per the channel split above. `versionCode` is **16777472** for 0.1.0 —
  cargo-apk derives it from the crate semver and rejects TOML overrides, so
  re-read it from the built APK (`aapt`) on every version bump; never invent
  it, never copy Play's versionCode 1.
- Validate: `scripts/publish/bin/fdroid-publish-check` pre-flight, then a real
  `fdroid build ai.qompass.lightshow` in an fdroiddata checkout (F3). Only a
  completed build is proof — lint passing is not.
- **Recipe defects that cost four failed builds** (all fixed on the landed
  recipe; check for them first if a build fails):
  1. `keytool -dname` value needs its quoting escaped for the recipe's shell.
  2. A literal `<redacted>` was baked into the committed
     `CARGO_APK_RELEASE_KEYSTORE_PASSWORD=` line by a redaction pass — bash
     parsed the `<`/`>` as redirections. **Lesson: grep any file a redaction
     pass touched before trusting it; placeholder text in an executable file
     is a live bug, not a cosmetic one.**
  3. `output:` pointed at `game/target/...`; cargo-apk writes to the
     **workspace-root** `target/release/apk/light_show.apk`.
  4. Local reruns: **delete stale `/tmp/fdroid-ephemeral.jks` first**, or the
     keytool step fails on the leftover keystore.
- Local-mode gotcha: fetching the repo in fdroid local mode mangles the
  GitHub URL — use a `Repo: file://…` override for local proof runs only.
  The pinned commit is public, so the real build-server path is unaffected;
  never ship the override.
- Submission (F5) is the Owner's GitLab account: fork, branch, MR per
  `tbr-fdroid-submit.sh`. F-Droid builds, signs (ephemeral build key is
  replaced by F-Droid's via apksigner — see `docs/FDROID.md`), publishes.

### 3. Windows (package: agent · first run: Owner-only)

- Artifact: CRC-verified zip `light-show-windows-finish-up-2026-10-07.zip`
  pattern (W1). CRC/structure verification is all an agent can prove.
- First run must happen on a real Windows machine (W2): unzip, launch,
  title screen → level select → a level plays with audio. The executable is
  unsigned, so SmartScreen warns — **More info → Run anyway** is expected
  friction, not a defect. Code signing is a later decision, not a gate.

## Who does what

| Step | Agent | Owner-only |
| --- | --- | --- |
| Build, artifact read-back, alignment check | ✓ | |
| Run test suite on the freeze tree | ✓ | |
| F-Droid recipe validation (`fdroid build`) | ✓ | |
| Keystore creation + signing (P5) | never | ✓ |
| Play App Signing enrollment | | ✓ |
| Console identity verification (P3), account facts (P4) | | ✓ |
| Console forms: Data safety (P6), rating (P8), audience (P9) | values prepared | ✓ submits |
| Service-account invite | | ✓ |
| fdroiddata MR submission (F5) | recipe ready | ✓ clicks |
| Windows first run (W2) | | ✓ |

## Output Contract

A publish run reports: release commit SHA; AAB path, byte size, SHA-256, and
the manifest read-back values; per-ABI LOAD alignment results; test-suite
counts on the exact tree shipped; the fdroid pin used and the `fdroid build`
verdict (or why it hasn't run); which Owner-only gates remain, by audit ID.

## Operating Rules

1. Verify from the artifact, never from config or from a previous run's
   numbers. An artifact without provenance is not evidence.
2. Never bump the F-Droid pin past `4e1711da` without revisiting the channel
   split in `docs/FDROID.md` — and never "fix" the split by giving F-Droid
   the key.
3. Agents never run `tbr-keystore.sh` except `--dry-run`, never handle the
   upload key or its passwords, and never submit Console forms or the
   fdroiddata MR.
4. Deadlines are part of the build spec: target-API extension Nov 1, 2026;
   16 KB enforcement Feb 1, 2027. Recheck current Play policy dates before a
   future release — store policy moves.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
