---
name: local-marketplaces
description: >
  Buy, sell, or value used items on resale marketplaces with fair prices
  from sold listings, safe meetups, and protected payments. Covers choosing
  a market, safe buying checks, safe selling practice, scam signals, and
  completing the handover. Use for used-item buying, selling, valuation,
  and marketplace listing requests.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'marketplaces', method-only, 2026-12-17"
---

# Marketplaces

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over condition, completeness, and comparable sold prices
- Spotting inconsistencies between photos, titles, and descriptions
- Drafting listing text and negotiation messages for the user's approval

Bindings:
- **Marketplace access** (required): search listings, read listing detail and seller history, read and manage the user's own listings, through a structured service where one exists or through the marketplace's own site in a supervised web session.
- **Messaging channel** (required): carry on the conversation with a buyer or seller, under the approval discipline below.
- **Retail comparison search** (optional): price the same item new or refurbished, so a used offer can be judged against it.
- **Courier booking** (optional): arrange local delivery of an item after purchase and pickup arrangements are confirmed.

Approval discipline: searching, valuing, and drafting need no approval. Every message that commits the user to a price, a hold, a meetup, or a payment arrangement needs the user's approval first. Publishing a listing, making or accepting an offer, and paying each need explicit approval for that exact act; some listing operations publish the moment every field is present, so confirm the behaviour of the route before filling the final field.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `marketplaces`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `marketplaces` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Value the item and choose a market

- Establish whether the user wants to buy, sell, or value the item, and record its exact model, condition, included parts, location, budget, and whether it will be shipped or collected.
- Value from recent sold listings, not asking prices, and compare against the new price and refurbished offers. If a new item or a retailer offer might suit the user better, check the retail comparison as well.
- Choose the market where the item will change hands: local marketplaces suit bulky items and cash on collection, while a marketplace with checkout and buyer protection suits small or valuable items that ship.
- Tickets follow different transfer rules and admission guarantees from ordinary goods; route a ticket request to the dedicated ticket method instead of this one.

## Buy safely

- Check that the photos, title, and description agree with each other. Read the seller's history and ratings, and ask about anything missing before committing.
- Treat a price far below comparable listings as a warning sign, not a bargain, until it is explained.
- Inspect the item before paying. Test electronics, confirm a handset is not locked or reported lost, and for a vehicle check its history report and paperwork.
- Pay through the marketplace's checkout or another method carrying buyer protection where one is offered.
- Avoid wire transfers, gift cards, cryptocurrency, and instant transfers to strangers, and never send a deposit to hold an item nobody has seen.
- Stop and re-check the facts when someone asks to move the deal off the platform, to pay a different person, or to accept a changed description.
- Never share a verification code that a buyer or seller sends or asks for; it can hand over the user's account.

## Sell safely

- Use the user's own photos, and describe the condition, defects, and included parts accurately.
- Keep the home address out of a public listing; give a general area instead.
- Price from sold listings, and show the platform's fees and the likely net proceeds before proposing a price.
- Keep a draft separate from a published listing, and an enquiry separate from a binding offer.
- Hand the item over only after payment has cleared. Treat overpayments, refund requests, payment screenshots, and messages claiming a payment as scam signals until the platform's own record confirms them.
- Ship only with tracking, and only to the address in the platform's order.

## Meet and complete the handover

- Suggest a busy, well-lit public place in daylight — a police station's safe-exchange spot is a good default — and let the user bring someone along.
- Keep to the times and places the user approves; propose, do not commit, until they say yes.
- Do not report payment, dispatch, or collection as done until the marketplace or payment record confirms it.
- After an uncertain offer, payment, or publication, check its status before trying again, so nothing is duplicated or double-charged.

## Working through a marketplace site

- When transacting through a marketplace's own site, give the session the exact item, condition, price range, and the city or postcode where it will change hands, and have it return each listing's price, condition, location, seller rating, and payment or shipping terms.
- Prefer a large shipped-goods marketplace for sold-listing prices and its purchase guarantee; treat purely local listing sites as carrying no built-in payment protection, and price that risk in.
- Check each regional site's account, payment, and delivery requirements rather than assuming cross-border access.
- Some regional marketplaces cannot complete sign-in inside a hosted web session. When a step there needs sign-in — buying, making an offer, messaging a seller, listing an item — hand the user the exact listing or shop link and a short summary of the choices already made and what remains, so they can finish it on their own equipment. Do not name a specific sign-in method as the reason, and do not offer to take over their own session for it.

## Getting better results

- Compare a specialist resale site, a trade-in offer, or a local dealer when authentication, warranty, or convenience matters more than the last increment of price.
- When the user can wait, watch for a better listing instead of settling for a weak match.
