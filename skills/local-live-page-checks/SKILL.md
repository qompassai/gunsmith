---
name: local-live-page-checks
description: >
  Check a product's current price, stock, or availability at a known store
  by reading a recent copy of its product page first, and escalating to a
  live interactive web session only when that read fails, is blocked, or
  does not settle the answer. Use for one-time price and stock checks and
  for setting up or running a restock or price watch.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'live-page-checks', method-only, 2026-12-17"
---

# Live Page Checks

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Judging whether fetched page text is the intended product page and states the needed fact
- Distinguishing a genuine out-of-stock statement from a failed or blocked read
- Recording a verified product page locator for reuse by later checks

Bindings:
- **Cached page reader** (required): fetch the text of a page, with a caller-set maximum age for the copy it may return.
- **Web search** (required): find a store's own product page for an exact product when no locator is on hand.
- **Live web session** (required): an interactive session that can open a page, pass sign-in and bot checks with the user, and select variants, used only as the fallback this method defines.
- **Store price and stock service** (optional): a structured service that reports a given store's live price and stock directly; where one covers the store in question, it takes precedence over page reading for that store.
- **Scheduler** (optional): run a recurring watch whose each run follows this same read-first method.
- **Watch record store** (optional): persist the verified product page locator and the watch parameters between runs.

Approval discipline: a one-time check needs no approval. Creating a recurring watch needs the user's agreement to its product, store, and cadence. A check never places an order or holds stock.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `live-page-checks`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `live-page-checks` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Prefer a structured store service where one covers the store

- If a store price and stock service covers the store and product in question, read the price and stock through it rather than through page reading, following that service's own documented check procedure.
- A failed structured read is missing data, handled exactly like a failed page read below; it is never evidence about the product.

## Read the product page first

- Find the store's page for the exact product: a link the user gave, one saved with the watch or in memory, or one returned by web search.
- Search results are often news or deal posts; open only the store's own product page. Never construct a locator yourself.
- Read it through the cached page reader, setting the maximum age to the oldest copy that still answers the question.
- For a one-time check that needs a page newer than the reader's minimum freshness — for example a release the user says is happening right now — escalate to a live web session when the copy's crawl time is older than that, even though the read itself succeeded.
- Answer from the page only when all of these hold: it is the product page you meant, it is not a robot check, an access-denied page, an error page, or a different product, and its text states the price or stock you need.
- Where the page carries a structured offer summary, treat it as a lead: when it disagrees with the page's own buy control or stock wording, the page's own wording wins.
- Name the store and say that you read its product page when you report the answer.

## Fall back to a live web session

Start a live web session instead when any of these hold:

- The read failed.
- The page is a robot check, a sign-in wall, an error page, or the wrong product, or its text does not state the price or stock.
- The user needs a size, colour, edition, quantity, location, or delivery date the page text does not settle, because an offer summary covers only the page's default option.
- The answer depends on a cart, a member price, a sign-in, store pickup, or one specific store location's inventory.

- When a live session reports the store's product page locator, keep it so the next check can start with the cached reader: store it with the watch when setting one up, and append it to the run's dated record during a scheduled run.
- A failed read says nothing about the product. Never report an item as out of stock or unavailable because a read failed or was blocked.

## Scheduled watches

- Where a structured store service covers the product, set the watch up so each run reads through that service, following its documented watch procedure.
- Otherwise, save the product page's locator with the watch, and write the watch's instructions so each run reads that locator through the cached page reader first, with a stated maximum age, and starts a live web session only on the fallback conditions above.
- Set that maximum age to the watch's interval in minutes, so a copy older than one interval never counts as a fresh check.
- Each run reports what it found, or that the check could not be completed and why; a run that cannot execute writes its blocker as its result rather than staying silent.
