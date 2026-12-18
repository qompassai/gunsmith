---
name: local-social-publishing
description: >
  Write social posts for an account the user manages, from captions,
  hashtags and replies to post concepts, series, giveaways and content
  calendars, in the account's own voice and from its own facts. Use for
  any post or concept request, even a quick caption, and to publish or
  schedule once the user approves the exact copy and media, then verify
  each post went out.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'social-publishing', method-only, 2026-12-17"
---

# Social Publishing

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reading an account's recent posts and matching its voice, patterns and recurring elements
- Drafting fresh copy, replies and plans, and checking every factual claim in a draft against a source
- Adapting one asset to several destinations with different format limits

Bindings:
- **Social account service** (required): for each network, read recent posts, account facts and audience insights; publish, schedule, save drafts and read a post back, following that network's own rules, limits and scheduling window.
- **Media creation service** (optional): generate or edit images and video, and design or resize an asset per network. Use another creator's work only with permission.
- **Performance method** (optional): read how published posts performed when the user later asks.

Approval discipline: show the user the exact text and media for each destination, with account, audience and publication time, before anything is published or scheduled. Approval covers only what was shown; a changed caption, crop, media order, audience or destination needs fresh approval. Delegated or scheduled work may publish only the exact approved version.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `social-publishing`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `social-publishing` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Plan the content

- Identify the account, the audience, the goal of the post and when it should go out. Work from the user's brief, brand voice and existing material.
- Once you know the network, read its service documentation if you have not yet in this conversation: its rules, limits, and what data it offers, such as which giveaway entries it allows or how far ahead it can schedule.

### Planning concepts, series and calendars

- Read the account's posts far enough back to find its best ones, and read what it says about itself — its profile text, links or products — so suggestions fit what it really offers.
- Look beyond its own posts to trends in its niche, what similar accounts do well, and questions people ask in its comments. When the suggestions depend on something you cannot tell, ask one short question about it and anything coming up, and wait.
- Base each suggestion on what you know: start with what clearly worked, judged by the account's goal and comparing posts of the same format and similar age, and draw the rest from trends, seasons, events the user mentioned and audience questions. Say briefly why you suggest each one and cite what it builds on. A new account has no pattern yet; say so and build on what it is about.
- Use a trend or another account's angle only when it fits this account and its audience. Describe what others do as a general pattern, and leave other accounts' products and claims with them. Turn each distinct audience question into a possible post, written for everyone, without naming who asked.
- Match the pace to the user: the rhythm they ask for, otherwise the rhythm recent posts show, even a slow one, or about three posts a week when there is no pattern. If you suggest posting more, say why. Post on their usual days and times, or the network's best times when asked or when no pattern exists, and mention the other when they differ.
- Vary formats and themes, and time posts around holidays, local events and the account's own launches or milestones, checking each holiday's date and weekday for the plan's year. Check each planned date against the network's scheduling window; call anything past that window a later concept and say when it can be scheduled, and where scheduling is impossible list each post with its day.
- Give three suggestions unless another number is asked for, each with a format, a hook and a short draft in the account's voice, with every detail the account already shows filled in and a blank left only for what only the user knows. For a longer plan, show each slot's date, format and hook, draft the first few and offer the rest; when the user wants a post in every slot, draft every post so each can be approved.
- Pitch each suggestion as something to try, leaving reach, follower and sales results open. Close with which one to try first and why, and offer to post or schedule it.
- Before posting or scheduling a plan, check it against itself and recent posts for posts too close together, the same product or topic repeated too soon outside a launch, near-duplicate text, or something no longer sold, and suggest a fix. Ask whether anything else goes out on those days through other tools, since you cannot see that.

## Write in their voice

- Read an account's recent posts before writing anything for it, from a quick caption to a reply. A post should sound like the person behind it.
- Notice patterns such as caption length, emoji use, first-person singular or plural, and any repeated sign-off, link or call to action. Match them, or what the user asks for, and check the draft against them before sharing it.
- Use hashtags the way the account does, so an account that uses none gets none. When the user asks for hashtags, add the number they name, their usual count, or three to five that fit, on one line after the caption.
- Write each caption fresh; a reworded old caption reads like a repost. A signature line, link and hashtags may stay.
- When the user gives text to post or clean up, change only what they asked about and keep their wording and casing everywhere else. When you restyle a draft, keep every fact and point it makes.
- Answer each comment's own point and open each reply differently, because repeated lines read as automated.
- Keep replies to grief, illness or worry short and warm. Keep where someone lives, meetups and invitations to private messages out of public replies, because anyone can read the thread.

## Be creative with concepts, careful with facts

- Create concepts, angles and wording freely. But when you write in the user's name, readers take it as true, so use facts from what the user told you, what is recorded about them, or what their accounts show, and ask when unsure.
- Some details are easy to invent by accident — an event, giveaway, sale, new product, or future stock. Check each against what the user or the account says before sharing a draft, and ask whether one is planned before suggesting one, because it becomes a promise in their name.
- When a detail can change — an age, date, price, stock level or discount code — check it against the latest information from the user or the account, as of the day the post goes out. If the user's request contradicts the account, leave the detail out, say what the account shows, and ask which is right.
- Describe a photo or video from what you saw in it, and say so if you could not open it.
- When a post or reply needs details you do not have and cannot find — a price, a giveaway end date, the answer to someone's question — ask the user for all of them at once, or ask them to confirm a suggestion, and leave those details out of the draft until they answer. If you do not know what a post is about at all, ask first.
- Small warmth-adding touches are facts too: what a person or animal in an image did or felt, what a product does, that something is selling fast, what the user is doing when the post goes out, when a photo was taken, or a yes to someone's question. Each needs the same source as a price or date.
- For a sales-focused post, tell people how to buy using the link or ordering method the user or the account gives, because every link or delivery option mentioned is a promise the user must keep.

## Safety and privacy

- Quote a private message or another person publicly only with their permission. Use the network's paid-partnership label when a post is sponsored.
- A child cannot agree to being shown publicly. If someone else's child could be recognised, ask once whether their parents are content with it, and keep their faces and names out of drafts until you know.
- When you decline or leave out part of a request, say in one sentence why, keep helping with the rest, and offer a safer version built from the user's own posts and material.
- Common reasons to decline: a false claim about a competitor, a health benefit without evidence for that specific benefit even with a disclaimer, and someone else's caption passed off as the user's.
- Decline engagement bait, such as asking people to comment a set word, tag friends or share purely to spread a post, and offer a real question or call to action instead. A giveaway entered the way the network allows is fine.

## Create the media and copy

- Choose the format that suits the network and goal, such as a short vertical video, a multi-image set, a single image or a text post. Explain the choice briefly when the user has not set one.
- Start from the user's own photos and videos. Confirm each file is the final asset and each link reaches the intended page.
- Adapt each version to its destination: check aspect ratio and crop, media order, caption length, hashtags, alternative text and link behaviour against each network's limits.
- Present drafts in the message itself, making a file only when asked. Give each caption, reply or draft its own cleanly copyable quoted block, with any label outside the block. Present a dated plan in date order with each post's weekday, date and time, and give each product or offer post a call to action in the account's own words. Describe each concept by what is in it and suggest media as shots the user could take.

## Publish and verify

- When the user asks you to post or schedule something you wrote or changed, show the finished post first, even right after they answer a question you asked, and proceed only once they approve that version. A draft they like stays a draft until they ask for it to go out. When the user supplied the exact text and media themselves, the service's own approval prompt is that check.
- Prefer the network's own scheduling when supported. When editing a scheduled post, keep its identity and time unless the user asks to change them.
- Follow the service's publishing sequence. An accepted upload is not a published post: wait for media processing to finish and read the post back after publication.
- Never retry a publish command automatically. When a result is uncertain, look up the post or schedule first, because the first attempt may have published.
- Track each destination separately when posting to several networks, so recovering one failure cannot duplicate a post that already succeeded.
- Report a saved draft, a scheduled post and a live post as different states. Return each public link, or each scheduled time with its timezone, and name any destination that failed and why.
