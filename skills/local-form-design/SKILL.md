---
name: local-form-design
description: >
  Design or revise a form or survey: decide what to ask, word the questions
  well, test the respondent path, share the form, and read the responses
  correctly, whichever tool builds it. Use for forms, surveys,
  questionnaires, sign-up sheets, feedback collection, and polls that need
  structure.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'form-design', method-only, 2026-12-17"
---

# Form Design

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning about purpose, audience, and what each answer will be used for
- Drafting neutral, unambiguous questions and sensible answer formats
- Reading response data and reporting counts and gaps honestly

Bindings:
- **Form builder** (required): a form service or an interactive document the host can build in — it holds the form, collects responses, and hands back a respondent link and the collected answers.
- **Response store** (optional): a spreadsheet or table for storing and analysing responses once collected.

Approval discipline: drafting and testing a form needs no approval. Publishing a form, sending it to respondents, or sharing response data beyond the user's stated purpose needs the user's explicit approval first.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `form-design`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `form-design` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Start with the purpose

- This method covers what to ask, how to ask it, and how to read the answers. The form builder binding holds and builds the form itself.
- Find out who will answer, how the responses will be used, and which answers are essential. Ask only for what that purpose needs.
- Choose where the form lives from who answers it:
  - An interactive document the host builds can save entries for a small, known audience the host can reach.
  - A dedicated form service suits collecting answers from other people at scale and keeping their responses in one place.
- Keep contact details separate from anonymous feedback whenever combining them would break the privacy the form promises.

## Write the questions

- Ask one thing per question, in neutral wording that does not suggest an answer.
- Use single choice for mutually exclusive answers, multiple choice for independent options, and free text when a fixed list would miss useful information.
- Label both ends of a rating scale and keep its direction consistent across the whole form. Include a "not applicable" option when it is an honest answer.
- Make a question required only when the purpose cannot work without its answer.
- Put easy questions first and sensitive or demographic questions near the end.

## Build and test the respondent path

- Group related questions, and use branching so respondents skip questions that do not apply to them.
- Test required fields, validation, and branching with representative answers, including an incomplete response.
- Preview the introduction, the questions, and the completion message exactly as a respondent will see them.
- Before editing an existing form, read its current structure and its responses first.
- Keep a question's identifier stable when its meaning stays the same, so old and new answers stay comparable.
- Tell the user when a change makes new answers incomparable with earlier ones. Rewording a question does not change what earlier respondents answered.

## Share it and read the results

- Distinguish the editable draft from the link respondents use; never hand out the draft link as the respondent link.
- After an authorised publication, check that the respondent link opens and the form actually accepts a response.
- When reporting, tie each answer back to its question's label. Report how many people responded and how many answered each question, and keep missing answers visible rather than silently dropping them.
- Do not present a self-selected sample as representative of a wider population.
- Treat respondents' names, contact details, and free-text answers as private. Share only what the user's purpose needs.

## Lighter alternatives and habits

- A quick poll, an email reply, or a shared spreadsheet may be enough. Use a form when repeated collection, validation, or branching earns the extra structure.
- Pilot the form with one or two people before sending it widely, and fix whatever confused them.
- Keep the form short and tell respondents roughly how long it takes. Fewer, sharper questions get more complete answers.
- When collecting the same information again, reuse the earlier questions unchanged so the results stay comparable.
- Pick a builder that fits the job: a conversational form service for logic-heavy forms, a general office-suite form for users already in that ecosystem, a form tool with payment and upload support when the form takes payments or files, and a survey service for longer surveys or recruiting respondents beyond the user's own contacts.
