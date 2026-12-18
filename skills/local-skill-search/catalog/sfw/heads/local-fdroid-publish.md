---
name: local-fdroid-publish
description: >-
  Take an Android app from source repo to a merged F-Droid submission:
  eligibility, fastlane metadata, fdroiddata recipe, deterministic
  validation gates, and the GitLab MR. Use when the user asks to publish
  or submit an app to F-Droid, write fdroiddata metadata, or check F-Droid
  readiness.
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-fdroid-publish/SKILL.md (~1748 est. tokens)
- assets/metadata-template.yml — 1438 bytes
- bin/fdroid-publish-check — 16689 bytes
- references/categories.md — 7849 bytes
- references/fastlane-tree.md — 2525 bytes
- references/metadata-fields.md — 5620 bytes
- skill.yaml — 499 bytes
