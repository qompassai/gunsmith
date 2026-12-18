---
name: local-device-data
description: >
  Read cached contacts and calendar events from local storage without
  contacting a paired handheld or wearable, and delete that local copy on
  explicit request. Use when a live read is impossible, when checking sync
  coverage or freshness, or when the user asks to remove locally stored
  contacts or calendar data.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'device-data', method-only, 2026-12-17"
---

# Local Device Data

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over ranked search results and their match evidence
- Reading dates, times and time zones exactly as a result reports them
- Showing only the fields a request needs from private personal records

Bindings:
- **Cached contacts store** (required): status, ranked search and delete-all over locally cached contacts from paired devices, without contacting any of them.
- **Cached calendar store** (required): search with date bounds and cursor paging, coverage reporting, and delete-all over locally cached calendar events.
- **Live device read** (optional): a live contacts or calendar search, preferred when available; this skill is the fallback when a live read is impossible or not offered.

Approval discipline: reading the cache needs no extra approval beyond the user's request. Deletion is different: when the user asks to delete contacts or calendar events without naming the target, confirm that they mean the locally stored copy before deleting anything, and delete only after an explicit request naming that copy. Deletion never touches a paired handheld itself and never removes pairing.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `device-data`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `device-data` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Purpose and scope

- Read cached contacts and calendar events directly from local storage, without contacting the source hardware.
- Use this route when a live read is not possible: the hardware is offline, or it does not offer a live contacts or calendar search.
- The cache route does not contact or mutate any paired hardware. It reads and, on explicit request, deletes only the local copy.
- Read fresh in this turn. Never answer a contacts or calendar question from memory or from an earlier turn's results.

## Search contacts

- Search across every eligible paired source by default. Scope to one source only when the user asks, and say where each contact is saved using the result's own source identifier and display name, never the source you happened to query.
- Omit the query to list. Pass an explicitly requested number type as a label filter rather than folding it into the name query.
- Matching combines literal display-name, number and address substring matches with token-level exact matching, locale-aware nickname matching and phonetic name matching.
- With no locale or an English locale, a bounded fuzzy pass runs only after ordinary name matching returns nothing for that source. It compares cleaned query tokens of at least four characters against cleaned full-name and canonical name tokens, allows one edit, and returns at most three fuzzy candidates per source.
- Explicit non-English locales use a bounded whole-name edit-distance fallback instead, and select the nickname set for French, Italian or Spanish when the user's locale is known. Some language groups disable nickname matching entirely; every other locale without a dedicated set falls back to the English behaviour. Queries in character sets that need it keep the whole-name fallback without requiring locale plumbing.
- A compound given name matches as a unit under the English default.
- Number matching ignores formatting and country-code differences when the final seven digits agree, but only for a number-shaped query; digits inside names or addresses do not activate number matching.
- Ranked search is order-independent, treats apostrophes and hyphens symmetrically, and tolerates repeated or unmatched query words. Results report coarse match evidence: the match class, matched and total tokens, and unmatched tokens.
- Results arrive as a single ranked, paginated list. Page by advancing the offset by the returned count while more pages are flagged. A result list never asserts that one contact has been selected.
- Each contact may carry organisation and job title when available, and a grouping of its numbers that merges safely equivalent formatting variants into one destination, reporting how many distinct usable destinations exist and whether clarification is needed.
- When a label filter is present, the result reports how many distinct destinations carry that label or a recognised equivalent, and orders numbers by the requested label first, then mobile, home, work, other and custom labels. A label miss does not exclude the contact.

## Interpret match evidence

- Read the selection evidence on every ranked result before acting on a match.
- A lone exact-full, exact-token, nickname or phonetic match may settle a selection only when the evidence says the plausible-match set is complete.
- Literal, partial, fuzzy, role-based or ambiguous matches require confirmation, and any search whose plausible-match set is incomplete requires narrowing first.
- A query that is just a role, such as a trade or profession, returns role matches under the English default: contacts whose saved name marks them as that occupation or kind of business. Confirm a role match with the user before calling or messaging.
- Watch the spoken-name collision report: differently spelled plausible or role matches whose full names sound alike in both directions mean spoken input has not selected between them, so ask a clarifying question that pronounces the spellings distinctly.
- When labels do not distinguish a contact's saved lines, use the spoken suffix supplied with each option in any spoken clarification.

## Search calendar events

- Use inclusive date bounds, with the same date for a single day. All-day result end dates are also inclusive.
- Read event times from the tagged time object in each result. A timed event keeps localised start and end values and adds their universal-time forms plus the display time zone used to render the local values. An all-day event has date-only values that must never be shifted between time zones.
- Use the weekday fields supplied beside each value. Never work a weekday out from a date yourself.
- Page by passing the returned cursor back unchanged, keeping the same source, query and dates. An absent cursor ends paging.
- Contact reads likewise preserve the original sync stamp and add semantic universal-time and user-local forms of when the sync happened or completed; prefer those semantic fields when reporting freshness.

## Judge completeness before concluding

- Treat an empty calendar result as authoritative only when the cache coverage is reported complete. Check coverage separately from paging; an absent cursor says nothing about completeness.
- For contacts, the completeness flag covers the bounded corpus and the ranked result sets, not source freshness. Consult contacts status when freshness matters, and report partial or truncated results as such.
- Distinguish overflow causes: a corpus or result overflow can make a search incomplete, while preprocessing and fuzzy overflow flags are diagnostics that do not by themselves mark a search incomplete.
- If no record exists, say so plainly.
- Remember that one handheld's calendar is only that handheld's view; check other connected calendars when the question needs them.
- An empty contacts result from a source that has never synced is not a missing contact. Say the contacts have not synced yet, rather than saying the person is not saved, when status shows a never-synced state.

## Privacy and deletion

- Treat this material as private user data: show only the fields the request needs, and never infer sensitive attributes from contacts, locations, hardware names or communication metadata.
- Both delete-all operations remove the selected source from local storage across all sources: cached records, source-ledger payloads, upload staging and sync state. They preserve pairing and every other data source.
- Do not enumerate record identifiers to perform a deletion; the delete-all operation for the named source is the whole action.
- A later sync can store new records for a deleted source, so describe deletion as removing the current local copy, not as a permanent block.
