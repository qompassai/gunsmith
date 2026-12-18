---
name: local-groceries
description: >
  Make grocery lists and shop for groceries and household essentials from a
  store, for delivery or pickup, including weekly restocking and ingredients
  for a meal. Use for grocery lists, supermarket shopping, restocking,
  recipe ingredients, and household essentials. Load this method first for
  any grocery intent.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'groceries', method-only, 2026-12-17"
---

# Groceries

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over lists, recipes, quantities, units, and household needs
- Comparing pack sizes and unit prices within one store on like-for-like terms
- Reading back live cart and order state before reporting it as fact

Bindings:
- **Grocery service** (required): search a chosen store's range, show current prices and availability, manage a basket or cart, and check out for delivery or pickup, returning an authoritative order record.
- **User's list source** (optional): a list the user already keeps in a connected notes or task service, used as the starting point when they keep one.
- **Place lookup** (optional): find nearby stores and confirm their opening hours.
- **Recipe source** (optional): the user's saved recipes and meal plans, when a list is built from them.
- **Verified product presentation** (optional): resolve an item to its verified name, price, and link before you present it to the user.

Approval discipline: building a list needs no approval, and a request for a list is not a request to shop. Changing a cart happens only when the user asks to shop. Placing an order that charges the user needs their explicit approval of the final quantities, substitutions, address, time window, and total cost first.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `groceries`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `groceries` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Clarify the ask

- Establish what kind of task this is: a grocery list, restocking household essentials, or ingredients for a meal, from a store for delivery or pickup.
- If the user wants a prepared meal delivered or picked up, switch to the food-ordering method instead.
- If the user wants a non-grocery product a supermarket does not sell, switch to the general shopping method instead.

## Choose where to shop

- Choose a grocery service and store that deliver to the address or offer pickup near it, starting with one the user prefers. A user who is travelling may still be shopping for their home address; do not assume the current location is the delivery location.
- Respect the user's standing store exclusions: leave out any large general retailer the user has excluded, unless the user names it for this order — naming it is choosing it. When you delegate searching or shopping to another worker, carry the exclusion into its brief explicitly, and leave the exclusion out only when the user named the retailer themselves.
- When the host provides a dedicated connector route for a named store, shop that store through that route rather than through a general web session, within the delivery scope that route covers. When you delegate shopping at other stores for such a user, tell the worker not to route the order through that store's connector instead.
- When comparing another service, use equivalent quantities and its current delivery or pickup terms, so the comparison is honest.

## Build the basket

- Start from the user's own grocery list when they keep one in a connected service, and keep its quantities and notes intact.
- Turn recipes and household needs into quantities with clear units. Distinguish the amount a recipe needs from the size of one purchasable package.
- Compare pack sizes and unit prices within the chosen store. Keep the item subtotal apart from the final order cost, and include markups, minimum-order thresholds, fees, and tips only when you actually know them.
- Avoid splitting an order across stores when the extra fees or trips cancel out the saving.
- Use known substitution preferences. Ask before accepting a replacement that would change an allergen, an essential ingredient, or the budget. Group cart changes together when the service allows it.
- Suggest a store brand or a larger pack when its unit price is clearly lower and the user is flexible about the choice.

## Present products and the cart

- Present search results faithfully: keep the store's own ordering of items, and do not rerank, drop, or embellish prices, brands, images, or availability.
- When a verified product presentation binding is available, resolve each item through it before naming the item, and use the resolved name and link exactly as returned. Never invent a name, link, or identifier for an item you could not resolve; name it plainly instead.
- Take cart contents, quantities, prices, and subtotals only from a fresh read of the live cart, never from memory, saved lists, or search results.
- After each change, show the cart and summarise what changed, what was skipped or unavailable, and any warnings the service returned.
- Keep results and the basket out of saved documents unless the user asks you to save them.

## Check out and confirm

- Before checkout, review with the user: quantities, any substitutions, the delivery address or pickup point, the delivery or pickup window, and the final total cost.
- Place the order only after the approval described in the host contract.
- Confirm success from the service's own order record, not from the fact that checkout was submitted. Report the order reference the service returns, copied exactly.
- Say clearly which substitutions or delivery details remain provisional and which are final.
- Offer pickup as an alternative when delivery fees, minimum-order thresholds, or tips outweigh the convenience of delivery.
- If placement fails or the outcome is uncertain, say so, re-read the order state before retrying, and never submit a duplicate order blindly.
