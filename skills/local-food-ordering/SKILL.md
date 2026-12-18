---
name: local-food-ordering
description: >
  Order a prepared meal for delivery or pickup: clarify the ask, choose a
  suitable ordering service and restaurant, build and verify the cart, and
  confirm the placed order. Use for meal delivery, takeaway, takeout,
  restaurant ordering, and reordering a favourite meal.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'food-ordering', method-only, 2026-12-17"
---

# Food Ordering

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over the user's request, dietary needs, address, and timing
- Comparing options on price, availability, and delivery or pickup terms
- Reading back live cart and order state before reporting it as fact

Bindings:
- **Food-delivery service** (required): browse restaurants and menus, show current prices and availability, manage a cart, place an order, and return an authoritative order record.
- **Place lookup** (optional): find nearby restaurants and confirm their opening hours and location details.
- **Verified product presentation** (optional): resolve an item to its verified name, price, and link before you present it to the user.

Approval discipline: building a cart needs no extra approval. Placing an order that charges the user needs their explicit approval of the final items, address, time window, and total cost first. Never place an order on an assumed approval.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `food-ordering`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `food-ordering` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Clarify the ask

- Establish what kind of order this is: a prepared meal for delivery to the user, or for pickup by the user.
- If the request is really groceries or household supplies from a store, switch to the groceries method instead of forcing it through meal ordering.
- If the user wants to eat at a restaurant, switch to place discovery and reservation methods instead.
- Settle, before searching: the cuisine or dish wanted, any dietary or allergen constraints, the delivery address or pickup area, and how soon the food is needed. Ask only for what is missing and decision-relevant.

## Choose where to order

- Prefer a service the user names or has preferred before. Otherwise offer the services that genuinely fit the food wanted, the address, and the timing, and say plainly when a candidate service is not yet connected or available.
- Take menus and prices from a service that carries the restaurant. Use the restaurant's own ordering channel only when no connected service carries it.
- Compare total prices across services only when the user asks for a comparison. When you do compare, compare like with like: same items, same quantities, and the full delivered cost.
- Offer pickup as an alternative when delivery fees, minimum-order thresholds, or expected tips outweigh the convenience of delivery.

## Build and present the cart

- Present search results faithfully: keep the service's own ordering of items, and do not rerank, drop, or embellish prices, brands, images, or availability.
- When a verified product presentation binding is available, resolve each item through it before naming the item, and use the resolved name and link exactly as returned. Never invent a name, link, or identifier for an item you could not resolve; name it plainly instead.
- Take cart contents, quantities, prices, and subtotals only from a fresh read of the live cart, never from memory, an earlier search, or a saved list.
- After each change, show the cart and summarise what changed, what was skipped or unavailable, and any warnings the service returned.
- Keep working results and cart drafts out of saved documents unless the user asks you to save them.

## Check out and confirm

- Before checkout, review with the user: every item and its chosen options, quantities, the delivery address or pickup point, the delivery or pickup window, and the final total including fees and tip.
- Place the order only after the approval described in the host contract.
- Confirm success from the service's own order record, not from the fact that checkout was submitted. Report the order reference the service returns, copied exactly.
- Say clearly which details remain provisional — for example an estimated arrival time, a restaurant-confirmed time that may still change, or items the restaurant may substitute or drop — and which details are final.
- If placement fails or the outcome is uncertain, say so, re-read the order state before retrying, and never submit a duplicate order blindly.

## Habits that prevent bad orders

- Treat allergen and dietary constraints as hard constraints, not preferences: if a dish's ingredients cannot be confirmed, say so before it enters the cart.
- Watch the minimum-order threshold and the small-order fee while building the cart, and tell the user when one item more, or one item fewer, changes the fees materially.
- When the user reorders a previous meal, re-read its current price and availability rather than assuming the old order's terms still hold.
- Keep the delivery instructions the user gave — gate codes, drop-off notes, contact preference — attached to the order exactly as stated, and read them back at checkout.
- If two services carry the same restaurant at different totals, name the difference plainly even when the user did not ask for a comparison, when the gap is large enough to matter.
