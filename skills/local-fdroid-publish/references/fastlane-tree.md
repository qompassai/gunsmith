# Fastlane / Triple-T metadata tree (upstream repo)

F-Droid pulls the store listing from the **app's own source repo**, not from
the fdroiddata recipe. This is the only copy: do not duplicate it in the
`.yml` recipe (the `Name`/`Summary`/`Description` recipe fields override it
and the docs say not to use them when this tree exists).

## Location (repo root, first match wins)

- `fastlane/metadata/android/<locale>/`
- `metadata/<locale>/`
- `src/<buildFlavor>/fastlane/metadata/android/<locale>/` (only when the recipe sets a Gradle flavor)

## Tree (`en-US` is the mandatory fallback locale)

```
en-US/
├── title.txt                 # app name, max 50 chars, plain text
├── short_description.txt     # max 80 chars, single line, no trailing dot, MANDATORY
├── full_description.txt      # max 4000 chars, plain text or simple HTML, MANDATORY
├── video.txt                 # optional: URL of a video introducing the app
├── images/
│   ├── icon.png              # 512x512 PNG
│   ├── featureGraphic.png    # optional, 1024x500 landscape promo banner
│   ├── tvBanner.png          # "icon" for TV devices (currently unused)
│   ├── phoneScreenshots/     # strongly recommended: 1.png, 2.png, ...
│   ├── sevenInchScreenshots/ # optional
│   ├── tenInchScreenshots/   # optional
│   ├── tvScreenshots/        # optional
│   └── wearScreenshots/      # optional
└── changelogs/
    └── <versionCode>.txt     # max 500 chars; name is the versionCODE, not versionName
```

## Hard rules (enforced by `bin/fdroid-publish-check`)

- `short_description.txt` / `full_description.txt` are mandatory.
- Screenshots: PNG or JPEG only (`png`/`jpg`/`jpeg` extension), each side
  320–3840 px, aspect ratio between 1:2 and 2:1. EXIF is stripped by F-Droid.
- Changelog file name must equal the versionCode literally, no padding
  (`20260804`, not `2026.08.4`). One per release; a missing changelog renders
  a blank "What's New" for that release.
- **Metadata is only re-read at the next tagged release.** Adding screenshots
  after `v1.0.0` is tagged requires tagging `v1.0.1` (even if the only change
  is metadata) for the new images to land in the catalog.
- Latest-tab criteria (F-Droid client ≥ 1.6): name, icon, summary,
  description, license, a What's New entry for ≥1 release, ≥1 graphic, and at
  least one of those translated.

Source: https://f-droid.org/docs/All_About_Descriptions_Graphics_and_Screenshots/
