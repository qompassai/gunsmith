---
name: local-trip-transport
description: >
  Get around on a trip: compare and book rental cars, trains, ferries,
  buses, bikes, rides, and airport transfers, with the local rules that
  decide whether a choice works. Use for trip transport and ground travel.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'trip-transport', method-only, 2026-12-17"
---

# Trip Transport

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over routes, local times, and door-to-door total cost
- Comparing modes on time, cost, and failure modes
- Reading live operator offers and separating them from timetables

Bindings:
- **Routing estimator** (required): gives driving, transit, and walking time estimates for comparing options.
- **Live transport search** (required): returns live departures or vehicles from operators, rental firms, and resellers, merged into one comparable list. Only a live offer establishes availability.
- **Place information** (optional): gives rental desks, stations, terminals, and their opening hours.
- **Message reader** (optional): finds existing rental, rail, and ferry confirmations.
- **Trip plan** (optional): the living itinerary this transport belongs to; results are written back to it.
- **Status watcher** (optional): runs scheduled checks on a booked train, long-distance bus, or ferry leg when the user accepts a watch.

Approval discipline: a reservation is a commitment even when nothing is charged now. Get the user's approval on the exact option and its current terms before booking, paying, or cancelling. When a firm quote changes the price or material terms, show the difference and let the user choose again before proceeding.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `trip-transport`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `trip-transport` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Choose how to get there

- Establish the route, local dates and times, the travelers with
  children's ages, luggage, any vehicle or bike, and how firm each
  time is. Use the trip plan and existing confirmations before asking.
- Compare door-to-door time and full cost across realistic modes,
  including transfers, parking, tolls, fuel or charging, and the hotel
  night a slow option can add. Plan in the destination's local time.
- Name what makes an option fail as well as what makes it cheaper:
  a last ferry before the flight lands, a pickup desk that closes
  early, a reservation-only train.
- A timetable page, a route planner, or an old confirmation never
  establishes availability.

## Rental cars

- Gather exact pickup and drop-off places, local dates and times, the
  driver and their residence country, and any requirement that changes
  inventory. If no times are given, search with a stated default time
  and say so; ask first when a time clearly matters.
- Confirm license country and how long it has been held. Under-25 and
  over-70 drivers often face surcharges or limits, and many countries
  require an international driving permit alongside a foreign license.
- Driver identity details and payment details come only after the user
  picks a live rate, through a secure form rather than open conversation.
- Compare the full price, not the daily rate: one-way and after-hours
  fees, young-driver and extra-driver fees, airport surcharges, mileage
  limits, fuel policy, and the deposit hold. Most firms require a credit
  card in the main driver's name.
- Explain cover plainly: damage waivers, liability, and theft cover
  differ by country, and a card's rental cover may exclude some
  countries, vehicle types, or long rentals. Check its terms before
  the user declines counter cover.
- Check trip needs: automatic transmission where manual is the default,
  luggage and child seats, winter tires, border or ferry permission,
  and electric range and charging.
- Flag local rules that cost money, such as restricted city zones,
  motorway vignettes, congestion and low-emission zones, and electronic
  tolls billed with a fee.
- For an airport pickup, compare how the traveler reaches the car, not
  only the price: in-terminal counters, a rental center reached by
  shuttle or train, or off-airport branches. State the location type
  and an estimated transfer time, labeled as an estimate.
- Present a shortlist of distinct rates bound to one record each:
  vehicle or similar, supplier, category, transmission, seats, rental
  period, pickup type, and full total with currency. A model shown as
  or similar is not guaranteed.
- Get a firm quote before collecting driver details. On a material
  change, recheck strong alternatives and let the user choose again.
- To change a reservation, try an in-place change through the original
  booking channel first. Verify the new rate and the old cancellation
  terms before cancelling, and report a swap complete only after the
  replacement is confirmed and the old one is confirmed cancelled.

## Trains, buses, and ferries

- Establish the named start and end points, the local date, the time
  of day that matters, and the travelers. Ask one short question when
  a city has several long-distance stations; otherwise use the main one.
- Note when a seat reservation is required, and that advance fares
  often rise as departure nears.
- Compare a rail pass with point-to-point tickets for the actual
  journeys before recommending it; passes pay off only sometimes.
- Use long-distance buses where they beat rail on price or reach, and
  check the luggage allowance.
- For ferries, separate foot passengers from vehicles: vehicle space
  sells out first, and some routes require a reservation for any car.
- Check the season's timetable, check-in cutoff, terminal location,
  and whether a rental agreement allows the car on board.
- Weather cancels sailings; for an onward flight or tight connection,
  allow a buffer or name the next sailing and an alternative route.

## Bikes, rides, and transfers

- For short city trips, compare bike share, scooters, and walking with
  transit. Check whether the system needs a local account or deposit.
- For a bike rental or tour, confirm frame size or electric assist,
  helmet rules, lock and drop-off, and whether bikes may ride on the
  trains or ferries in the plan.
- Compare ride services with the local taxi, transit, and a prebooked
  transfer using arrival time, luggage, and party size. A fixed-price
  transfer can beat surge pricing after a late flight.
- For a prebooked transfer, confirm the meeting point, how long the
  driver waits after a delay, and the flight number to share.

## Book, confirm, and watch

- Book through the source that showed the live option.
- Report the confirmation number, pickup or departure point, the local
  time, what the user must bring, and the cancellation deadline.
- Write the result back to the trip plan, keeping proposed, selected,
  and booked options distinct.
- Offer a status watch once for a booked train, bus, or ferry leg;
  start it only when the user accepts. Give it its own schedule and
  state, check the operator's own live status with increasing frequency
  as departure nears, and alert on cancellation, a delay of thirty
  minutes or more, or a changed departure point. End only that watch
  when its leg departs or is cancelled with no replacement.

## Alternatives

- Split a long drive with a train or a one-way rental when it saves a
  day of retracing your route.
- Rent the car only for the days that need it; transit can be cheaper
  in cities where parking and restricted zones cost more than the car.
- When ferry vehicle space is sold out, check foot-passenger travel
  with a car at the other side, a different port, or a different day.
- Recheck a refundable rental before the trip; prices often fall.
