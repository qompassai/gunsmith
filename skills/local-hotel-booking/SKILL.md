---
name: local-hotel-booking
description: >
  Compare places to stay across hotel sites, booking platforms, and rentals
  by full-stay price, location, room, and terms, then book the chosen rate.
  Covers an area or a named property, member and points rates, packages,
  rentals, regional booking sites, and looking up, changing, or cancelling
  an existing booking. Use for hotel, lodging, stay, and rental booking.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'hotel-booking', method-only, 2026-12-17"
---

# Hotel Booking

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over dates, occupancy, budgets, and rate terms
- Comparing structured offers across sources on a like-for-like basis
- Drafting a clear comparison and a final booking review

Bindings:
- **Lodging inventory search** (required): search lodging across sellers and return offers with room, rate, and terms detail.
- **Seller booking route** (required): complete, change, or cancel a reservation with the seller that issued the verified rate, either through a structured booking service or through that seller's own website in a supervised web session.
- **Travel profile store** (optional): the user's saved travel preferences — preferred brands, room and bed preferences, loyalty memberships — read before searching; sensitive needs such as health or accessibility stay in general memory, never in this profile.
- **Travel history** (optional): earlier bookings, used as context for a repeated place; one past stay is not a standing preference.
- **Mail search** (optional): find existing confirmations and loyalty details for a lookup, change, or cancellation.
- **Places lookup** (optional): a property's exact location, coordinates, and ratings.
- **Payment wallet** (optional): pay a website checkout when the chosen route requires it.

Approval discipline: searching and comparing need no approval. Booking, rebooking, changing, or cancelling a stay each need the user's explicit approval for that exact stay, rate, and terms first. Guest identity and payment details are collected only after the user has chosen a rate shown with its total and terms.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `hotel-booking`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `hotel-booking` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Settle the stay before searching

- Read the travel profile, when one exists, before the first search and before collecting guest details, so you work from what is already known instead of asking again. If there is no profile, proceed without hunting for one elsewhere.
- What the user says in this conversation overrides the profile; name the saved preferences you used so the user can correct one. When the user asks to save or change a preference, update the profile in the section where it belongs.
- Establish the destination, check-in and check-out dates with their year, the number of rooms, and who sleeps in each room, including every child's exact age — age changes eligibility and price, and children are never searched as adults or guessed.
- Establish what narrows the search: what the trip is for, where in the destination the stay should be, the kind of property, and the budget. Use known accessibility needs.
- Settle as much as you can from the request, the profile, the travel history, and the calendar and mail for those dates before asking. Then ask once, in a single message with one line per open question, for what remains.
- A preference left open after that one ask is read from the results; a missing date, room count, or child's age is asked for again in one line, because pricing cannot start without them.
- Dates given without a year read as the next occurrence ahead, with check-out after check-in; say the resolved dates back.
- For a broad destination, centre the search on what the trip is for — the event, office, or place named, or one the calendar or mail shows for those dates — and say where you searched.

## Compare full stays across sources

- Search every lodging source the session offers, and compare the property's own site with strong general sellers. Add a rental platform when a kitchen, a group, or a long stay makes one useful.
- Choose sources for the destination: local booking sites and regional chains often hold stock the global sites lack.
- When the user names one seller, search that seller alone, say the results are that seller's, and offer the wider search in one sentence. A named property is a property, not a seller; a named brand is a filter across all sources unless the user asks for that brand alone.
- Present the first results promptly, before any slower follow-up search or site read.
- Match dates, occupancy, room, bed, meals, cancellation terms, and payment timing before comparing prices. A cheaper third-party rate may lose breakfast, status credit, upgrades, flexibility, or direct support; a direct rate is not automatically better.
- Rank by the full-stay total including mandatory taxes and fees, together with location and terms. Refundable, prepaid, and pay-at-property rates are different offers even at the same property.
- Keep offers with missing mandatory fees, estimated totals, or unknown current cancellation terms out of the bookable shortlist until they are checked. A passed cancellation deadline is not a refundable rate, and a missing fact is never filled in from a property's reputation.
- For a rental, include cleaning and service fees, deposits, house rules, and check-in arrangements, and explain how it differs from a serviced hotel.
- Show a few stays, each there for a reason: the lowest total, the best location, or the best fit with the guest's preferences. When a slightly higher rate at the same property adds free cancellation, breakfast, or a better room the guest would use, mention it with the price difference and what it buys.
- Verify any amenity or access feature that decides the choice; a property description does not establish what a particular room includes, and star class is separate from guest ratings.
- Compare door-to-door travel time and transport cost as well as the room total; a cheaper stay far from the trip's purpose can cost more overall.
- Report promptly when a slow search returns: give what it found and what is still pending, each total with taxes and fees in the seller's currency, and end with one next step. If a search found nothing, hit a sign-in or a bot check, or timed out, say so in one sentence rather than staying silent.

## Book the chosen stay

- Book with the seller of the verified rate, through the seller booking route. Respect a seller or payment method the user chose deliberately; explain the tradeoff instead of switching either silently, and ask before booking with another.
- When the user wants a brand's elite benefits or points, or rejects a rate because it carries no loyalty number, book on the brand's own site so the stay earns them, with the saved guest's loyalty details applied.
- The final review shows the property and address, dates, occupancy, the exact room and rate, the full total, payment timing, any deposit or card hold, inclusions, benefits, and the cancellation deadline with its timezone. Refresh the rate first; if the refresh worsens the terms, stop and review the change with the user before any approval.
- Use a structured in-conversation checkout only when fresh provider data marks that exact rate eligible for it; otherwise continue on the seller's own site. Never switch property, room, or terms to force a particular checkout route.
- If payment details are refused, offer the recovery routes the seller returns, or the same property and dates on the seller's website.
- After booking, confirm with the room, the amount still due at the property, and the cancellation deadline, and check the account record when one is available.

## Change or cancel a stay

- Change or cancel only through the seller that issued the booking. Get the seller and the confirmation number from the user or the confirmation message first.
- Use the seller's structured service when it can make the change; otherwise use the seller's own website. If that site blocks the available web session, ask once about using the user's own web session; if there is none or the user declines, hand over the confirmation number and point to the seller's app or help centre.
- When the seller cannot move a booking to new dates, book the new stay first under its own approval, and cancel the old one only after the new booking is confirmed, under its own separate approval.

## Getting better results

- Suggest booking a refundable rate and rechecking the price before the cancellation deadline; offer to watch it, and rebook only with the user's approval when the price drops.
- Use member rates, loyalty benefits, points, and free-night certificates the user holds. Count breakfast, parking, or flexibility as a benefit only when the traveller will actually use it.
- For a long stay or a group, ask the property directly about a better rate or a room block.
