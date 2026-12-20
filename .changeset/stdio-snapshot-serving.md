---
"gunsmith": minor
---

Serve skills on the stdio face from the same digest-checked snapshot the HTTP face serves (remote-consumers divergence closed): one serving path, not two. On stdio, skills/list, skills/get, resources/list and resources/read now resolve the verified snapshot — an explicit directory via the new --skills-snapshot flag or the GUNSMITH_SKILLS_SNAPSHOT_DIR environment variable, otherwise a content-addressed snapshot built under the data dir at first use — carry the snapshot id and the label gate identically to HTTP, and refuse tampered artefacts at load and at read with no live-tree fallback. Landing act 2026-12-20 (Owner ruling 12:31 PT); behaviour change named at landing: a stdio session's served set is now fixed at first skills use, and nsfw-labelled skills are refused on stdio exactly as on HTTP.
