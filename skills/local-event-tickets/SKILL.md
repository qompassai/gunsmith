---
name: local-event-tickets
description: >
  Find the right event and seats, compare primary and resale ticket offers by
  delivered total for the whole party, and buy, transfer, or resell tickets
  within the event's rules. Use for event tickets, seat selection, presales,
  official exchanges, resale listings, and ticket transfers.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'event-tickets', method-only, 2026-12-17"
---

# Event Tickets

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over the user's event, party, budget, and seating requirements
- Searching and comparing structured offers from multiple sellers
- Drafting a clear shortlist and final review, and keeping confirmations

Bindings:
- **Primary ticket seller** (required): event search, live seat availability with prices, and a checkout route for primary sales.
- **Resale marketplace** (optional): verified resale listings, seller guarantees, and transfer or listing support.
- **Payment method** (required for purchase): a user-approved way to pay in the seller's checkout.
- **Web access** (optional): reaching an official seller, venue, team, artist, or promoter page when no seller binding covers it.

Approval discipline: buying, transferring, or listing tickets for resale needs the user's exact approval of the event, seats, recipient or listing terms, and total first. Searching and comparing need no approval.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `event-tickets`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `event-tickets` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Identify the event and party

- Pin down the exact event, venue, city, and local date and time from current official schedules before searching seats.
- Fix the number of tickets separately from the number of options wanted. A request for three options does not mean three seats.
- If a phrase like "the next game" could mean the next game anywhere or the next home game, and the readings lead to different purchases, ask.
- Use known history only as a hint for party size and seating or price preferences. A ticket count left unanswered stays unresolved.
- Never infer accessibility needs, and never exceed an established budget.
- Check known memberships, presales, or card offers that could help. Never open a paid membership, season plan, or credit account just to unlock inventory.

## Compare available tickets

- Start with the venue's official ticket link or a suitable primary seller, then compare reputable, verified resale when it is useful and legal. Label primary and resale offers clearly, side by side.
- If sales have not opened yet, report the verified onsale time. A future sale is not sold out. Avoid speculative or unverified listings.
- Compare exact seats by their delivered total for the whole party, not by headline price.
- For each ticket group, compare:
  - count, section, row, assigned seats, and how many sit together
  - the sightline and any stated view restriction
  - the seller and its buyer guarantee
  - every fee and the full total
  - delivery timing and format, and transfer rules
  - refund or postponement terms, and any verified presale benefit
- Verify any feature that decides the choice, such as the view, accessible seating, or cover from weather.
- A venue seating chart alone does not establish availability, and a section name does not establish shade, roof cover, or weather exposure. Those need evidence for the actual section or ticket group; general venue information supports only a labelled estimate, never a guarantee.
- Keep the requested date, venue, performance, party size, and seat constraints. Present any material change as a choice for the user, not as a silent substitution.

## Buy and confirm

- A search result or purchase link does not buy anything. Continue through the seller's own checkout to completion.
- Before paying, refresh the offer and show a final review: event, venue, local time, count, section, row, seats, seller, itemised fees, full total, delivery method, and material terms.
- If the refreshed terms are worse than those approved, stop and get fresh approval for the new terms.
- Buy only the quantity the user needs, within the event's purchase limits. Never stockpile tickets or work around limits to create resale stock.
- If the purchase result is uncertain, verify the order state before retrying, so the user is not charged twice.
- Return the safe order reference, event and seat details, total, and delivery state. If tickets arrive later, give the expected delivery date or the next deadline.

## Transfer or resell tickets

- For tickets the user already owns, first check whether the issuer allows transfer or resale, and whether identity checks, local law, or price caps apply. Some jurisdictions cap resale at face value or require named tickets, and some tickets are tied to the buyer's name or a local telephone number, so check visitor eligibility before recommending an offer.
- Prefer the event's official exchange or a supported transfer route when it suits.
- For resale, compare net proceeds after fees against the buyer's delivery deadline.
- Verify the exact tickets and the recipient before an authorised transfer or listing.
- Keep each step distinct: a listing is not a sale, and a sale is not a completed transfer. Keep the confirmation for each step.

## Getting better results

- Check the box office and official presales, such as fan clubs, card offers, and venue newsletters, before turning to resale.
- Compare a nearby section, another permitted date, or the official exchange when it could offer better value.
- Resale prices can move close to the event, so weigh waiting against the risk of selling out.
- Prefer a seller with a buyer guarantee and delivery well before the event when paying resale prices.
