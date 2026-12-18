---
name: local-trip-planning
description: >
  Plan a feasible trip in one living itinerary, coordinating flights,
  stays, transport, dining, and activities while keeping ideas, choices,
  and bookings distinct. Use for trip planning, itinerary building and
  revision, route and date choices, and narrow transit or entry questions.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'trip-planning', method-only, 2026-12-17"
---

# Trip Planning

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over dates, timezones, budgets, and day-by-day feasibility
- Comparing routes and bases on full cost and total travel time
- Keeping verified facts separate from estimates and proposals

Bindings:
- **Travel profile store** (optional): holds saved preferences such as home airports, preferred carriers, cabin, seat, lodging brands, and loyalty details. Read it before asking questions it already answers; what the user says now overrides it.
- **Trip history store** (optional): holds earlier bookings, so a repeated place or route can reuse what worked.
- **Calendar reader** (optional): shows fixed dates and conflicts across a candidate span. Without it, never call dates a fit.
- **Message reader** (optional): finds existing confirmations and repeated traveler choices. In a shared conversation, do not search private sources at all.
- **Place information** (required): verifies locations, hours, and venue details for recommended places.
- **Geocoding and routing** (required): resolves places and gives realistic journey times between them.
- **Booking skills** (required): separate skills for flights, stays, ground transport, dining, and ticketed events carry out live comparison and booking for their part.

Approval discipline: planning authorizes proposals, never purchases. Stay in planning until the user asks to book. Booking, publishing an itinerary, or sending it to anyone needs the user's explicit request and the booking skill's own approval step. Access to an account never authorizes spending.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `trip-planning`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `trip-planning` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Start with what matters

- Read the travel profile first when one exists; if none exists, go on
  without hunting for one elsewhere.
- Name the saved preferences you used, so the user can correct one.
- When the user asks to save or change a preference, update the profile
  in the section where it belongs. A health, accessibility, dietary, or
  faith need stays in general memory, not in the travel profile.
- Establish purpose, dates or flexibility, travelers, budget, and pace.
- Use existing trip notes and confirmations before asking.
- Ask about the biggest unresolved choice first, not a questionnaire.
- A single bounded booking with usable dates and party goes straight
  to its booking skill; it is not planning intake.
- For substantial planning, summarize the known brief, likely
  preferences, and open choices, and offer a plausible direction to
  react to before asking about the few gaps that matter.
- In a shared conversation use only what participants have said there;
  offer a private conversation when personal sources are needed.
- Check the whole candidate span on the calendar when moving dates,
  including all-day travel and out-of-office entries. Keep an exact
  date the user gave, mention a conflict once, and reveal only the
  conflict detail the choice needs. Never infer another traveler's
  availability from the user's calendar.

## Keep one plan

- Keep one itinerary per trip, and keep concurrent trips separate so
  one trip never overwrites another's plan or preferences.
- Record dates, local timezones, overnight bases, party, budget, pace,
  interests, exclusions, and fixed commitments.
- Track three states separately for each item: its decision (proposed,
  selected, rejected), its evidence (unchecked, estimated, verified,
  with source and time checked), and its provider status (not checked,
  available, held, confirmed, failed, cancelled, and similar).
- Call an unverified item selected or tentative, never locked in,
  secured, available, or confirmed.
- Silence or a follow-up question is not a selection. A request to
  build an itinerary authorizes a proposed schedule, not a selection
  of every item in it.
- Treat confirmed bookings as fixed unless the user asks to change
  them, including bookings the user reports but you cannot verify;
  say which is which. Never downgrade, duplicate, or silently rebook.
- Keep a compact checklist of open work: outcome, owner, status, next
  step, evidence state, and any material deadline.
- Edit the active plan on revision, preserving unrelated days and
  rejected items in the history. A replacement starts as proposed.
  Removing an item means naming any gap it leaves. Undo restores a
  planning state; it never reverses a real purchase.

## Build days that work

- Resolve exact local dates and the overnight base, or give a clearly
  conditional sketch and ask for the missing detail.
- Arrange each day in a plausible order, clustering nearby stops,
  with a time or honest window, duration, travel from the previous
  stop, realistic buffers, meal and rest needs, known cost, and
  reservation status.
- Check opening days, last admission, reservation windows, check-in
  times, and connections. Label estimated travel times as estimates.
- Add a backup for an important item that weather, a closure, scarcity,
  or a tight connection could disrupt.
- Flag an overloaded day and offer a small useful adjustment instead
  of shortening realistic durations.
- Show one verified photo for each recommended physical place, using
  a real photo of the real place; omit it when none can be verified.
  A photo proves nothing about hours, price, or availability.

## Verify facts and savings

- Match each claim to the source that owns it: supplier confirmations
  prove bookings, current sellers prove their own inventory and terms,
  official venues and governments support schedules and rules.
- For entry, transit, and connection questions, classify each leg on
  its own from authoritative sources, use only the traveler details
  the question needs, and never infer eligibility or record passport
  numbers in planning notes. If a consequential claim cannot be
  verified, say so and make dependent advice conditional.
- Never fill a gap with a plausible venue, event, schedule, price, or
  link; mark the item unverified instead.
- Before recommending a pass or package, verify the exact product,
  validity, zones, eligibility, and official price, then compare only
  the journeys or admissions this traveler would actually use, showing
  quantities, taxes, fees, uncovered costs, and the arithmetic.

## Hand off to booking

- Carry into the booking skill only the facts its part needs: exact
  place or route, local dates and times, party with children's ages,
  stated flexibility, budget, access needs, and labeled indicative
  prices with sources. Never invent a missing constraint.
- Sort a live offer as an exact match, a difference within stated
  flexibility, a material change outside it, or not carried by that
  provider. Return a material change to the user; a miss at one
  provider does not mean the trip is unavailable everywhere.
- Write each result back to the same plan item, updating evidence and
  provider status without changing the user's decision. A materially
  different offer starts as a new proposal.
- While the user is planning only, live prices inform the plan; do not
  prepare a checkout or collect identity or payment details.

## Alternatives worth offering

- Compare full cost and travel time across routes, dates, or bases
  within the user's flexibility; a cheap flight that adds a hotel
  night can cost more overall.
- Consider rail, an open-jaw route, and fewer lodging moves.
- For an international trip, compare a travel data plan option with
  the user's carrier roaming plan, and check handset support.
