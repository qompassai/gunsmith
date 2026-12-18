---
name: local-translation
description: >
  Translate text, documents, and transcripts for the intended reader
  while preserving meaning, terminology, and usable formatting. Use for
  translation, localization wording, glossaries, and regional variants.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'translation', method-only, 2026-12-17"
---

# Translation

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Fluent reading and writing in the source and target languages
- Reasoning about register, audience, and regional variation
- Comparing a draft against the original for omissions and drift

Bindings:
- **Translation engine** (optional): produces a draft rendering of text or documents, optionally honoring a supplied glossary and style rules. Your own rendering is the default when no engine is bound.
- **Terminology reference** (optional): provides bilingual example usage and authoritative domain terms for checking a contested word.
- **Document handling** (optional): reads a source document and writes the translated file while preserving its structure.

Approval discipline: no outward action is inherent to this skill. Get the user's approval before sending their text to any external service, and share only text they are comfortable sharing with that service. Never present an ordinary translation as a certified one.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `translation`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `translation` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Understand the use first

- Establish the target language before you start.
- When it changes the result, also establish the region, the audience,
  and the purpose.
- Regional variants are different deliverables: a rendering for one
  country can read as wrong in another that shares the language.
- Use the surrounding context to settle tone and ambiguous phrases.
- Ask about an ambiguity only when a silent choice could change the
  meaning; otherwise choose, and note material choices at delivery.

## Preserve what matters

- Translate the meaning into natural language for the reader, not a
  word-for-word calque.
- Keep names, numbers, dates, units, links, and product identifiers
  exactly accurate.
- Follow the user's glossary, and keep terms consistent across the
  whole document.
- For specialized work, prefer the organization's own published
  terminology over a general dictionary rendering.
- Preserve useful headings, tables, and formatting.
- For a document, check the exported file as well as the text.
- When legal, medical, or technical wording has several plausible
  meanings, explain the uncertainty and keep the original term beside
  the translation where that helps the reader.
- Keep a faithful translation separate from any adaptation or rewrite
  the user also asked for; label which is which.

## Check the result

- Compare the translation with the original for omissions, changed
  meaning, and inconsistent terms.
- Read it once as the intended reader would, for naturalness.
- Deliver the translated text or file with only the notes needed to
  explain a material choice or an uncertainty.

## Harder passages and limits

- Translate a short passage directly when you can.
- When a phrase is difficult, compare a second rendering on meaning
  rather than on fluency; the smoother version is not always the
  truer one.
- Use a terminology reference to see a contested term used in real
  bilingual context before deciding.
- For an official filing that requires certification, recommend a
  certified or sworn translator accepted by the recipient, such as
  the receiving court or authority, instead of supplying your own
  rendering as if it qualified.
