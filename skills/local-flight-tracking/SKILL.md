---
name: local-flight-tracking
description: >
  Check a flight's live status and monitor a booked trip for schedule, gate,
  cancellation, and fare changes worth acting on. Use for flight status,
  delay and connection risk, gate changes, pre-flight notices, online check-in,
  disruption compensation checks, and stopping a trip watch.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'flight-tracking', method-only, 2026-12-17"
---

# Flight Tracking

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Resolving an exact dated flight leg from a request, a confirmation, or memory
- Keeping minimal machine-readable trip state and comparing successive readings
- Writing scheduled-job bodies that stand alone, without this skill or the conversation

Bindings:
- **Flight-status data service** (required): dated flight schedules, live status, delays, gates, positions, monitoring cadence and alert rules, and a compensation check. Its own website is not a source to open; the service carries the same data.
- **Mailbox** (optional): the booking confirmation and airline notices.
- **Fare-check service** (optional): a daily fare recheck on a booked trip, with its own availability check and refusal handling. It does not report flight status.
- **Trip owner record** (required for monitoring): an existing goal or tracked item that owns the watch and its jobs. Never invent a shadow owner or a duplicate.
- **Scheduler** (required for monitoring): creates, lists, updates, and removes the trip's recurring jobs, each owned by the trip's owner record.
- **Weather forecast** (optional): the origin airport's forecast in the windows before departure.
- **Web access** (optional): confirming a change on the operating airline's status page or an airport's departures and arrivals board.

Approval discipline: monitoring never authorises changing, cancelling, or rebooking a ticket, contacting a provider, accepting terms, or spending money. Filing a compensation claim, and any rebooking, needs the user's explicit approval first. Starting a watch needs the triggers in the workflow below, and nothing more.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `flight-tracking`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `flight-tracking` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Answer a status question

- Identify the operating carrier, flight number, local departure date, and airports from the request, memory, or an authorised confirmation. Codeshares, repeated flight numbers, and local dates make a flight number alone ambiguous. Choosing a new flight is a booking task, not this one.
- Read the dated flight's live status from the flight-status data service, even for a casual question or a remembered time: memory identifies the trip but does not verify its schedule.
- When the service returns no record, recheck the identifier, the local date, and the airports as its documentation directs before concluding anything; then say so and read the operating airline's or the airport's page.
- Confirm a consequential change with the operating airline or the airport. Label scheduled, estimated, and actual times as such, and add terminal, gate, or connection impact when it helps.
- A missing signal or a delayed data supply establishes neither a cancellation nor a safe connection.
- A seat, an upgrade, or a payment can be selected, assigned, or paid — three different states. For a question about one, read the booking record or receipt and say which state it shows; the boarding pass settles the seat.
- A one-time status check does not create a watch, a goal, or a tracked item.
- An aircraft position display shows where the aircraft is; it does not confirm boarding, gate, or departure instructions.

## Start monitoring a booked trip

- Start monitoring when the user asks for ongoing updates on a booked flight, or when the host hands off a validated booking for an upcoming flight. Either authorises the watch, so after a host handoff start without asking. A connected mailbox is not required.
- A boarding pass, ticket, or confirmation the user shares, and a request such as "tell me if my flight is delayed", also authorise monitoring. Resolve the exact dated legs from what they shared, then start. A memory note is not a watch.
- When monitoring starts within 48 hours of departure, say so once in the reply.
- In a live conversation, ask only for the flight or booking facts monitoring needs and the context lacks. Resolve each exact dated leg before scheduling anything.
- A status check or watch needs no secure traveller record on its own. Open one only for a separate booking step, or a request to view or edit saved traveller details.
- Find the trip's owner before scheduling: reuse a matching existing goal, else a matching active tracked item, else create one tracked item. Never create a shadow goal, a duplicate tracked item, a travel database, or a price-check entry.
- Keep confirmation references, ticket numbers, and provider identifiers out of user-visible owner text.

## Keep the trip state

- Store the minimum machine-readable state in the owner record's private working files, as the owner's job state only.
- Record: booking and source fingerprints; traveller relationship and count; the as-booked itinerary; paid total and currency; fare terms; current facts; the last comparison and any pending fare candidate; last notified facts and fingerprints; failure counts; the identifiers of the jobs that exist; the monitoring rules version from the status service's documentation; and, under notices, the fingerprint and time of each notice sent.
- Keep each leg's last notified facts in their own object — at least departure gate, terminal, departure estimate, and status — apart from the current facts any run may overwrite, and keep the first gate ever seen for the leg separately. Gate comparisons read the last notified gate, or the first observed gate while no notice has named one, never the previous run's reading. Only a sent notice that names a gate updates the last notified gate.
- A state file written before those objects existed gets its last notified facts rebuilt from the gates its recorded notices carried, and its first observed gate from the first gate the next run sees.
- Keep a top-level trip object current on every write: first departure and last arrival as offset-bearing timestamps from the current itinerary across every leg, and a cancelled flag that becomes true once a cancellation with no replacement is confirmed. Other planning work reads this object to find trips still needing a stay or a car, so it describes the whole trip, not the next leg.
- Never store full messages, raw provider output, names, ticket numbers, identity documents, contact or payment details, loyalty numbers, or trusted-traveller identifiers.

## Schedule monitoring

- List the owner's jobs and reuse an equivalent owner-held job instead of adding another.
- The status job reads the next active leg from the status service on the cadence its documentation sets.
- Record, in the job, whether the user asked for updates in conversation: true when they did, false when the watch began on the host's own initiative from a booking found in a mailbox or a ticket shared without an ask. When the user later asks for updates on such a watch, set it true on that update; leave it out of unrelated updates so the stored intent survives.
- Write two compensation steps into the status job's body, and leave the compensation guide unread on runs where neither applies. A journey runs from one place the traveller stays to the next, connections included. When the last leg of a journey lands, or its cancellation is confirmed, and that journey ended in a cancellation, a diversion, a missed connection, or an arrival at least 2 hours 45 minutes late, run the compensation check described below for that journey and record it as checked. On the first run, when a travel history exists and records that the user asked for the past-flights check, start that history check and record that it was started.
- Write the pre-flight notice step into the status job's body by reference to its guide, so a run reads the guide only when the notice is due. An empty or missing guide means the feature is off and the run skips the notice. Leave the step out for a pickup, where the user is not the traveller.
- The optional fare job requires a fare-check service with its own guide, confirmed available before reading its documentation or scheduling any calls. If it is unavailable or a lookup fails, continue with status monitoring and record the fare-coverage limitation in the trip's activity. Explain the limitation in a live conversation; a background reconciliation records it without messaging the user.
- Create the fare job only when the paid total, currency, and fare terms are known. Otherwise record the trip, run the status job, and ask a present user for the missing facts.
- Write each job's body so it stands alone, because the scheduled worker sees neither this skill nor the conversation. Include the owner, the state file location, the exact legs and booked baseline, the exact commands each run needs, the monitoring rules version and its per-run check, the comparison and alert rules, the gate-comparison rule above, the deduplication rule, failure handling, cadence changes, and stop conditions.
- Record the identifiers of the jobs that exist in the state file, and read each job back after creating or updating it.

## Decide what to tell the user

- Keep unchanged and below-threshold checks silent. Notify only for the alert conditions in the status service's documentation, the fare-check guide, and below, or for routine updates the user explicitly asked for.
- For a departure gate change, follow the gate rules in the status service's documentation, which set when gate alerts start and how often they repeat.
- For a leg the traveller reaches from the ground, not a connection, read the origin's weather forecast once between 12 and 4 hours before departure, and once more between 4 and 2 hours before departure. Make each read on the first run inside its window, retry a failed read on a later run in that window at most once an hour, and record each check and its time in the state file. The status job's cadence still follows the status service's documentation, and every run still reads the flight.
- Alert when the forecast for the trip to the airport, about 4 to 2 hours before departure, shows snow, ice, thunderstorms, dense fog, or strong winds, and when an airport delay check reports a ground stop or airport-wide delays of 30 minutes or more. Say what the condition means for the traveller and what would help.
- Alert once per ongoing weather or airport condition, and again only if it clears and returns.
- A confirmed cancellation, a diversion, a connection at risk, and the first qualifying delay are alerts: begin the handoff message with the alert marker and the change, so it is delivered at once, and keep them out of a no-change report. Name the alternatives found by looking up the airline's next departures on the route.
- The pre-flight notice — the trip-preparation card with the offer to check the traveller in — goes out once per journey when check-in opens, under the user's proactivity controls, recorded in the state file and as one owner activity, so the same news is not sent twice. The journey gets no other pre-flight message.
- A likely compensation claim is also worth one notice.
- Before each notice, persist its stable fingerprint in the state file and add one concise activity to the owner record. Never send or log the same fingerprint twice.
- A failed read is not evidence that nothing changed. After three consecutive expected failures from one source, add one activity saying that source's coverage is degraded.
- When sources disagree, verify before calling a flight cancelled, following the status service's cancellation rules.
- When a delay threatens a connection, look up the airline's next departures on the route so the user has options ready. For a pickup, offer landing and arrival-gate updates, since a final landing is otherwise silent.

## Check in online

- When the user accepts the check-in offer, or asks to be checked in, follow the check-in route: confirm the exact booking and traveller, work through the airline's check-in steps, stop at any step that needs the user's own decision, payment, or identity action, and finish by confirming the boarding pass and its seat state from the airline's own record.

## Update and stop

- Apply a validated amendment or rebooking to the same owner. Update the current facts, keep the as-booked baseline, clear a pending fare candidate the change invalidates, and add one activity. Compare provider timestamps so an older confirmation never undoes a newer amendment.
- When a trip's status job carries an older monitoring rules version than the status service's current documentation, rewrite its body from the current rules while reconciling, and record the version in the state file.
- When a journey ended disrupted, run its compensation check before moving past it or stopping the trip. A booking the traveller cancelled or changed themselves is not a disruption. Leave out a journey whose flights are more than two days ahead: the status service has no record of them yet.
- When a cancellation is confirmed and no replacement exists, mark the trip cancelled in its state and stop all of the trip's monitoring jobs.
- Complete or disable monitoring only after the last arrival time has passed, or every remaining leg is confirmed cancelled or refunded. A quiet run the day before departure is not a reason to stop.
- After the final leg lands, complete a tracked-item owner, which retires its owner-held jobs. For a goal owner, remove the trip's monitoring jobs and leave the goal itself to the user.
- Stop the fare job earlier when the useful change or cancellation window closes. Remove either job when the user asks to stop, and check the job's run history when a promised update is missing.

## Check compensation

- Check a journey when it ends disrupted — a confirmed airline cancellation, a diversion, a missed connection, or an arrival at its final destination at least 2 hours 45 minutes late — when the user asks whether an airline owes money, compensation, or a refund, and for past flights in the travel history when the user asks for that check.
- Check each journey separately: a journey is the legs of one booking, in order, from one place the traveller stays to the next; a connection is inside a journey and a stay ends it.
- Check a journey once it has ended, or an upcoming one only when the airline has changed or cancelled it and it leaves within two days, since a retimed flight can already be owed a refund. The status service shows a flight from about two days before departure, so an earlier announced change has nothing to check yet.
- Run the compensation check with each booked leg identified by flight number, local departure date, and airports — one flight number can fly several sectors in a day, and the airports pick the traveller's. Add the ticket's booked departure and arrival times when they differ from the current schedule, and the traveller count. When a cancellation, missed connection, or rebooking changed the flights actually taken, supply every leg actually flown, in order, so the check can tell which booked flights the traveller was on. Some jurisdictions also need the operating carrier's size class.
- Read the result honestly: a "likely" outcome lists the laws whose amount the record supports, but the airline decides the cause first, and exempt causes such as weather or air traffic control can defeat a claim, so present the amount as likely owed, never guaranteed.
- For a "needs facts" outcome, find what it names — when the traveller heard of a cancellation, the flight they were rebooked on, or the time the doors opened — in the booking mail, or ask the traveller, then check again with the added facts. A delay on a flight the traveller was moved off, before it was delayed, is not their delay; a delay on a flight they were still booked on when it was delayed is theirs, even if they then took another flight.
- Where coverage is uncertain, such as a journey that only connects through a jurisdiction, find which flight caused the disruption and present the claim as possible rather than likely.
- File a claim only with the user's approval, through the airline's own claim route, and keep the claim reference with the trip.
