---
name: local-advertising-campaigns
description: >
  Plan, launch, change and evaluate paid advertising: business goal, audience,
  channel choice, creative, budget, staged approval and performance analysis.
  Use for any request to write, create or improve an ad, and for whether an
  image, claim, logo, likeness or copy may be used in advertising.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'advertising-campaigns', method-only, 2026-12-17"
---

# Advertising Campaigns

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over a business brief and verified product facts
- Drafting ad copy, comparing options and interpreting performance figures
- Reading account, campaign and post data returned by a binding

Bindings:
- **Ad platform account** (required for account work): reads the advertiser identity, recent posts, past campaigns and results, and creates or edits campaigns in a paused or approved state.
- **Conversion signal source** (optional): reports whether off-platform events such as purchases or leads reach the ad platform and can be optimised for.
- **Policy and help source** (required): the chosen channel's current rules for regulated categories, claims and creative use, plus its official how-to guidance.
- **Image generation** (optional): creates new images from a description once a creative direction is settled.
- **Profile editor** (optional): reads a social profile and applies approved bio or profile-link changes.

Approval discipline: strategy, creative, preview and publishing are separate approvals, and each covers only its own step. Only publishing spends. A carried-over choice from an earlier conversation is a default, never permission to spend. Show what will start spending and how much before any publish or budget increase.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `advertising-campaigns`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `advertising-campaigns` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Start from the business result

- Name the business, what is advertised and the result needed: sales, leads, bookings, messages, visits or awareness.
- Ask for missing facts about the offering together, in one round.
- Take facts from the advertiser or a verified source, never from a business category, an account name or an old campaign.
- When the request concerns the advertiser's own business, read the account, its identity, recent posts and past results first, so you only ask what those reads cannot answer.
- Let the current request override memory. Stable facts may carry over; an old budget, objective, destination, offer, link, season, asset or delivery state may not.
- If a request for a store ad could mean an on-site banner or a paid social ad pointing at the store, ask one clarifying question before planning. Read-only checks may come first.
- Check regulated-category and creative-use rules before planning targeting or copy. Classify by what is advertised, not by who buys it. Housing, employment, credit and political advertising carry extra rules on most channels.
- Choose the channel by audience fit, measurability and cost. A connected account is not by itself a reason to spend there.
- If no channel is named and only one is connected, work with that one for reading and questions; that choice does not decide spending. If several are connected, ask which one to create or change on, and never change more than one without asking.
- Moving budget between channels is two changes: apply the decrease first and only raise the other after the decrease succeeds.
- Answer how-to questions from the channel's current official help, because platforms change often.
- Before recommending more spend, consider whether a better offer, landing page, outreach effort or organic post would work more cheaply, and judge results against margin or target cost per result.

## Plan the campaign

- Settle, in dependency order: account and identity, destination, objective and the event optimised for, measurement, compliance, geography, audience, structure and placements, then budget and schedule.
- Treat each decision as settled, assumed (a default shown for approval) or open. A change reopens only what depends on it.
- Destination, objective and measurement are one decision: pick a result the destination can produce and the measurement can actually count. Optimise only for what can be measured; an unmeasured event is a binding constraint, so offer a measurable alternative instead.
- For sales or lead goals served by off-platform events, verify the conversion signal connection exists and works before planning; set it up when it does not. Results the platform measures itself, such as its own lead forms, messages and calls, need no such connection.
- Derive geography from the advertiser or verified service-area evidence, never from account currency, time zone, profile or past campaigns.
- Build the audience from people the advertiser serves. Age, interests and exclusions come from the advertiser, not from the business type. Personas shape creative, not targeting.
- Keep one objective per campaign. Split groups only for real differences in budget, audience, geography, schedule or optimisation, and keep a small budget to as few groups and tests as it can support. A controlled comparison needs the platform's experiment facility, not several ads in one group.
- Price the budget honestly: the amount and cadence come from the advertiser or an estimate they accept. Converting a monthly total to a daily figure is a new decision. If an estimate returns no amount, say so and ask, rather than inventing one.
- Separate a recommended floor from a hard account minimum. Show projected results, not only money, and offer levers besides a larger budget: a more frequent event, fewer groups sharing the budget, or a longer run.
- When research shows a request cannot be built as asked, depends on something not yet set up, or would work better another way, surface that binding constraint before showing a plan: explain the finding, offer the paths with your recommendation first, and let the advertiser settle it.
- End planning with the complete plan: recommendation first, each setting with its value and short basis, the few findings that changed decisions, and any assumptions or gaps that bound the plan. Approval of the plan accepts every shown value.
- A step-by-step request changes only the pace: one consequential choice per turn, budget last, no full summary until the final review.

## Creative, review and publish

- Explore ideas before making anything: offer a few clearly different options, new or built on a running ad, each saying what is new and why it is worth testing. Ground them in running ads, their results and verified product details; label thin-evidence ideas as trials.
- Generate images only once the creative direction is clear; ask when it is not.
- Describe each planned ad well enough to picture it: what people see, format, copy including headline and button text, where it runs, and where the media comes from.
- Give honest feedback on advertiser-supplied media for this audience and placement, and what would strengthen it. The advertiser may use it as-is, have it adjusted, or commission new media.
- Every claim, price, offer and product detail must trace to the advertiser or a verified source, qualifiers kept. Approving a draft does not substantiate a claim.
- Media you generated, changed or chose needs approval. Media the advertiser supplied or picked proceeds unchanged. Approving media approves only that media.
- If the plan puts profile preparation first and the advertiser agrees, start it in the same reply: read the profile and propose the exact change. Afterwards state which changes were applied, which remain drafts and which the advertiser must do in the channel's own app. Profile approval never approves a campaign.
- The preview comes after strategy and creative are approved. It shows the whole campaign before anything is created, and asks for a go-ahead.
- Before changing an existing campaign, read its current settings and recent results. If the account is unclear, ask before changing anything.
- After creation, publishing, pausing or editing, report one short sentence naming the campaign and its new status, then offer the supported next actions.
- Recurring work should only read and report. Budget, targeting, schedule or status changes are one-time approved changes.

## Evaluate results

- Judge each campaign by the result its objective optimises for, over a meaningful period, using the exact account, period, time zone and attribution window the platform returned.
- A useful interpretation pairs a concrete figure with a comparator (prior period, peer or target), names the mechanism behind it tied to another observed value, states what it means for the advertiser's own measure, and ends in one action on a named object.
- Report only figures the platform returned. Do not average, sum, rebase or project a metric the platform did not return; set the underlying values side by side instead. State a percentage change with both values, and re-express very large percentage changes as before-and-after values.
- Keep missing values missing. A zero baseline has no finite percentage increase. Never carry a value into a period or object it was not returned for. If the advertiser asserts a contradicting figure, restate the retrieved figure and its period.
- Report each platform separately for the same date range. Total spend is the only cross-platform sum, and only in one shared currency. Never add conversions across platforms: each credits results by its own windows, so the same sale can be counted twice. A gap in cost per result between platforms does not by itself prove one works better or justify moving budget.
- Rank only on enough volume. Read the count beneath any rate before naming a winner; when the outcome count is in low single digits, one more conversion can reverse the order, so do not rank, call an underperformer, read a trend, or recommend pausing or scaling.
- Do not recommend pausing or replacing an object in its first days or learning period. Schedule a first review and decide from the counts available then.
- Never compare campaigns with different objectives on one shared metric; compare their contribution to the business goal, and give each goal its own verdict in its own measure.
- Find the bottleneck among delivery, creative, audience, destination page, checkout, offer and measurement. Read the actual creative before recommending new copy, and inspect the destination when its behaviour may explain the result. A falling click rate alone is not fatigue; pair it with frequency, conversion or cost movement.
- Attribute a difference to a setting only after reading that setting for every object compared. A competitor's public ad proves only that it ran.
- Tie each recommendation to a retrieved figure, the goal and the budget, and separate evidence-supported changes from experiments. Stopping unproductive spend is a valid recommendation. Change one factor at a time when you can.
