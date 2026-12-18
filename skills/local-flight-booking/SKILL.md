---
name: local-flight-booking
description: >
  Find and book the best complete flight for the requested cabin: search every
  available flight source together, merge and rank by verified total price and
  travel time, then book through the route each offer carries. Use for flight
  search, fare comparison, airline booking, loyalty and credits, and booking
  confirmation.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'flight-booking', method-only, 2026-12-17"
---

# Flight Booking

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over routes, dates, travellers, cabins, and fare rules
- Merging and deduplicating offers from several sources into one ranked list
- Handling traveller details without writing sensitive numbers into plain text

Bindings:
- **Flight inventory service** (required): bookable fares from many airlines, with search, booking, and cancellation through its own documented route. At least one such service, or the comparison-site read below, must be present.
- **Flight comparison site read** (required): a structured read of a major flight comparison site, run beside the inventory services in every market, covering airlines no service sells.
- **Saved travel profile** (optional): home airports, preferred airlines, cabin and fare tier, seat and stop preferences, and loyalty programmes for the user and their companions.
- **Secure traveller record** (optional): the protected store for loyalty, trusted-traveller, and redress numbers and identity documents, referenced by identifier rather than copied out.
- **Mailbox** (optional): existing confirmations, airline credits, and loyalty details.
- **Calendar** (optional): date conflicts, existing travel, and adding confirmed flights.
- **Payment method** (required for booking): a user-approved way to pay in the chosen checkout.
- **Web session** (optional): booking a fare on an airline's own site when the offer's route requires it.

Approval discipline: booking, paying, or cancelling a flight needs the user's exact approval of the final review — itinerary, travellers, fare brand, total, and fare rules — first. Searching, merging, and ranking need no approval.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `flight-booking`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `flight-booking` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Start from what is already known

- Read the saved travel profile, when one exists, before the first search and before collecting traveller details, so you search from what is already known instead of asking again. If no profile exists, go on without looking for one elsewhere.
- What the user says in this conversation takes precedence over the profile. Name the saved preferences you used, such as the home airport, so the user can correct one.
- When the user asks you to save or change a travel preference, update the profile in the section where it belongs. A health, accessibility, dietary, or religious need stays out of the profile.
- A loyalty, trusted-traveller, or redress number belongs in the traveller's secure record. Offer that record for those numbers; never write the numbers into task text or answers yourself. Pass a traveller reference to any delegated booking step so the runtime appends the saved details for it.
- When a route repeats an earlier booking, use the earlier booking's shape as a hint for carrier, timing, and fare tier. One past trip is a hint, not a standing preference.

## Establish the search

- Establish the route, dates, travellers with children's ages, cabin, and how flexible the user is. Search with natural assumptions, such as one adult flying one way, and state them. Ask only for a missing detail that would change the route, price, or traveller.
- Work out relative dates in the origin's timezone, and check a connected calendar for hard conflicts. When the user gives exact dates, search them without a separate date check.
- Price children by their age on the final travel date. Ask whether an infant under two will sit on a lap or in a seat, and ask once for missing ages rather than guessing.
- Read a cabin request in airline terms: extra legroom may be sold as an economy fare brand, as a seat added to an economy fare, or as a separate premium cabin, mostly on longer flights. When the user names one airline's product, find the matching option on each airline on the route and say how they differ.
- Work out what this trip needs before ranking: required arrival or departure times, checked bags, seats together or a preferred seat, and status that brings free bags, seats, or upgrades. Take these from the request, the profile, the calendar, and the trip itself.
- Check loyalty status, credits, and card benefits when they could change the choice. Confirm a credit applies to the operating or marketing carrier and has not expired. A linked card shows which card the user holds, not its reward rules or a points balance. Mention a useful programme and tier once, without the membership number.
- Settle the trip's currency before searching: the currency the traveller named, else the currency of the country they book from. Every source gets it, and prices are compared only in it.

## Search all sources, merge once

- Run every flight source this session has for the trip at once, together with the comparison-site read, and merge their results into one list of trips with their booking routes. The traveller sees one list, never one source's results alone.
- A seller the user names is searched alone.
- When no inventory service is available, the comparison-site read is the search, and its trips join the same merge and the same booking routes.
- Merge on the real itinerary: the same flights offered by several sources are one trip, with each source's price and booking route kept. Never combine legs or slices from different offers into a price no one sells; a trip's price is the whole trip for all passengers.
- Keep each segment's carrier and flight numbers, its operating carrier for codeshares, airport-local departure and arrival times, and the source's own duration strings. Subtracting airport-local clocks across timezones gives wrong durations.
- Recheck a chosen offer before booking: fares go stale, and only a fresh check settles the price and availability you ask the user to approve.

## Rank and present

- Rank by the trip's real cost and fit: total price including the bags and seats this trip needs, then travel time, stops, and arrival against any deadline the trip sets.
- Present the merged list in recommendation order, with the tradeoff of the leading alternative stated in prose.
- Say which sources were searched and name any source that did not answer, briefly, without repeating the search to retry it.

## Book through the offer's route

- Booking follows each trip's route from the merged list: an offer an inventory service sells in conversation books through that service; an airline's own fare books on the airline's website in a visible web session starting from the source's booking page; a traveller-booked link is a hand-off, not a booking.
- Add each traveller's loyalty number to their booking wherever it is bought, so status benefits attach. Points and credits are applied only when the route supports them and the user approves.
- The final review shows the exact itinerary, traveller count, cabin and fare brand, seats, bags, total, the loyalty programme on each traveller's booking, any credits or points applied, the amount to be charged, and the fare rules.
- A seat counts as selected, assigned, or paid as three different states: assigned only when the seller's confirmation shows it, paid only when the receipt does.
- If booking stops for a requote or the refreshed price is worse than approved, stop and get fresh approval.
- The confirmation is the airline's booking reference, the status of each ticket, and the amount charged, plus anything the approval step did not show or that changed after it. A hold or pending ticketing is not a completed booking.
- With the confirmation, offer once to add each flight to a connected calendar, with flight number, airports, airport-local times, and the booking reference, after checking the calendar does not already cover the flight. Skip the offer when no calendar is connected, when the user declined it for this trip, or when they asked for no calendar entries.
- If the user asked for continued price or availability checking, keep that check read-only and keep its exact identifier with the trip. Once the trip is booked for these travellers, stop that check and verify the outcome of any run already started before saying it has stopped. Leave other fare and status watches alone.
