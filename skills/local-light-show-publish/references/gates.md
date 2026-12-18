# Light Show — gate map and release evidence

Companion to `../SKILL.md`. Gate IDs and requirement text come from the
authoritative audit (`~/workspace/goals/publish-light-show-on-google-play-f-droid-and-windows/files/light-show-publish-gate-audit.md`,
2026-10-11). Status column reflects the API-36 freeze landing (2026-10-12,
`origin/main = 90eb806`); where audit and freeze evidence disagree, freeze
evidence wins. Re-verify live state before relying on any status — this file
is a map, not a monitor.

## Proven from the artifact (0.1.0 freeze)

- Release commit: `422d4b644ff9d901a45000bec2d37c5a6f1e399d`
  (freeze branch landed to main as `90eb8061be87403d57bb193599c49be0a95344be`).
- AAB: 199,770,809 bytes, SHA-256
  `8fdc8f07f97020df7c36435f3b434c47b9f5567bdc56d865de33016153f0ad41`,
  **unsigned** (the Owner signs — P5). bundletool manifest read-back:
  targetSdk 36, compileSdk 36, minSdk 26, versionCode 1 / versionName 0.1.0.
- Page size: all three `liblight_show.so` (arm64-v8a, x86_64, armeabi-v7a)
  show LOAD align `0x4000`; link arg `-Wl,-z,max-page-size=16384` in
  `.cargo/config.toml`.
- Suite on the freeze tree: 806 passed / 0 failed.
- F-Droid proof build at the plaintext pin
  `4e1711da1a3eb87f84f708f39a8319a5f28f90f9`: APK 191,685,382 bytes, SHA-256
  `a0e61e19225d74486cd5be78620241518a1b2f1b9e165c17239b3083f652840f`,
  versionCode 16777472, target/compile 36; `fdroid lint` PASS;
  publish-check READY. (Proof used a local-only `Repo: file://` override;
  the pin is public so the farm path is unaffected.)
- Privacy policy live at https://qompass.ai/privacy (footer-linked,
  click-tested): collects/shares nothing, no account, no analytics/ads SDKs,
  fully offline, progress on-device only.

## Gate map

| Gate | Requirement | Status after freeze |
| --- | --- | --- |
| P1 | Target API 36, read from the artifact | **PASS** — read-back above. Fallback if a future build slips: one-time extension to Nov 1, 2026 via Play Console → Policy status |
| P2 | 16 KB page sizes, every 64-bit `.so` LOAD align 0x4000 | **PASS** — all ABIs verified. Hardens Feb 1, 2027: updates without it cannot release |
| P3 | Developer identity verification | **the Owner's Console** — account existence/type/creation date unknown outside it; decides P4. Also: invite the shared service account (2026-09-29, shared with ONTrack) as release-manager, `tbr-play-console.md` §1 |
| P4 | Closed test 12 testers × 14 consecutive days | **Conditional** — only personal accounts created after 2023-11-13. Aim 15+ testers; dropout restarts that tester's clock; then production application (~7-day review). Org/older-personal exempt |
| P5 | Signing + Play App Signing enrollment | **Owner-only** — `scripts/publish/tbr-keystore.sh`; AAB ships unsigned until he signs |
| P6 | Data safety form | Values proven by build: zero permissions, offline, no SDKs → "No data collected / No data shared". **the Owner submits** |
| P7 | Privacy policy URL | **PASS** — live at qompass.ai/privacy (was ACTION-REQUIRED in the audit; closed 2026-10-12) |
| P8 | IARC content rating questionnaire | **the Owner's Console** — educational fiber-optics puzzle game; expect Everyone |
| P9 | Target audience declaration | **the Owner's Console** |
| P10 | Ads declaration | PASS — no ads SDK; answer "No ads" in the same Console pass |
| P11 | App access declaration | PASS — no accounts/login; "unrestricted" |
| P12 | Health/finance/gov/news declarations | PASS (n/a) — all "No" |
| P13 | Store listing content | PASS — `fastlane/metadata/android/en-US/` complete (title, descriptions, 512 icon, 3 phone screenshots, changelog); values transcribed in `tbr-play-console.md` §3 |
| F1 | FOSS license | PASS — Apache-2.0, recipe declares `License: Apache-2.0` |
| F2 | Fully free build | PASS — no Play Services/Firebase/analytics; free toolchain (prebuilt rustup acceptable per F-Droid policy) |
| F3 | Full `fdroid build` validation | **PASS at the plaintext pin** (see proof above). Pin must stay ≤ `4e1711da` — channel split, `docs/FDROID.md`. Audit text predates the split ruling; do not follow its "move pin to release commit" step |
| F4 | Store metadata | PASS — same fastlane tree serves both stores |
| F5 | fdroiddata merge request | **the Owner's step** — GitLab fork/MR; then F-Droid builds, signs, publishes on its own cycle (24–48h after merge is typical per fdroid-publish) |
| W1 | Windows package exists | PASS — CRC-verified zip, 198,161,593 bytes (2026-10-07 artifact) |
| W2 | First run on real Windows | **Owner-only** — unsigned exe; SmartScreen → More info → Run anyway is expected |

## Ordered publish sequence (condensed from the audit)

0. **Freeze** (agent): build → artifact read-back (P1) → alignment (P2) →
   suite green. Unlocks everything.
1. **Account** (the Owner, one Console sitting + verification wait): P3 facts
   read; service account invited. Decides whether step 4 exists.
2. **Sign** (the Owner): keystore + sign (P5) + Play App Signing enrollment.
3. **Console setup** (the Owner, values prepared): app creation, listing (P13),
   privacy URL (P7), App content forms (P6/P8/P9/P10/P11). Internal track
   smoke first, then closed.
4. **Closed test** (only if P4 applies): 12+ testers, 14 consecutive days,
   apply for production.
5. **Production release.**
- **Parallel A — F-Droid**: independent of Play; can start the moment the
  plaintext pin's build validates (F3) → MR (F5).
- **Parallel B — Windows**: independent; W2 whenever the Owner is at the machine;
  attach the zip to a GitHub Release once it runs clean.
