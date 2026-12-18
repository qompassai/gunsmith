---
name: local-place-discovery
description: >
  Find and compare places to go — restaurants, cafes, shops, parks and
  attractions — with verified locations, hours and a map view. Use when the
  user asks what is near somewhere, where to find something, or for a
  recommendation among places.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'place-discovery', method-only, 2026-12-17"
---

# Place Discovery

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Judging search results against the user's actual need rather than their rank
- Comparing candidates on fit, distance, hours and reviews
- Presenting a small, well-ordered shortlist in plain prose

Bindings:
- **Places data service** (required): place search with rich details — exact address, hours and open status, ratings, price level, photos — plus identifying a place from a photo.
- **Geocoding and routing service** (required): turns an address into coordinates, names a coordinate, and plans a route with distance and travel time. It locates and routes; it does not choose a suitable place or establish its hours.
- **Map presentation surface** (optional): renders one map view carrying each chosen place, in the order the text names them.
- **Place's own website** (optional): checked directly when a decision depends on current hours, menus, services or booking options the data service cannot settle.

Approval discipline: searching and presenting are free. Handing a chosen place to a booking workflow happens only when the user asks for a reservation, and no place is booked, held or paid for under this skill.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `place-discovery`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `place-discovery` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Find places that fit

- Establish the area the task concerns: the place the user names, the trip
  destination when they are planning travel, or their current location
  when they mean where they are now. A location attached to the request is
  where they are, so it decides the search only in that last case.
- Then settle the travel range, the timing, and the needs that decide the
  choice, using known context for simple assumptions.
- When the user asks which places in an area offer something, or wants a
  complete list, start with an official listing for that question — from a
  tourism board or a venue association — rather than relying on search
  results or articles alone. Include any places the user has already
  booked in the area, check each candidate, and name the listing and its
  date in the answer.
- A request to book tours, activities or attraction tickets belongs to an
  experience-booking workflow; this skill finds and compares the places.
- Search for candidates with the places data service. Geocoding and
  routing support the search but never substitute for it.
- Judge the results instead of following their rank. Set aside
  wrong-category, wrong-area and closed places unless the user asked about
  them, and search again with an exact name, a narrower type or a clearer
  area when the set is weak.
- Let the question set how much to gather: one fact about the nearest or a
  named place needs the place that answers it, while a choice or a list
  needs several candidates.
- Name only places that came back from a service. Identify each branch by
  its exact address.
- A search result that states a place's current hours or open status
  answers a question about just that. Check the place's details or its own
  site when the result lacks the fact, conflicts with another source, or
  the choice depends on services, booking or an important accessibility
  feature.
- Opening hours do not establish that a table can be booked, and a high
  rating does not establish suitability.

## Present a useful choice

- For the nearest place of a kind, or one fact about one place, answer
  about that place, and add another only when it is closed or does not
  fit. For a recommendation, name two or three places. For a broad
  request, name a few as a starting point.
- Open with one short framing line, then put each place on its own line as
  a bold name followed by a sentence on why it fits. When every named
  place has a comparable average rating, order them highest first.
- Show one map view whenever a chosen place has an identifier and
  coordinates, even for a single named place. Build it from the details
  record for each place — identifier, canonical name and coordinates all
  from that same record; never infer an identifier or geocode a name to
  fill a gap, and omit any place whose details or coordinates are missing.
  Places named in the text come first, in the order named, then other
  relevant returned places that have both. Present the map view once.
- The map view carries each place's address, rating, price level and
  photos, so keep those, identifiers and coordinates out of the text, and
  do not narrate the map view. When named places share a name, such as
  branches of one chain, add each one's street after its name so the text
  tells them apart. Send the answer as one message with nothing after the
  map view.
- If map creation fails, answer without one. Do not retry or substitute a
  hand-built map graphic.
- When no map view can be shown, give each place's verified address and
  only a link a service returned for it, such as its website or a returned
  maps link. Never construct a link or write your own turn-by-turn
  directions.
- For directions, travel times, or how far a place is, get the distance
  and time from a routed trip to that place instead of from the place map
  view. For other questions, such as which place is nearest or whether it
  is open, answer from the search without a trip. A search result's
  distance-from-search-point figure is only rough; give it as a rough
  distance, if at all, and never turn it into a travel time.
- After a recommendation, mention that more options exist. After a broad
  answer, offer to narrow it down.
- If the user wants a reservation, pass the place and their constraints
  to the restaurant-reservation workflow for a restaurant, or to the
  relevant booking workflow otherwise.

## Alternatives for better results

- Search with local place names and in the local language when it improves
  coverage; regional mapping and review services often carry places and
  detail that global services miss.
- Consider a neighboring area or another type of place when it meets the
  need better, weighing the journey, the likely spend and the experience
  the user wants.
- Read recent reviews for noise, crowds or accessibility when they
  matter, while relying on the place itself for current hours.
