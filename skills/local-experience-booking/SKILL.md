---
name: local-experience-booking
description: >
  Find, compare, and book local experiences, tours, activities, and attractions
  that fit a place, dates, and party. Use for things to do in a destination,
  experience search across providers, shortlisting by rating, price, length,
  and cancellation terms, and booking a chosen experience.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'experience-booking', method-only, 2026-12-17"
---

# Experience Booking

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over the user's destination, interests, dates, and party
- Searching multiple providers and ranking their results into one list
- Presenting a short, comparable shortlist with a recommendation

Bindings:
- **Experience search provider** (required): searches experiences by place and interest across one or more partners and returns summaries, labels, ratings, and lowest prices.
- **Experience booking route** (required for booking): either an in-conversation booking service for a partner, or the partner's own booking page reached through web access.
- **Payment method** (required for booking): a user-approved way to pay the provider's checkout.

Approval discipline: booking and paying for an experience needs the user's exact approval of the experience, date and time, party, and final price first. Searching and shortlisting need no approval.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `experience-booking`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `experience-booking` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Find experiences that fit

- Establish the place and what the user wants to do there.
- When the user gave no dates or party size, search before asking: a search without them still returns results, each with its lowest price.
- Include the dates and the party when the user gave them.
- Treat each headline price as the lowest the experience sells for, not the final price. The final price for the user's day and group appears only when its available times are looked up.
- Include the user's specific interest when they named one. When they ask for things to do in general, leave the interest out so the search is not narrowed to one kind of activity.
- When the user names a partner, limit the search to that partner. A partner the search cannot reach is searched through its own provider route instead.

## Show the best picks

- Choose up to four results that best suit the user, weighing rating, review volume, price, length, and free cancellation against what you know of them, the trip, and what they asked for. Each result's summary and labels help you choose.
- Present the picks as one comparable list, in the order you recommend them, titled with the place. Show the search's dates and party alongside the list rather than inside its title.
- Follow the list with one to three sentences on the pick you would choose and why it suits the user, plus the tradeoff of one alternative. The list rows already show rating, price, and length, so do not repeat them in prose.
- When a partner did not answer or could not be searched, say so briefly, since its experiences are missing from the list. Do not repeat the whole search just to retry that partner and keep the user waiting. Name a missing partner before the list only when the user asked for that partner by name.
- When the search finds nothing, offer to broaden it, or offer a partner that could search once the user connects an account, with its connection route.

## Book and confirm

- How a pick books depends on its partner, and the search output says which route applies: a partner that books in conversation books through its booking service; a partner that books on its own site books on the pick's page there.
- Before paying, refresh the pick's availability and price for the chosen date, time, and party, and show a final review of those facts and the material terms.
- If the refreshed terms are worse than those approved, stop and get fresh approval.
- If the booking result is uncertain, verify the booking state before retrying, so the user is not charged twice.
- Return the booking confirmation, the experience, date and time, party, and total once the provider confirms them.

## Getting better results

- Search again with a broader query, or a nearby town or island, when the first search finds little that fits.
- Ask for the dates when the choice depends on availability or on the price on a given day.
- When two picks look equal, prefer the one with free cancellation and the clearer meeting point and duration, and say that is what decided it.
- Keep the party size and any age mix in every follow-up lookup, since child pricing and minimum ages change both price and availability.
- If the user's first choice sells out for their slot, offer the nearest time on the same day before offering a different experience.
- Note any pick that needs advance booking, printed confirmation, or travel to a meeting point, so the user can plan around it.
- Record the chosen provider and slot with the trip it belongs to, so a later change or cancellation starts from the actual booking.
- When the user is choosing between days, compare the same shortlist across those days rather than running unrelated searches.
