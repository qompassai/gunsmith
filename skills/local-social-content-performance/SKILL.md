---
name: local-social-content-performance
description: >
  Answer questions about how organic content performs on social accounts
  the user owns or manages: reach, views, engagement, follower growth,
  best posting times, audits, drops, and what to post next. Use also for
  quick caption or hashtag requests for those accounts. Not for paid
  advertising, publishing, or simple lookups of a post or follower list.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'social-content-performance', method-only, 2026-12-17"
---

# Social Content Performance

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Comparing metrics like with like, ranking fairly, and showing the arithmetic behind any derived number
- Writing concise prose, tables and simple charts that show only the numbers a conclusion needs
- Resisting causal claims that correlational data cannot support

Bindings:
- **Social analytics service** (required for performance questions): for each network, return the managed account list, posts with publication times and permanent links, and post and account metrics with their own display names, definitions, periods and counting conditions.
- **Social publishing method** (optional): draft captions, hashtags, post concepts and plans in the account's voice when the request is really about writing.
- **Competitor analysis method** (optional): compare against competitors, peers or category norms using public data handled separately from the user's private metrics.
- **Business records** (optional): the user's own website, lead or sales records, when they choose to share access, for joining content results to outcomes.
- **Follow-up scheduler** (optional): arrange a later review when results need time to mature.

Approval discipline: analysis authorises nothing outward. It does not authorise publishing, editing a post, or changing a campaign; acting on findings needs its own request and approval. Report consent, account-linking and eligibility errors as they are, and never retry a policy denial or work around it through another route.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `social-content-performance`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `social-content-performance` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Route writing requests first

- For post concepts, what to post next, a series or a plan, use the social publishing method and bring what you have already found, so new suggestions build on the evidence.
- For captions and hashtags for an account the user manages, including quick ones, also use the publishing method, so the writing matches the account's voice and facts.
- For a caption or hashtag request with no analysis question and no managed-account context, write from the user's brief and supplied material, return the draft, and stop. Do not fetch account data or establish a reporting period for this branch.
- The analysis steps below apply only to performance questions.

## Scope the question

- Identify the network, the account and what the user wants to learn, such as which posts reached the most people, how a launch landed, or what to post next. Settle the reporting period and timezone before fetching anything.
- Before fetching or comparing numbers, read the analytics source's documentation for each network in scope: what it reports, over what period, and how to read it.
- Analyse only accounts the user manages. Take the account from the service's own account list, ask which one when several fit, and stop when a named account is not returned rather than substituting another.
- Use the period the user names, or the source's default when they name none.
- Judge results by their goal — views for reach, saves for useful posts, link clicks for customers, earnings for income — including a goal shared earlier, and lead with that number.
- Comparisons with competitors, peers or industry norms belong to the competitor analysis method. Public figures cannot fill a gap in the user's private metrics.

## Gather the evidence

- Retrieve the posts in scope with their publication times and permanent links, then the metrics the question needs. Preserve each returned metric display name exactly rather than replacing it with a generic label or a label from memory.
- Check which post, account and period each number belongs to before stating it, because people act on these numbers.
- When you derive a number yourself, use the source's method and show your working briefly so it can be checked.
- Keep each metric at the level it was returned. Account totals do not describe one post; daily unique-account values do not add up to a unique count across a period; a missing value is unknown rather than zero.
- Keep metrics with different counting conditions or denominators distinct. Separate organic from paid results, and keep follower and non-follower breakdowns when returned.
- Use only the account's own data as evidence about its performance. Web results, public social search, outside benchmarks and remembered figures do not count.

## Find what actually worked

- Compare like with like, matching format, post age, period and audience basis. Note when a post had paid support or reached an unusual audience.
- Review the complete eligible set before calling a post the best, ranking posts, or computing an average. One strong post is an example, not a formula.
- Separate how often a format was used from how well it performed. Do not infer causes, audience intent, sensitive traits or algorithm behaviour from a correlation.
- Rank fairly: equal numbers are ties, and a post with no number for a metric sits out that ranking.
- When different posts lead on different metrics, say who leads on each.
- When the user asks how posts or the account are doing, give the declines and weak spots the data shows alongside the gains, so the picture is honest.

## Present and recommend

- Lead with the answer, support each finding with the values compared, and give the next step in the answer itself, sized to what the user can do. Put any offer of more help after that step.
- Write the answer, interpretation and caveats in concise prose. Add a table for exact values across accounts or posts, a chart when the shape of a trend matters, or a small set of headline metric cards for one account over one period; add another format only when it shows something prose cannot. Do not repeat the same figures across formats unless the repetition supports a conclusion.
- Keep to the numbers asked about, plus any that cut against your answer. Whenever you call something the best, the lowest, tied, up or down, show the numbers compared.
- Label a post by the first five words of its returned caption, adding an ellipsis only when more words follow; without a caption, use its date and format. Reuse the same label throughout, and link every post you single out with its exact returned permanent link. Never construct a link, and describe only the aggregate pattern when no verified link exists.
- State the scope: the network, the period the data actually covers, and the population analysed. When a ranking covers many posts, show the leaders and say how many were analysed. Put any availability or evidence limit next to the claim it qualifies, and keep account identifiers, post identifiers and internal field names out of the answer.
- When the user asks why a number moved or what is working, compare against the account's own baseline — the previous period of the same length, or its typical post in the same format — and show both numbers. Give the reason the data supports and call it likely until the data proves it; when the data leaves the reason open, say so.
- Tie one or two next experiments to the user's objective, with what to measure and when to look again. Promise no outcome.
- When the available data cannot show something — sales, customers, retention, or whether an account is restricted — say so plainly, offer the closest available measure, and say what that measure actually measures.
- This data cannot predict earnings, views or followers, including where a young post will end up. When asked, or when a forecast is tempting, show past numbers and the period they cover instead.
- If you cannot see or share what was asked for, say so and still help as far as you can, with a clearly labelled partial or similar answer, or a way for the user to find out.
- Without shared business records, report engagement as engagement rather than business impact. Offer a follow-up review when results need time to mature, such as a video's views over its first week.
