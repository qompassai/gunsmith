---
name: local-python-package-release
description: >-
  Build a Python library or command-line tool into a wheel and a source
  archive with uv, then check the files before anyone uploads them: right
  version, intact contents, licence included, no secrets or stray files, no
  moving build tool. Ships a template and a checker that installs nothing.
  Use before a PyPI release, or when a package installs but fails to import.
  Not for how the Python is written (local-tiger-style-python), Rust crates
  (local-crates-publish) or PowerShell modules.
license: Apache-2.0
metadata:
  author: Qompass AI
  category: publishing-release
  content_label: sfw
---

# Python Package Release

What you upload is not your repository. It is two archives built from it, and
they can miss a file, carry a secret, or hold last week's version. Open them
before the world does. PyPI never lets you replace a file once it is up.

## Release

1. **Start from `templates/tide/`.** Code lives in a source folder, so tests cannot pass
   by importing the folder you happen to stand in. The `templates/tide/src/tide/py.typed` marker tells type
   checkers the hints count.
2. **Pin the build tool exactly**: `requires = ["uv_build==0.13.16"]`. State
   `requires-python`, and an oldest version for every dependency. A library
   leaves the newest open; an application locks all of them with `uv lock`.
3. **Build into an empty folder.** Move the old build away, then `uv build`.
4. **Check the archives:**

   ```
   python3 scripts/check_release.py PROJECT
   ```

5. **Install the wheel somewhere clean** and use it, away from the repository:

   ```
   uv venv try && uv pip install --python try/bin/python dist/NAME-VERSION-py3-none-any.whl
   cd / && /path/to/try/bin/python -c 'import NAME'
   ```

6. **Stop and ask the owner.** Uploading is public and permanent. Name the
   package, the version and both files.
7. **Upload with trusted publishing** from CI, so no long-lived token exists.
   If a token is unavoidable, scope it to the one project and never print it.
8. **Read it back.** Install the released version from the index by name, and
   compare its hash with yours.

## What the checker refuses

| Found | Why it matters |
|---|---|
| A build tool with a range, or a dependency with no oldest version | Tomorrow's build differs from today's |
| A dependency written as an address | PyPI refuses it |
| A wheel or archive whose version is not in the project file | An old build is about to ship |
| A file that does not match `RECORD`, or is not in the source archive | Somebody changed the wheel after the build |
| A key, `.env` or token file; `.git`, caches, compiled files | It should never have left your disk |
| No licence text | Nobody may legally use it |

A mistake already released is fixed with a new version. Yank the bad one, which
hides it from new installs, and revoke any secret it held at once.

## Validation note

`python3 tests/test_check_release.py` builds the template for real with
uv, offline, 14 times: 4 sound packages, 2 unusable build folders, and 8
bad releases, among them a wheel edited after its build and a private key
inside a text file.

## Provenance

Clean-room adaptation, written 2026-12-17 for Pax's instruction set 7. The
packaging skill of one collection was read for topics; uv's own build
output was the reference for what a release contains. No source text, code
or file was copied, and no source code was run.

- https://github.com/full-stack-skills/python-skills (Apache-2.0,
  copyright the full-stack-skills authors, read at commit 572cb46)

Each source skill was audited first with the skill-content audit: CLEAN,
every file used was read. Lane record: `references/CENSUS.md`. Where the
estate's rules differ from the sources, the estate's rules win:

- The build tool is pinned exactly. The source uses open ranges for it.
- The archives are inspected before upload. The source builds and uploads.
- Uploading needs the owner each time, and trusted publishing replaces the
  stored token the source describes.
