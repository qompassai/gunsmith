---
name: local-scheduling
description: >
  Find times that work across people, calendars and timezones, then place
  holds, send invitations, share booking links, or book appointments the user
  asked for. Use for scheduling, rescheduling, availability, reminders tied
  to a calendar, and medical appointment booking.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'scheduling', method-only, 2026-12-17"
---

# Scheduling

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over constraints, dates, times and timezones
- Reading calendar data and drafting clear proposals in each participant's local time
- Checking daylight-saving transitions between today and a proposed date

Bindings:
- **Calendar service** (required): read free/busy state and events across the user's linked and shared calendars; create, move and cancel events; send invitations and attach a video-call link where supported.
- **Contacts directory** (optional): resolve attendee names to addresses.
- **Booking-link service** (optional): provide the user's own booking links and read meetings booked through them, or book through a link someone else sent.
- **Reminder service** (optional): set a personal reminder when the user does not want a calendar event.
- **Provider directory and booking route** (optional): search healthcare providers by specialty, coverage and availability, and complete a booking online or by voice call.
- **Choice prompt** (optional): present two or three candidate times for a one-tap pick.

Approval discipline: never create, move or cancel an event, send an invitation, or book an appointment the user did not ask for. Finding a time is not permission to book it. Any write that notifies guests needs the user's go-ahead for that exact event first.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `scheduling`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `scheduling` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Gather the constraints

- Settle who must attend, how long the event runs, the date range, each person's timezone, and hard limits such as working hours, travel time or buffers.
- Ask once, together, for what you cannot find yourself; do not drip questions.
- Take the timezone from where the event happens. An event during a trip uses the destination timezone; a call across countries needs each participant's local time shown.
- Check for a daylight-saving change between today and the event date, and keep the event in its own timezone rather than converting it to the user's timezone.

## Find a time that works

- Read every calendar that matters, including other linked accounts and shared calendars. A calendar you could not read does not mean that person is free.
- Treat tentative events and holds as possible conflicts, and name which people or calendars you could not check.
- Offer two or three workable times, stated in each participant's local time. Share early and late hours fairly across timezones instead of always burdening the same side.
- Leave buffer and travel time between in-person meetings.

## Hold, invite, or share a link

- Match the action to the request: a hold or focus block is a private busy event; an invitation notifies guests; a booking link lets others choose; times proposed in a message stay provisional until someone accepts.
- When others should choose, share the user's booking link. To book on someone else's link, use their page with the time the user picked, and stop for the user's go-ahead before completing that booking.
- Add a video link when the meeting needs one, and include it in the invitation.
- For a personal reminder, add a calendar event only when the user wants it on the calendar; otherwise use the reminder service.

## Create or change the event

- Work in the calendar and account that already hold the event. Keep its timezone, guests and other details the user did not ask to change.
- For a recurring event, settle whether the change applies to one occurrence, to this and later ones, or to the whole series.
- Before any write that notifies guests, make clear who will be notified.
- Read the event back after the write and confirm the final local time, timezone and guests. A sent invitation is not an acceptance.
- If a write's result is uncertain, read the calendar before trying again, so you never create a duplicate.
- A confirmation message or meeting notes the user also wants are separate tasks, done in the account the user named.

## Book a medical appointment

- Match specialty, visit reason, location, insurance, new or returning patient status, timing, language and accessibility needs.
- Find candidates through the insurer's directory, the practice's own site, or a provider directory service when available; then verify coverage with the insurer or the practice. A listed slot or booking link is not a confirmed appointment.
- Book through the practice's online booking, or by voice call only after the user confirms. Share only the medical details the booking needs.
- When the first open appointment is too far away, ask about a cancellation list or a nearby location with earlier openings.

## When no calendar access exists

- Propose a few times in a message, share the user's booking link, or run a group poll, and keep the times provisional until someone accepts.
- An asynchronous written update can replace a meeting when the user is open to it, but keep an explicit request to meet as a meeting.
