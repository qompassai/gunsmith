---
name: local-media-library
description: >
  Search and inspect the user's photo library, including connected device
  galleries. Use for photo requests — finding, showing, dating, or
  locating a photo — and whenever a photo could ground or personalise a
  response. Uploaded-library lookups are cheap, so probe opportunistically
  and move on if nothing fits.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'media-library', method-only, 2026-12-17"
---

# Media Library

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Formulating text, date, and location searches from the user's words
- Judging whether a returned description or image matches the request
- Reading an image file when a description is not enough to decide

Bindings:
- **Uploaded photo library** (required): a searchable store of photos the user has uploaded, offering a library overview, ranked text search, structured filtering by date and location, a recent-uploads listing, richer per-item summaries, and full detail for one item including capture date, location data, file metadata, and a generated description with summary, people, activity, objects, visible text, and location hint parts.
- **Connected gallery access** (optional): discover paired equipment, choose one that offers photo search, search its gallery with its advertised filters and pagination, and upload a shortlist into the uploaded library for viewing or comparison.
- **Geocoding service** (optional): turn a named place into coordinates for a proximity search.
- **Memory store** (optional): dates and locations from the user's history, used to cross-reference trips and events the user mentions.
- **Generated-media folder** (optional): the folder holding images and videos generated for the user, listed by modification time; it is separate from the uploaded library and never searched as if it were the user's own photos.

Approval discipline: searching, inspecting, and showing the user their own photos need no approval. Uploading photos from connected equipment into the library follows that equipment's own permission prompts; a permission denial is respected, and an upload is retried only after the required setup succeeds.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `media-library`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `media-library` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Know the two sources apart

- The uploaded library covers uploaded photos only. Generated images and videos live in the generated-media folder; listing that folder shows each file's modification time, which is how you date generated work.
- Connected galleries are a second source, searched through the gallery binding, and reach the library only by an explicit upload step.

## Search connected galleries

Use this route for explicit gallery requests, or when uploaded and attached images are insufficient for a personal photo request.

1. Discover: list connected equipment, then read each candidate's advertised capabilities. Choose one that is reachable and offers photo search — a user-named one first, then the one the request originated from, then another handset. Clarify when the choice is genuinely ambiguous.
2. Search: run the gallery search, narrowing with its advertised filters; album names mean folders. Follow pagination, and report incomplete coverage rather than claiming there are no matches.
3. Upload: search returns metadata only. For viewing or comparison, upload a shortlist using the advertised upload commands. Wait for completion and account for partial failures; an accepted upload is not a completed one.
4. Locate: after completion, list recent uploads in the uploaded library and match them against the gallery results by capture date, filename, and location data, using full detail and date or location searches for older or already-uploaded photos. Filenames or recency alone cannot prove identity. Read confidently matched images; report uncertainty rather than guessing paths.

## Work the uploaded library

Follow this order: overview first, then search or recent uploads, then richer summaries for candidates, then full detail for one item, then read the image itself only if the user wants to see it or the description is insufficient. Most questions can be answered from descriptions alone.

- Overview: report the total count, the date range, and how many descriptions are ready, pending, failed, or rejected.
- Search: each result carries an identifier, a path relative to the user's home, a date, an optional location, and a short summary, with an optional match snippet. With a text query the results are full-text ranked; without one they are structured-filtered and sorted by capture date.
- Summaries: richer per-item blocks with the full description; a summary call needs at least one narrowing option.
- Detail: one item's full record as structured data, including file type and size, capture times, coordinates, location text, camera metadata, description status, and the nested description parts.

## Interpret what the overview tells you

- A total of zero means the uploaded library is empty or not set up yet: say so briefly, and check a connected gallery, if one is available, for personal photo requests.
- A low total means a small library; say so when it limits what a search can prove.
- Many pending descriptions mean text search will miss undescribed items: prefer recent-upload and date-filtered searches in that state.

## Search well

- Uploaded-library searches are cheap local lookups. Run many of them: try different terms, filters, and angles until you find what the user is looking for.
- Full-text semantics: bare terms combine as a loose OR ranked by relevance, so more matching terms rank higher; explicit AND, OR, and NOT are supported, and terms are prefix-matched after punctuation is stripped. Adding more OR terms broadens results rather than narrowing them — narrow with AND, date filters, or location filters instead.
- Start with the user's own words, not guessed content. Broaden with synonyms, context from memory or the conversation, or related terms only after direct queries come up short or return irrelevant results.
- Location: geocoded city, county, state, and country names are in the search index, so a place name works as a query term. For proximity, geocode the place, then search by its coordinates with a radius — roughly a tenth of a kilometre for a spot, a few kilometres for a neighbourhood, a few tens for a metro area.
- People: describe people physically, such as clothing and appearance, rather than searching by name.
- Cross-reference memory for dates and locations when the user mentions events or trips.
- Calibrate effort to intent: when a photo might merely help answer a question, probe once — an overview plus a search or a recent listing — and move on if nothing useful returns. When the user is explicitly asking to find, show, identify, date, or locate a photo, treat the library as a primary source and iterate harder with repeated searches, summaries, and detail lookups.
- When you find a specific photo the user asked for, show what you found and confirm it is the right one.
