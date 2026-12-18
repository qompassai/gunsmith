---
name: local-image-search
description: >
  Search the web by text query for image URLs and source pages, for feeds,
  documents, presentations, and visual references for generation. Choose
  download-safe locators, preflight them before durable use, and stage
  reference photos with provenance intact. Use for image search, stock
  photo lookup, and reference photo requests. Never for identifying a
  person from a supplied photograph.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'image-search', method-only, 2026-12-17"
---

# Image Search

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Judging which returned image best matches a request
- Inspecting an image file to confirm it shows the right subject
- Reading HTTP response headers, content types, and file magic bytes

Bindings:
- **Image search service** (required): text-to-image search returning, per result, a full-image locator when available, a renderable preview locator, a source page locator for provenance, an internal result handle, and a staging reference the host can resolve later.
- **HTTP fetch** (required): issue header-only and full fetches with a chosen user agent, a chosen referer header, and bounded connect and total timeouts.
- **Reference staging** (optional): turn a search result's staging reference into a tracked local file whose provenance link to the search survives, for use as a generation reference.
- **Image generation** (optional): accept a staged reference photo plus a prompt describing any necessary edit.
- **Durable document storage** (optional): ingest a chosen locator and its source page into storage owned by the document being built, so the copy outlives any preview cache.

Approval discipline: searching and preflighting need no approval. Downloading into durable storage and passing a photo onward as a generation reference follow the approval rules of the task that requested them; this skill adds none of its own.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `image-search`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `image-search` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Run a search

- Query the image search service with the user's subject words; pass a result-language option when the request implies one, and cap the result count to what the task needs.
- Interpret each result's fields by role:
  - The full-image locator is the preferred usable URL when present.
  - The preview locator is a cache copy: a valid fallback for display, never the sole durable copy of anything that must last.
  - The internal handle is not renderable; never present it as an image.
  - The staging reference is the only token the staging binding accepts.
  - The source page locator is kept for provenance and attribution.
- The service returns only results carrying at least one renderable locator; ignore any result that lacks both.
- Choose the result that best matches the request rather than blindly taking the first one.

## Know what a search does not do

- A search returns locators only: it downloads nothing, uploads nothing, and creates no generation reference by itself.
- A transient surface that renders remote images directly may use a suitable remote locator as returned.
- Anything durable — a document, a presentation, a kept file — needs the locator passed through the durable storage binding's ingestion path; a preview cache URL is not permanent storage.
- This is text-to-image search, not reverse-image identification. Never use it to identify an unknown person from a supplied photograph, and never look for photos of a person who is not a public figure.

## Choose a download-safe locator for durable use

1. Inspect all returned results and prefer a secure-scheme full-image locator with no embedded credentials, no query string, and no fragment. Preserve the service's result order among those simple public URLs.
2. Preflight each candidate the way a web page would load it: send a header-only request with a generic browser user agent, an image accept header, and a cross-origin referer whose origin is not the image host. Then fetch one candidate at a time with bounded connect and total timeouts.
3. Accept only a final success response whose declared content type and actual file magic are an image, then copy those bytes into storage owned by the destination.
4. Prefer widely supported still formats. Treat newer formats as conditional: acceptable in most contexts, but convert where the destination is known to refuse them — one common document format refuses a modern web format's predecessor variants in some paths, and one common page-sharing path refuses the newest format outright at share time with no retry that fixes it. Convert phone-native high-efficiency images to a common format everywhere.
5. Reject hotlink-blocked, expiring, redirecting, forbidden, missing, non-image, watermarked, or otherwise unstable URLs.
6. The referer step matters: a hotlink-protected host may serve a plain fetch yet refuse requests that look like they come from someone else's page, so a locator that fails this probe can break after the work ships even though it loads for you today. Apply the same preflight to any external image URL the work uses, however it was found.
7. If no simple full-image locator succeeds, consider a query-bearing full-image locator or a preview locator. Use the returned locator byte-for-byte; never strip or rewrite its query string to make it look simpler.
8. A locator recorded exactly as returned is normally fetchable again without a fresh approval prompt. When a fetch fails, do not keep retrying it and do not silently substitute an unrelated local image.

## Stage a reference photo for generation

- A generation reference that comes from a search goes through the staging binding, using the result's staging reference. Do not pass a search photo to generation any other way, such as a copy fetched directly with a shell download.
- Staging appends the file extension itself; use the path it reports.
- Pass the staged photo exactly as staged: an edited copy loses its link to the search. Describe any necessary edit in the generation prompt instead.
- Open the staged file and check it shows the right subject before using it as a reference.
- When one result fails to save, try another. If none can be saved, or no result carries a staging reference, generate without a reference photo.
- If the user asked for a real photo as the reference and none could be used, tell them that plainly, without inventing a reason.
