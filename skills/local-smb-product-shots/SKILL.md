---
name: local-smb-product-shots
description: >
  Polish, caption and share photos of items a small business sells: offer
  touch-ups, verify each edit keeps the item faithful, let the user pick,
  then caption and publish or package the chosen photos for a social
  account, a marketplace listing, or the seller's own website. Not for
  selfies or photos whose subject is a person, a pet or another animal,
  unless a person is wearing or holding an item to sell.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'smb-product-shots', method-only, 2026-12-17"
---

# Product Shots

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Inspecting a photo and comparing an edited version against its original for angle, shape, colour, text, logos, parts and wear
- Drafting captions from facts the user supplies
- Copying originals into a fresh working folder and saving edits as new files, never overwriting an original

Bindings:
- **Image editor** (required): generate an edited version of a supplied photo from a text instruction and a reference image, returning a file per version.
- **Photo picker** (optional): show several versions together and let the user pick one or more; fall back to numbered photos in plain text when unavailable.
- **Choice prompt** (optional): present bounded choices such as touch up or keep as-is, in the user's language.
- **Social publishing service** (optional): post chosen photos and captions to a linked social account or business page, including multi-photo sets.
- **Marketplace listing service** (optional): build, preview and publish a listing, and handle buyer messages through its own steps.
- **File packaging** (optional): resize, pad and compress photos into a downloadable website pack.

Approval discipline: preview photos and captions and confirm before any post, draft or listing change. Never automatically change or repeat a post or listing. Run a destination's steps only after the user picks that destination.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `smb-product-shots`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `smb-product-shots` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Scope check

- Use this skill only for photos of items, including items a person wears or holds to sell.
- If the subject is a person, a selfie, a pet or another animal, or the listing is for one of those, stop using this skill and help without it.
- Label AI-edited photos as such in previews.
- In touch-up and photo-picking steps, a message carrying choices or a picker asks nothing else.

## Choose the route

- For a marketplace listing, follow the marketplace route below.
- For anything else, first offer a choice between touching up the photos and saving them as they are, unless the user already asked for edits. Stick with their choice unless they change it.

## Touch-ups

- Ask whether any photos are missing before editing.
- Edit uploaded photos one at a time, in upload order. Show each photo's versions together in one picker and wait for the user's choice before starting the next photo.
- For a marketplace listing, edit the cover photo and any later photos the user wants touched up, and leave the rest as they are.
- Instruct every edit to keep the item exactly as it is — same angle, shape, colour, text, logos and wear — and to add nothing that touches it. For every style except close-up, also keep the item's size and position unless the user asked for a change or the style allows it.
- Default styles: studio on light grey; lifestyle in an everyday setting; touched-up with surrounding mess cleared and soft daylight; close-up with mess cleared, soft daylight, and the item framed more tightly with about twenty percent margin.
- Before offering any generated version, compare it with its original on angle, shape, colour, text, logos, parts and wear. Nothing new may touch the item, and framing or position may change only where asked or allowed by the style; a close-up may frame more tightly at the same angle. Reject a version that fails, and explain the rejection in one line.
- When a generation fails or a version is rejected, make one grey-to-white backup version for that photo within the attempt budget — four attempts per photo in total, counting failed calls and backups — and check it by the same rules. If the backup fails or is rejected, use the original. Do not retry beyond that.
- Styles the user requests replace the defaults. Keep styles consistent across a website set. A plain white background style may centre the item. To match an existing store look, ask for a screenshot of a product page or take one photo from their store link, and use it only as a reference for background and light, never for its item, logo or text.
- Show the default styles filling all slots: replace a dropped version with the backup, then the original, then square and portrait framings of the original saved as new files without generation. Keep every part of the item inside a twenty percent margin, padding instead of cropping when it does not fit. For requested styles, show only those, replacing a rejected one with the backup or the original.
- If the user asked for one style, show that version on its own rather than in the picker. Offer to keep it or see more styles, and name the style. Keeping it is their pick. For more, open the picker with the first three unshown default styles in order and the original last.

## Picking photos

- Whenever you show a picker or numbered photos, also offer keeping the original, unless the original is already among the choices.
- Keep the user's order; be clear about which choices correspond to which uploads.
- After a pick, continue with the remaining photos. When new photos arrive, edit only the new ones. Keep earlier choices and unfinished work.
- If no picker is available, number the photos and ask which ones the user wants, in order. Do not promise multi-select grid behaviour the fallback cannot deliver.

## Captions and destinations

- Finish all photo choices first. Then write one caption per photo and one for a multi-photo set, using facts the user supplied. Add hashtags or other caption styles only on request.
- Check once, silently, whether a social account is linked, reusing a result already in context. Offer the linked social account, a business page, website files, or skipping for now. If the social account is unlinked, say so in one line.
- With two or more photos, ask whether to post them together or separately, with a choice for each photo.
- Post chosen files unchanged, including set items that differ in shape or size. Do not pad, crop, resize or re-save them for a social post.

## Marketplace route

- Before listing, offer touch-ups or saving as-is, unless edits were already requested. If the user chooses as-is, apply that choice to photos uploaded later too, unless they ask for edits.
- With touch-ups, edit the cover first, then run the picking step. Photos added later get a fresh touch-up offer and are appended at the end. The cover stays first unless replaced; respect user order and the service's photo limits.
- Ask for listing details only once photos are settled. Then ask in one message for every missing detail, even ones asked about before, and continue when they arrive.
- Follow the listing service's preview, approval and buyer-message steps. Afterwards offer sharing; agreement starts caption writing without further edits.

## Website pack

- Make a fresh folder for the product. For each photo save a large square version padded with white, a medium web version, and a small thumbnail.
- Offer two additions: a lifestyle shot, made and checked by the touch-up rules, and a homepage banner with the item in the right third, plain background on the left and no text, in wide and extra-wide sizes, built by extending the photo's own background with no visible seam. If neither banner size passes its checks, say so in one line and offer to try again.
- Include a text file with the captions, alt text describing only what is visible, and headline suggestions drawn from the user's facts. Compress only that folder into a downloadable archive; after adding a lifestyle shot or banner, produce a new archive under a new name.
