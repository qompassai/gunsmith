---
name: local-knowledge-organization
description: >
  Find, add to, and organise the user's notes, notebooks, and documents
  across note apps, document stores, and local files, keeping the structure
  the user already uses. Use for note lookup, note capture, notebook
  organisation, tagging, indexing, and collection reorganisation requests.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'knowledge-organization', method-only, 2026-12-17"
---

# Knowledge Organisation

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Searching by title and likely content words, including variants
- Reading an existing note and matching its structure and voice
- Drafting clear, dated, source-linked note text

Bindings:
- **Note store search and edit** (required): search, read, create, update, move, tag, trash, and restore notes in at least one store the user keeps notes in — a notes application, a document workspace, a cloud file store, or local files. Each store is searched through its own access route.
- **Local file store** (required): read and write plain-text note files in a notes folder the user controls, as the fallback when no application is connected or the user declines to connect one.
- **Web session for uncovered apps** (optional): open a notes application that has no structured access route, in the user's signed-in session, to find or add material and confirm what was saved.
- **Reading-list store** (optional): the user's saved articles and reading highlights, searchable alongside their notes.
- **Study-material store** (optional): course and study-project material, when the user's collection includes it.

Approval discipline: searching and reading need no approval. Creating or editing the note the user named is the task itself. Moving, copying, or trashing at scale, reorganising a collection, and any permanent deletion need the user's explicit approval first, with the proposed structure shown before a large change.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `knowledge-organization`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `knowledge-organization` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Find the user's notes first

- When the user mentions a notebook, note, or document, look where they keep notes before answering or creating anything.
- Search by title and likely words first; if the first search misses, try variants and then other plausible locations. A local file search says nothing about what a connected account holds, and the reverse is equally true.
- Ask one short question only when several places are genuinely plausible and the choice changes where you would write.
- If the note still cannot be found, say where you looked before offering to create one.

## Add to existing notes

- Read the current note before changing it, and follow its existing structure — dated entries, headings, a running list, or whatever shape it already has.
- Add to the record the user named. Creating a new local file does not fulfil a request to update an existing notebook.
- Preserve identifiers, links, and sharing settings where the store allows it, and avoid creating a second copy of the same note.

## Write a note worth keeping

- Give a new note a clear title, the date, a short summary, and links to its sources.
- Keep quoted text visibly apart from the user's own words.
- Put action items where the user tracks tasks, not buried in the note body, when a separate task list exists.
- When the user does not want to connect an application, save a plain-text note file in their local notes folder and tell them where it was saved.

## Organise a collection

- Organise around how the notes will be used — by project, by topic, or by decision — rather than by where they happen to sit today.
- Keep current guidance apart from history and from unresolved ideas.
- Read a few representative notes before reorganising, and keep any structure that already works for the user.
- Show the proposed structure first for a large change, and get approval before applying it.
- Keep moving, copying, trashing, and permanent deletion distinct operations; never let one stand in for another.
- After an interrupted change, check what was actually saved before repeating any step, then verify the main links and share them.

## Using a web session for an uncovered app

- For a notes application with no structured access route, use the web session binding: name the notebook and page to open and the material to add or find, and have the session confirm the saved text before reporting success.
- A small set of operations in some stores — sharing a note, deleting a notebook, deleting a note permanently — may only exist on the application's own site. Route those there, and only with the user's explicit yes first.

## Getting better results

- A linked index note, or a few consistent titles and tags, often fixes retrieval without a large migration.
- An export can be enough for analysis without moving the originals.
- When choosing between folders, tags, and titles, ask how the user expects to find the note later, and organise for that retrieval path.
