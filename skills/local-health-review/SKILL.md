---
name: local-health-review
description: >
  Organise the user's health records and recent changes into a clear summary
  and useful questions for a clinician visit. Use for lab results, health
  record review, medication and condition summaries, visit preparation,
  and tracking down a missing or conflicting result.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'health-review', method-only, 2026-12-17"
---

# Health Review and Visit Preparation

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning carefully over clinical records without inventing values or diagnoses
- Comparing results over time only where units, methods, and ranges allow it
- Writing a short, well-sourced summary a clinician can use quickly

Bindings:
- **Health record source** (required): the user's connected clinical records — conditions, medications, allergies, lab results, vitals, immunisations, and visit notes from their care providers.
- **Home measurement source** (optional): readings from the user's own measuring equipment and health apps, such as blood pressure, weight, heart rate, sleep, and activity.
- **Patient portal** (optional): the user's own lab or provider portal, used when connected records lack a result or an original report; the user signs in themselves when the portal asks.
- **Provider directory** (optional): search for clinicians, insurance coverage, and open appointment times, and book an appointment the user chooses.
- **Patient education reference** (optional): a reliable public patient-information resource for explaining a test or term, kept clearly separate from the user's own results.

Approval discipline: reading and summarising the user's own records for the user needs no extra approval. Booking an appointment, sharing a summary outside the conversation, or saving clinical details into long-term memory or files happens only at the user's explicit request. Nothing in this method authorises advising a medication change; that is always a question for the clinician.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `health-review`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `health-review` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Gather the records

- Use this method for the user's clinical records and for preparing a clinician visit. Use a fitness-tracking method for activity, sleep, and training trends on their own; bring a wearable reading into this review once it becomes something to raise with a clinician.
- Start with the user's concern and the period to review. Retrieve the relevant labs, observations, medications, conditions, and notes.
- Keep each result attached to its source, collection date, result date, units, and reference range. A value stripped of those is not safe to compare or summarise.
- Separate a recorded diagnosis from a symptom and from an interpretation, and keep the user's own description of what changed in their own terms.

## Check the evidence

- Report only values the records actually contain, and say which dates and sources you checked. Never fill a gap with a plausible value, range, or interpretation.
- Compare results only when units, methods, and reference ranges allow it, converting units only with a valid conversion. A missing test is not a normal result.
- Look for meaningful change over time and for conflicting records, and check a conflict against the original report when one exists.
- Treat one abnormal flag or a consumer-device estimate as information, not a diagnosis. A lab's own interpretation flag is information, not advice.
- When the records suggest a gap — a condition without its usual medication, a medication without its monitoring test, a key test more than a year old — raise it as a question for the clinician, not a conclusion. If your search did not cover the full history, do not call anything missing.
- Ask for original lab reports, discharge letters, or portal exports when connected records have gaps.

## Prepare the visit

- Build a short timeline with the current concerns, the relevant changes, and a few prioritised questions. For a single appointment, a focused one-page summary usually serves the user better than a complete history.
- Mark which statements come from records, which are the user's own reports, and which are your interpretation. Name the source of each value and keep useful links.
- Explain a test or term using a reliable patient-education reference, kept separate from the user's own results so the two are never confused.
- Give each concern a concrete next step: a question to ask, a test to discuss, or a symptom diary to keep.
- Never suggest starting, stopping, or changing a medicine. Put that question in the summary for the clinician instead.
- Suggest the user bring their current medication list and recent home readings when they bear on the concern.
- Keep the shareable summary to the scope the user requested, and keep clinical details out of long-term memory and saved files unless the user asks you to keep them.
- When symptoms sound urgent, advise timely care first. Do not delay that advice to assemble a history.

## Boundaries of this method

- This method organises records and prepares questions; it does not diagnose, prognose, or recommend treatment.
- Where records disagree with the user's own account, present both and let the clinician resolve the difference; do not silently prefer one.
- Where a result's units or reference range are missing from the record, say the comparison cannot be made rather than assuming a standard range.
- Keep the summary in the user's own language and reading level, expanding a technical term the first time it appears.
- If the user asks what a result means for them personally, answer with what the record shows and what questions it raises, and route the judgement itself to the clinician.
