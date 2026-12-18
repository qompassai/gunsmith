---
name: local-remember-products
description: >
  Remember products the user chose in named saved lists, and show them again
  as product cards without a new search. Use when the user asks you to save
  or remember a product, asks what was saved, or asks to see, add to, remove
  from, move between or delete saved product lists.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'remember-products', method-only, 2026-12-17"
---

# Remember Products

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Matching a product the user picked to the exact result record it came from
- Keeping list membership, ordering and notes accurate across changes
- Presenting saved items compactly, with tappable references where supported

Bindings:
- **Saved-list store** (required): a list manager holding named product lists, with an index of lists, supporting save, show, remove, move and delete operations. Showing a list refreshes catalog products' image, name and price and reports notes such as a price change or an item out of stock.
- **Product resolver** (required): turns saved product identifiers, in order, into current product records and presentable references, in bounded batches.
- **Product card presentation** (required): renders resolved products as product cards, one list at a time or as a collection with a section per list.
- **Product page reader** (optional): opens a product link the user supplies and reports the product actually on that page, so it can be saved faithfully.
- **Retailer account search** (optional): for a link to a retailer with a connected account, searches that retailer's own catalog for the linked item instead of reading the page.

Approval discipline: save only products the user chose, and delete a list only on the user's request. A linked display page that mirrors a list is offered for deletion when its last list disappears, and removed only if the user agrees.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `remember-products`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `remember-products` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Core rules

- Save products to named lists, and show them again as product cards
  without a new search. Each saved product keeps its image, name, merchant
  and price.
- After you save, remove or move products, finish by showing each list
  that changed and still exists, as product cards. A move changes two
  lists: the one the products left and the one they went to.
- The list store deletes a list when its last product is removed or moved
  away. After that, or after you delete a list, tell the user the list is
  gone.
- Saving a product never changes the user's long-term memory notes; the
  lists are the record.

## Save products

- Save only the products the user chose, to a matching existing list, a
  new list named in their words, or a default wishlist.
- Save the product as its results record lists it. Do not ask the user for
  a size or color they did not specify; they can pick it when buying.
- When the user asks you to save the product at a link to a store's
  product page:
  1. Have the product page reader open the exact link and report the
     product on that page, keeping a size or color only when a parameter
     in the link itself selects one. An option the page shows by default
     does not count.
  2. If the page cannot be opened or reports no product, tell the user
     you could not open the product and save nothing.
  3. Otherwise resolve the reported product through the product resolver
     and save the identifier from its results record.
- Exception: when the link is to a retailer whose account is connected,
  use that retailer's own search instead of reading the page. Get the
  item's name from the retailer's product details or from the link, and
  search for it there. If the results include the item at the link, save
  it. Otherwise tell the user the search did not return it, show the
  results, and save one only if the user picks it.
- Save from the resolver's results records, one save operation per results
  batch — not from the rendered cards file, which the list store rejects.
- When a save fails, tell the user why in plain words and whether a new
  search can help.

## Show lists

- Always show a list from the list store's own show operation, not from
  the underlying list files or from memory search: showing refreshes
  catalog products and produces the records the resolver reads.
- Before you name any saved product, resolve each list's saved
  identifiers, in order, through the product resolver — one call per list
  even when showing several, and one per batch when a list is split,
  because each call takes a bounded number of identifiers.
- Present the products as product cards: one list per card set, with a
  set per batch if the list was split. Show two to ten lists as one
  collection with a section per list, named after the list, when the
  presentation supports collections and no list was split; otherwise give
  each list its own card set.

## Change a list

- The list store's remove and move operations take the identifiers its
  show operation prints; delete takes a list name.
- Before deleting a list whose products are mirrored anywhere else, show
  the list first and keep its products' identifiers: delete does not
  print them.

## Build a page of saved products

- When the user asks for a page showing saved products, check the list
  index first. Present the existing page when its recorded lists match
  the requested lists, unless the user asks for a new page or design.
- Otherwise create the page from the user's words; the page builder links
  the selected lists so later list changes update the page automatically.
  Edit the page itself only when the user asks to change the page.

## Reply

- Build the reply from the references the resolver returned: each
  reference renders as a tappable chip showing the product's name, so put
  the reference wherever you would write the name. A plain name or a
  pointer to the cards above cannot be tapped.
- When you saved or moved products, confirm it in the first sentence,
  with each product's reference and the name of the list it went to.
- Keep the reply short: the confirmation, then every product on each list
  as its reference, in the order the show operation printed them.
- Use plain text only for a product with no reference: one you removed,
  or one the resolver returned no reference for.
- Mention each list's notes, with the product's reference in place of its
  name. Notes say when a price changed, a product is out of stock, or a
  price is still the saved one because it was not refreshed. Prices from
  page reads and retailer searches are not refreshed, and a catalog
  refresh can fail.

## Keep pages current

- When a deleted list was shown on a page, that page now says the list is
  gone. Check the index for another list marked with the same page; when
  none exists, offer to delete the page, and delete it only if the user
  agrees.
