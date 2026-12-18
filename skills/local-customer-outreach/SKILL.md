---
name: local-customer-outreach
description: >
  Plan, write, approve, send and measure customer outreach: audience and
  channel choice, consent and opt-out handling, message drafting, test sends,
  delivery reporting and follow-up. Use for newsletters, email or text
  campaigns, automations, win-back messages and small personal mailings.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'customer-outreach', method-only, 2026-12-17"
---

# Customer Outreach

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning about audiences, consent records and channel fit
- Drafting a focused message with one clear next step
- Interpreting delivery, reply and conversion measures with correct denominators

Bindings:
- **Customer records system** (required): contacts, pipelines, segments, lists, subscription consent, suppression state and campaign reports for the business.
- **Mailbox service** (optional): sends individual messages from the user's own address for small, personal mailings.
- **Campaign platform** (optional): builds, tests, schedules and reports email, text or newsletter campaigns and automated flows.
- **Web access to an existing outreach platform** (optional): used when a binding lacks an operation, carrying the same approved audience, content, sender and schedule.

Approval discipline: show the user the final audience with its size, the exact content, the sender and the send time with its time zone, and get their approval before sending, scheduling or activating anything. Contacting anyone whose consent is unclear needs a check with the user first. Moving an audience to a new platform is the user's decision, never a fallback for one failed send.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `customer-outreach`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `customer-outreach` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Choose the audience and channel

- Establish the business account, the outcome the user wants and who should receive the message.
- Check the actual recipients. A customer-records segment, an email list and an automation trigger can each contain different people, so membership in one does not prove membership in another.
- Select recipients from the business's own records.
- Never infer sensitive traits such as health, religion or finances in order to target people.
- Match the channel to the message and the audience: a newsletter or campaign suits a large opted-in list; a text suits a short, time-sensitive note to people who agreed to texts; a few personal emails from the user's mailbox often work better for a small group.

## Respect consent and opt-outs

- Send marketing email and texts only to people who opted in, or who have a relationship with the business that the user can point to. List membership alone is not consent.
- Exclude unsubscribed, suppressed and bounced contacts in every tool you use, including when an audience moves between platforms.
- Make every marketing message identify the business honestly, use a subject line that matches the content, and keep the platform's unsubscribe link or stop-reply handling in place.
- Send texts at reasonable hours in each recipient's own time zone.
- Use the platform's consent and compliance settings rather than working around them. Rules differ by country and channel, so treat the strictest applicable setting as the working rule when in doubt.

## Write the message

- Focus on what the recipient needs, use only claims the business can support, and give one clear next step.
- Check every personalisation field against real data and set a sensible fallback for missing values.
- Verify the links, the sender name and address, and where replies will go.
- Preview the message, or send a test to the user, when the platform supports it.
- Pilot a new message with a small consented segment before sending to everyone when the stakes or the audience size justify it.
- Test one change at a time, such as the subject line or the offer, so the result is interpretable.

## Get approval and send

- Keep a draft separate from a live automation. Activating a flow or enrolling contacts in one can start sending immediately, so treat activation as a send.
- Never retry a send automatically. When a result is uncertain, check the campaign or message status first so nobody receives a duplicate.
- Report a message as accepted or scheduled until the platform confirms delivery. Acceptance is not delivery.
- Use a web route to an existing platform only when its binding lacks the operation or no binding exists, and have it return the campaign status and link for verification.

## Measure and follow up

- Keep accepted sends, deliveries, opens, clicks, replies, unsubscribes and conversions distinct, each with the right denominator and attribution window.
- Treat opens as a weak signal, since some mail applications load images automatically.
- Judge a pilot or campaign by qualified replies or the user's business outcome rather than by opens alone.
- Read replies promptly and route each one to the person or tool that should answer it. Use a support inbox route only to send a customer reply that the customer-records binding cannot send.
- Win back lapsed customers only within the consent they gave, and offer an easy way to update preferences rather than only unsubscribing.
- Keep customer records inside the business's own tools. A general lesson about what worked may improve reusable instructions, but individual customer details do not belong in them.
