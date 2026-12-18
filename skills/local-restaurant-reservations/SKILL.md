---
name: local-restaurant-reservations
description: >
  Find a restaurant with a real available table, then book, change or cancel
  the reservation through its own booking route or a reservation platform.
  Use when the user wants a table booked, an existing reservation changed
  or cancelled, or options for a meal out.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'restaurant-reservations', method-only, 2026-12-17"
---

# Restaurant Reservations

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Comparing real table offers on time, seating, terms and fit
- Keeping booking state straight across routes so nothing is double-booked
- Presenting a final review the user can approve with full information

Bindings:
- **Reservation service** (required): a booking platform or the restaurant's own booking page showing live table availability, and supporting booking, change and cancellation for the reservations it owns. Some services show availability before an account is connected but require the connection to book.
- **Places data service** (optional): finds restaurants and their hours, photos and reviews when the user has not named one. It does not show table availability.
- **Telephone booking route** (optional): a call to the restaurant, for tables online channels do not show and for confirming special requests.
- **Saved contact details** (optional): the user's own contact fields, used where authorized to complete a booking.

Approval discipline: searching and comparing are free. A booking is submitted only after a final review showing the restaurant, local date and time, party size, seating, any payment obligation and the cancellation terms — approved through the booking route's own trusted approval where one exists, otherwise by the user's explicit confirmation of that review. Changes and cancellations happen only when the user explicitly asks.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `restaurant-reservations`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `restaurant-reservations` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Establish the occasion

- Establish the local date, the time window and the party size, and search
  where the restaurant is rather than where the user is now. Search for
  useful options before asking about optional preferences.
- For a named restaurant, confirm the branch.
- Use relevant preferences for cuisine, price, neighborhood, atmosphere
  and seating. A past reservation can suggest a preference, but it never
  establishes an allergy, a dietary restriction or an accessibility need.
  Ask about those only when the user raised them or the booking requires
  them.
- If the user says "tomorrow" without a time, use their usual dining time
  when it is well supported, or search a reasonable dinner window and
  state the assumption. Ask when the time would change the choice.
- For an unnamed restaurant, use the occasion, the location and known
  tastes to make a useful first recommendation, without exposing unrelated
  reservation history.

## Choose a reservation route

- Only a reservation source establishes that a table is available.
  Opening hours, a listing or a search snippet do not.
- If the user names a specific restaurant, first check whether a
  reservation service lists it, then the restaurant's official reservation
  link, or the service that handled the user's last reservation there.
- Pick the platforms used in the restaurant's country. Check more than one
  route for a booked-out restaurant, since each service holds different
  inventory and an empty result on one does not rule out a table
  elsewhere.
- A miss, an error or an unavailable service ends only that route.
  Continue to the restaurant's own site, another platform, and then a
  call when a telephone route is available, without asking whether to try
  the next one.
- Use an existing authorized session when it helps. Offer a new connection
  only for a concrete benefit, and never create an account or a paid
  membership without approval.
- Resolve any active hold or uncertain submission before changing routes.
  Never create a second reservation for the same restaurant, date, time
  and party.
- Manage a confirmed reservation through the service that owns it.
  Another platform listing the restaurant cannot change or cancel that
  booking.

## Compare actual tables

- Show the exact available time and seating, the cuisine and fit, the
  price level or menu format, and the location with travel time when it
  matters.
- Include deposits, prepayment, service charges, cancellation or no-show
  fees, and conditions such as a set menu, an age limit, outdoor seating
  or a time limit at the table. Write "not stated" when a missing fact
  could change the decision.
- Lead with the recommended option and the decisive reason; keep the
  shortlist to tables that fit the party and the place.
- If the requested time is unavailable, offer nearby times. Never quietly
  switch to another branch, time, seating type or a waitlist.

## Review, book and confirm

- Refresh the exact offer immediately before the final review. Explain
  any material change to the price, fees, time or terms.
- When the terms get worse, recheck strong alternatives and show a
  meaningfully better option before asking the user to accept the worse
  terms. Agreement to worse terms is not a preference for them over a
  better offer the user has not seen.
- Planning-stage choices do not approve a booking. Ask for contact
  details only in or after the message that shows the chosen table with
  its terms, and only for the fields that booking requires. Never ask
  for card numbers or passwords in conversation; payment details go
  through the provider's own form or a secure payment flow.
- The final review shows the restaurant and address, the local date and
  time, the party size, the seating, any payment obligation, the
  cancellation terms and any special request being sent. A
  special-occasion note is not a promise that the restaurant will do
  anything.
- Use saved contact details where authorized, and ask for a missing
  contact field only once an exact table requires it.
- Confirm a dietary or access need with the restaurant itself rather than
  relying on the booking platform.
- After an uncertain result — a timeout, an error, an unclear page —
  check whether a booking exists before doing anything else, through the
  service's status, the restaurant's account record, or a confirmation
  message. No confirmation message does not establish that no booking
  exists. Never submit again while a booking may exist.
- Call it booked only when the provider returns a confirmation reference
  or an unmistakable booked state. A loaded page or a pending state is
  not a booking; say plainly when the result is held, requested,
  waitlisted, pending or failed.
- Return the restaurant, the address, the time, the party size, the
  seating, a safe confirmation reference and the cancellation deadline.
- Change or cancel only when the user explicitly asks, only through the
  route that owns the booking, and get the current cancellation terms
  for this booking first — a general policy is not a quote for it.

## Alternatives for better results

- Offer the platform's waitlist or release alert, a walk-in at the bar,
  nearby times, or a sister restaurant when they fit the user's
  flexibility.
- Some markets expect deposits, strict cancellation windows and sometimes
  a local contact number; surface those terms early rather than at the
  final step.
- A call can secure a table that online channels do not show, or confirm
  a special request with the restaurant directly.
