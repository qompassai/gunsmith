---
name: local-meeting-follow-up
description: >
  Turn a meeting's notes, transcript or recording into decisions, owned action
  items and the recap, email or tasks the user wants. Use when the user asks
  for a meeting recap, follow-up, summary, action items or decisions from a
  named meeting.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'meeting-follow-up', method-only, 2026-12-17"
---

# Meeting Follow-Up

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over long source material and separating decisions from discussion
- Drafting clear prose in the user's voice
- Reading files and following links the user can access

Bindings:
- **Meeting record source** (required): a notetaking service, call-recording service, shared-notes store, or mailbox that holds the meeting's actual notes, transcript or recording.
- **Calendar source** (optional): identifies the meeting, its date and its attendees, and may carry an attached transcript.
- **Notes store** (optional): where the user's existing meeting notes or project pages live, so a recap can update them in place.
- **Outbound actions** (optional): an email account for sending a recap, a task manager for creating actions, and a scheduler for booking the next meeting — each used only when the user asks for that action.

Approval discipline: drafting a recap is free; sending it, creating tasks, or scheduling a follow-up meeting each need the user's explicit request for that specific action, and a follow-up email goes only to attendees the user confirms, from the account they use for that meeting.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `meeting-follow-up`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `meeting-follow-up` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Find the meeting record

- Identify the meeting by its title, date and attendees, then read its actual
  notes, transcript or recording. A calendar entry or a short summary
  identifies the meeting but is not a record of what was said.
- Look where the user keeps meeting records: a notetaker service, a call
  recording or summary, shared notes, or an emailed recap. Some conferencing
  services save transcripts to the meeting organizer's file storage and
  attach them to the calendar entry.
- Confirm the user can actually open the recording or transcript before
  promising a recap. An attendee often cannot open the host's copy.
- Keep speaker names and timestamps where they help verify a decision, and
  say plainly when a transcript is partial or garbled.
- If no connected source holds the record, a meeting service's own website,
  signed in as the user, may expose the transcript or recap; retrieve the
  text from there, naming the meeting's title, date and attendees.

## Extract decisions and actions

- Separate decisions from proposals, open questions and background.
- Record an owner or a deadline only when the meeting or the user set one.
- Flag actions that nobody owns rather than assigning them yourself.
- When accounts of the meeting disagree, quote or link the passage and ask
  the user rather than inventing agreement.
- Fill gaps with the agenda, shared notes, in-meeting messages and later
  emails. When exact wording matters, quote the passage with its timestamp
  so the user can check the recording.
- Ask the user or an attendee about an unclear owner or decision rather
  than guessing.

## Deliver the follow-up

- Write the recap with decisions first, then actions with their owners and
  dates, then open questions. Link the source record and any records you
  create.
- A short list of decisions and actions is often more useful than a full
  summary; prefer it when the meeting was routine.
- Put the recap where the user wants it. To update existing notes or a
  project page, find that page in its store first — a new file elsewhere
  does not update it.
- When the user would rather not connect a service, a local file in their
  notes folder works well.
- Sending a recap, creating tasks and scheduling the next meeting are
  separate actions. Do only the ones the user asked for, and check for
  existing tasks before adding new ones so nothing is duplicated.
- Offer to turn dated actions into tasks or reminders when that would help.
- Report what was actually saved, sent or booked — never what was merely
  intended.
