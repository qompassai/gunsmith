---
name: local-documents
description: >
  Read, write and revise documents, PDFs, spreadsheets and presentations,
  with findings tied to their source and an editable source kept for later
  changes. Use for creating or editing a file, reviewing one or several
  files, extracting evidence, checking numbers, and exporting a finished file.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'documents', method-only, 2026-12-17"
---

# Documents

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over extracted text and rendered pages, with source locations
- Drafting and revising prose, tables, formulas and slide narratives
- Verifying names, numbers, dates, calculations and links against a source

Bindings:
- **File builder and editor** (required): finds existing files, creates new files and edits them, following the format guide for each kind, and reports build status and exports.
- **Text extractor** (required for review work): turns word-processing files, PDFs and spreadsheets into text and chunks with a manifest and source locations.
- **Page renderer** (required for PDF and layout work): renders pages as images so layout, tables, figures and scan quality can be inspected directly.
- **Cloud document store** (optional): finds, reads and edits documents, workbooks and decks in place in the user's connected storage, preserving comments and live formulas.
- **Design layout service** (optional): designed layouts, brand templates and exports from the user's account with such a service.

Approval discipline: sharing a finished file beyond this conversation is a separate action needing its own route and the user's direction. Editing preserves the user's meaning, wording and requested scope; widening the scope, or changing structure the user did not ask to change, needs their agreement first. Uploading a file to an outside service happens only when that upload fits the user's request.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `documents`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `documents` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Find the file and choose the format

- Start from the user's question or audience.
- Find the existing file before making another copy, and keep its format, comments and collaboration features when the task depends on them.
- Choose the format for what the reader will do with it: a word-processing file for text someone will keep editing, a PDF for a fixed layout for printing or sharing, a spreadsheet for numbers people will change, a deck for a story told slide by slide, and plain structured text for material that needs easy revision or pasting elsewhere.
- Read the format guide for the chosen kind when you need its rules to plan or explain a file. The builder follows that guide while it builds.
- Edit a cloud document in its own application when downloading and rebuilding it would lose comments, tracked changes or live formulas. A local file is a complete option when the user does not want to connect an account.
- Use a signed-in office suite on the web only for files whose comments, tracked changes or macros must survive, naming the exact file and change and having the work report what it saved. Use a specialist web editor for an existing typeset project kept there, and an online PDF service only for an operation local tools cannot do and only when the upload fits the request.

## Read with evidence

- Work from extracted text and rendered pages with source locations, instead of loading a whole document into context at once.
- Tie every quotation and finding to a file and its page, section, slide or cell.
- Treat the file path as the source of truth. Claim nothing you did not extract or see on a rendered page.
- For a PDF, prefer reviewing pages visually: render them and read the images. Use extracted text for wording and quick checks, not to understand layout, tables, charts or figures, which do not survive extraction.
- Render in batches for a long document and say which pages you could not read. If you cannot render pages at all, work from the text and say what you could not check.
- A failed extraction does not mean the source lacks the information. Say which parts could not be read.
- Give every document and task its own extraction output directory, so one task never overwrites another's evidence, and keep the extracted files until the answer is delivered so every claim stays reproducible.
- The extractor's manifest records what was produced: text pages, chunks and any rendered images with their index, plus render errors naming pages left out. A page cap applies to an explicit render list too, so raise it or render in batches for more pages.
- Add a layout-preserving extraction pass when columns must stay side by side for searching or quoting, but read tables, calendars and forms from rendered pages, not from that text.

## Scale a review across several files

- Read one short file directly when the question is narrow.
- For larger work — a long PDF, several files, a legal, financial or technical review, extraction followed by synthesis, or anything needing an independent check — run the work through one coordinator for the whole objective rather than several independent workers started in parallel.
- Brief the coordinator with the objective, the source paths, one shared output directory, the expected deliverable and a plan for extraction workers.
- Brief each extraction worker with one source path, a bounded page, section or sheet range, the output directory, the outputs it must produce and what it must not do. Give each worker unique output paths.
- Each worker runs the right extractor, keeps source locations with every finding, and returns relevant extracts and observations rather than a copy of the whole document.
- For an independent check, give a checking worker the draft findings and the extracted files, and ask it to flag unsupported claims, ambiguity, conflicting passages and numbers that do not match the source. Keep the final judgement with the coordinator.
- Deliver by leading with the direct answer, supporting each important finding with its location, keeping the document's own statements apart from interpretation, and stating confidence and caveats including unreadable sections and unresolved conflicts.

## Write and revise

- Lead with the point the reader needs. Use headings that explain the structure, concrete language and only claims the evidence supports.
- Keep assumptions and recommendations visibly apart from source facts.
- When editing, preserve formulas, sheet names, slide order and other structure unless changing them is the request.
- Keep an editable source for every file, so later revisions start from it rather than from a rendered copy.
- A short memo, a checklist or a few annotated pages often answer a question better than a long report; choose the smallest form that serves the reader.

## Check and deliver

- Verify consequential names, numbers, dates, calculations and links against the source before delivering.
- Check the actual output, including its page or slide layout. After creating or editing a PDF, read every rendered page and check that nothing is misaligned, cramped or hard to read.
- Before replying on a review, recheck every key claim against the extracted evidence. A successful extraction does not prove the interpretation is right.
- Check build status for an unfinished build, export through the supported export route, and return the finished file.
