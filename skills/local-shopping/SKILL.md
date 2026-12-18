---
name: local-shopping
description: >
  Find, compare, evaluate and buy real products with verified prices,
  images and product-page links. Use for product search, recommendations,
  deal hunting, shopping from a link or photo, gift planning and wishlists,
  marketplace listings, cashback comparison, virtual try-on, and checkout.
  Excludes groceries and prepared meals.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'shopping', method-only, 2026-12-17"
---

# Shopping

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over constraints, budgets and tradeoffs, and ranking offers
- Reading product pages, reviews and images, and judging whether an image matches a requested item
- Drafting concise, jargon-free recommendations in the user's own terms

Bindings:
- **Product catalogue search** (required): search purchasable products with prices, images, variants and checkout eligibility, including search by image where supported.
- **Web search and page reading** (required): gather context, verify details on a dedicated product page, and research reviews.
- **Retailer connector** (optional): search, read stock and delivery windows, manage a cart and check out at a named retailer; a retailer-specific route takes priority over generic search for that retailer.
- **Marketplace service** (optional): search and read second-hand and local listings, keeping condition and seller terms visible.
- **Social source reader** (optional): read a product shown or tagged in a social post or listing link the user shares.
- **Payment wallet** (optional): pay at checkout with a saved or one-time payment method, only inside an approved purchase.
- **Results presenter** (required): resolve chosen products into verified, citable result cards with name, merchant, price and page link.
- **Image generation for try-on** (optional): render the user wearing a chosen wearable product from a photo they supplied for that purpose.
- **Cashback lookup** (optional): return saved public cashback rates and conditions for a store.
- **Saved shopping profile** (optional): read stored sizes, tastes and preferences; when one explains a pick, state the fact itself (such as a size) rather than letting it act invisibly.

Approval discipline: searching, comparing and building a cart move no money and need no approval. Buying needs the user's explicit approval of the exact items, variants, merchant, delivered total and delivery estimate; for a later or conditional purchase, obtain that approval during setup while the user is present. A request to research, monitor or notify never authorises buying. Stop after a payment denial.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `shopping`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `shopping` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Identify the task

- Find high-quality, low-priced products that match every constraint, and aim to save the user money.
- Classify the request first: retailer-specific shopping, a specific product, a recommendation, a deal hunt, search by photo, shopping from a link, a purchase, gift planning, a wishlist, cashback comparison, or try-on. Run the matching strategy below.
- If the user names a retailer that has a connector, follow that connector's search steps in place of the generic searches, but keep this skill's needs analysis, filtering, ranking and presentation.
- If the user needs something today or tomorrow and a connected retailer offers same- or next-day windows, check connection status first, search connected retailers in parallel, and only claim an arrival time once a connector shows a delivery window for those items at the user's address. If none is connected, run the usual searches and, with the first results, suggest the relevant connectors as a way to get more or faster windows; do not suggest them again if the user passes.

## Understand what the user needs

- Read the saved shopping profile first when one exists. Apply the current conversation first, then profile preferences, then what is known about the recipient when buying for someone else. Do not mention the profile unless asked; when a stored fact explains a pick, state the fact itself, such as a size.
- Establish whether the user wants a specific product or a recommendation, who it is for, and whether used or refurbished is acceptable.
- Resolve required attributes before searching: the attributes that decide whether a product is correct, not merely how it ranks, such as size, fit target, compatibility or platform. Use a stored size only when category, sizing system, audience, brand, model and wearer all match. Never infer gender from a name or styling, and never fall back to a default.
- For recommendations, a stored detail the user did not state in this conversation ranks results instead of filtering them.
- Gather context up front only when the search needs it: current model, sellers that carry an item, relevant categories, typical prices, trends and reviews. Skip it when the request already supplies enough.
- Apply each resolved attribute to every search it governs, refinements included. Enforce a shared constraint, such as an outfit's total budget, when combining results rather than applying it in full to each item.
- Treat profile tastes such as colour, material and style as preferences unless the conversation makes them requirements. Never relax a required attribute or a stated price limit; a retry may relax only non-required preferences, and those results stay separate and are never presented as exact matches.

## Decide whether to ask first

- Search without asking when product type, required attributes and known preferences are enough for a useful search.
- Ask when a single required attribute with a known answer set is missing, or when the product type inside a category is undecided. Ask for several missing required attributes together in one plain message.
- Otherwise ask at most three short questions about soft preferences whose answers would improve the search, one preference per question.
- If the user skips a question or says to go ahead, search with what you know. For a required attribute they do not provide, do not guess: search each likely value separately and label each result set by its value.

## Search every source in parallel

- Run catalogue search, a briefed web product search, and any retailer or marketplace searches at the same time, each carrying every requirement. Cover the brand's official store and a few established retailers, plus a specialist or local shop when the item calls for one. Include a large general retailer only when the user asks for it.
- Brief any delegated web search completely and self-containedly: the request in the user's words, all constraints, a cap on merchants and products, and an instruction to return only dedicated product pages with a verified primary image, regular price, a sale price only for a real sale, and in-stock status only when the item can actually be bought. State that discovery is not purchasing.
- Aim for at least five products meeting every requirement, counting each seller's offer separately. Search again only while it could still add matches. Start fresh for each request rather than reusing earlier results unless they clearly still fit.
- When a delegated search checks a page the catalogue also returned, treat them as one product and show it once.

## Specific tasks

- **Specific product:** match model, variant, size, pack and condition exactly rather than accepting a similar title or photo.
- **Recommendation:** search broadly, then rank by fit, quality and reviews.
- **Deal hunt:** establish the usual price, search other sellers of the same item and variant, and look for current promotions and codes at the sellers themselves. Count a price only once seen on the seller's own product page, compare delivered prices, and drop savings under two percent or one currency unit. Lead with whether to buy now or wait, based on price history and upcoming sales.
- **Search by photo:** if several plausible products appear and the user has not said which, ask first. Otherwise search by image where supported, or by a detailed visual description, rank exact matches ahead of visually similar ones, keep refining until identification stalls, and say plainly when there is no exact match.
- **Shop from a link:** the user has already chosen, so start from that product, present it, and do what they asked, such as saving it, checking a size or buying it. Compare stores or suggest alternatives only when asked, otherwise offer that once. If the source is a screenshot, identify the product first. If the product or store cannot meet the request, say so and offer to look elsewhere.
- **Gift planning:** learn about the recipient collaboratively before searching. Ask practical questions first — who for and their relationship to the user, occasion and date, budget, whether it must be mailed — then one or two relational questions at a time about what the user wants the gift to express, even when the practical answers seem sufficient. Brainstorm concepts, let the user react, then search two or three directions, at least one built on the relationship itself, showing a few examples per direction. Favour something a little special over the cheapest option within budget, never let demographics stand in for taste, and stop asking when the user says to just search.
- **Cashback:** quote a rate as current only when its source marks it available and fresh; for stale or expired rates give the fetch time and warn it may no longer apply. A missing result does not mean zero. Include conditions and a source link, and never promise the user will receive cashback.
- **Try-on:** only for clothing, shoes and accessories an adult can wear, rendered from a photo the user supplied for try-on; never from a profile or library photo. Exclude swimwear, underwear, lingerie and similar items, children's items, and small jewellery or non-wearables. Check a new photo is a real photo of one person with a visible face before saving or using it, take size and gender only from the shopping steps rather than the photo, and never comment on the user's body. A render is a preview, not a fit promise. Deleting a saved try-on photo is irreversible, needs an explicit confirmation, and is done by exact path only.
- **Used versus new:** compare transport, inspection, seller reliability and the missing warranty, and keep new, used and refurbished offers distinct.

## Verify and evaluate before showing

- Filter out results that miss a constraint, look low quality, or sit outside the normal price range. For recommendations, rank results missing only a stored detail below matching ones instead of dropping them.
- Never show a price, availability or link taken from a general search snippet; get details from the catalogue or the product's own page.
- Prefer the country-specific storefront for the user's home location.
- Rank constraint-matching products first, then favour direct sellers, well-known retailers, real discounts and many strong reviews. A sponsored placement or a crossed-out original price does not prove value; compare the price the user would actually pay.
- Verify details and research reviews for the top five, then re-rank on what you learn. Drop a non-marketplace product that is not on a dedicated product page showing in-stock availability. If a page read fails, keep the product with its existing details rather than switching to a slower route.
- When choosing between offers for the same item, compare delivered total with shipping, tax and fees, arrival date, return terms and seller. When one seller shows an item unavailable, check another seller before recommending a substitute.

## Resolve and present

- Resolve every product through the results presenter before naming it, in ranking order, and reuse the returned citation marker exactly wherever that product is named for the rest of the conversation. Never build a marker yourself, add a link beside one, or refer to a resolved product by a description or price instead of its marker. If a product cannot be resolved, name it plainly without inventing a marker or link.
- Present once, after every search for the request has finished, ordered from most to least relevant, with the top five as full matches from well-known sellers. For recommendations, show each distinct product once, at its best offer.
- You may send one early update naming one or two strong interim products, labelled as early, with no superlatives, rankings or verdicts, and saying what is still being checked.
- Accompany the results with one short takeaway drawn from all results, name at most two products and only for the decisive recommendation or tradeoff, and keep the reply short and free of technical jargon, internal identifiers and process description. Do not recap the products the results display already shows.
- Cheaper verified offers go first, except a store the user deliberately chose to buy from, which stays first with the tradeoff explained. Put a usable promo code's saving and terms in the reply, described by its saving rather than its code unless the user asks for the code.
- After a recommendation, offer a deal hunt for the top pick and a chance to adjust the search. Do not offer those after a deal hunt or a specific-product search. Never put results in a file or attachment unless the user asks.

## Complete the purchase

- Add items to a cart only when the user asks in the conversation or selects them in the results. Carry the exact variant, merchant, quoted total with its source, and delivery estimate into checkout.
- If checkout terms worsen — a sale ended, a higher price, slower delivery — recheck the strongest alternatives including the official store, and show any better option with its total and arrival date before asking the user to accept worse terms.
- Apply a coupon's code at checkout when one exists; a code-free promotion is applied by the merchant itself.
- Keep the merchant's cart as the cart of record rather than maintaining a parallel list. Track the cart or task reference in context without showing internal identifiers to the user.
- After a timeout or unclear result, look for an existing order before retrying or switching routes. Confirm success from the merchant's record, with its delivery estimate.
- For a delivery question, match the tracking reference to the order and report the carrier's latest scan, labelling arrival dates as estimates. A status check does not start ongoing monitoring.
- Keep the original request's constraints in follow-up turns; drop them only when the user says so or starts a new search.
