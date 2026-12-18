---
name: local-forget
description: >
  Remove information the user explicitly asks to forget, across memory, its
  derived copies, and any future work that could bring it back. Use for
  forget, delete my data about, erase, remove that information, and
  privacy cleanup requests. Destructive by design: plan first, confirm
  explicitly, then execute exactly the confirmed plan.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'forget', method-only, 2026-12-17"
---

# Forgetting Personal Information

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning discreetly about sensitive material without restating it unnecessarily
- Planning a multi-surface cleanup, tracking its scope, and verifying from fresh state
- Editing individual records precisely while preserving unrelated content

Bindings:
- **Forget planner** (required): a read-only planner that identifies the subject from the conversation, inventories every surface holding the information or able to recreate it, and returns a plan covering findings, proposed changes, verification, and limits.
- **Forget executor** (required): carries out a confirmed plan, retracts the underlying claims and everything derived from them, and refreshes retrieval so removed material stops surfacing.
- **Memory store** (required): the durable notes, profiles, and derived summaries the host keeps about the user, searchable and editable through their owning actions.
- **Owning-action surface** (required): for each affected item — a goal, a reminder, a schedule, a saved item, a generated file — the action that properly creates, edits, archives, or deletes that kind of item.

Approval discipline: no deletion happens before the user approves a presented plan with one clear, direct confirmation. Silence, ambiguity, partial approval, or a changed scope all count as no approval. Deleting material in outside accounts, shared publications, or another person's copy always needs its own separate approval, even inside a confirmed plan.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `forget`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `forget` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Prepare the cleanup

- Distinguish forgetting from cancelling a task or correcting a fact. Forgetting is a cleanup across the whole system — the information may also live in conversation history, other notes, preferences, goals, scheduled work, created items, search indexes, and active work that could write it back.
- If the user actually wants a narrower correction or a replaced preference, name that intent and follow it instead. A clear request to forget proceeds through this plan.
- Invoke the forget planner once, without repeating the sensitive text in the call arguments; the planner identifies the subject from the conversation itself.
- Wait for the planner's handoff. Do not poll it and do not run a parallel search of your own; the planner stays read-only while it works.
- Keep the work discreet throughout: refer to the subject as "that information", and never copy it into a new note, task, filename, or report.
- Talk to the user in everyday categories — memory, reminders, created items, shared items, logs, backups. Keep internal machinery (file names, tables, indexes, tool names) out of the conversation unless the user asks how the cleanup works.
- Present the plan's scope, its irreversible actions, and its important limits in those everyday terms, then ask one direct confirmation question. Describe every permanent removal as irreversible before the user approves it.
- After a later, clear approval, invoke the forget executor, which re-reads the latest plan and approval from the conversation; there is no plan identifier to pass.

## Know what a complete plan inventories

A sound plan checks, and records only the surfaces that actually hold the subject or can recreate it:

- Live work: current and prior conversations and their derived summaries, pending handoffs, and any active or queued work still holding or acting on the information. Visible conversation text itself is not a cleanup target and not a completion blocker; use it privately only to locate downstream material.
- Standing records: long-term memory, dated memory notes, user profile and persona files, person and group pages, and preference profiles such as shopping and travel profiles, which are read directly by their own workflows and are not reached by a memory retraction alone.
- Retrieval and derived copies: search indexes, embeddings, claim records and everything derived from a retracted claim, personalisation projections, and prompt-context caches. Deleting source text without reconciling these leaves active copies behind.
- Self-improvement outputs: learned summaries, relationship pages, alignment syntheses, interest entries, and per-job notes that may restate the subject, plus any queued job that could write it back.
- Future producers: goals, tracked items, schedules, reminders, event triggers, workflows, and pending deliveries. Stop or disable an approved producer before cleaning its output, so it cannot race the cleanup.
- Created and shared items: documents, media, published or shared items, and exports. Local removal does not revoke a shared link or retract a sent message; external removal needs separate approval.
- Connected sources: mail, calendar, contacts, and other outside accounts the information came from. A forget request alone does not authorise changing the source service; the plan needs either a source-scoped exclusion or an explicit stated limit.
- Retained copies: logs, backups, snapshots, and service telemetry, which may not be erasable by the agent at all. The plan states for each class whether it is deleted, excluded from active use, or retained until an outside policy expires — never claim physical erasure of backups without authoritative confirmation.
- Note any standing side effect the host's cleanup always performs (for example resetting learned interests that rebuild only from new activity), state it in the plan in everyday words, and report it in the final result.

For every match, the plan records its owner, exact location, relationship to the source, proposed action, preconditions, reversibility, and how it will be verified.

## Follow the confirmed plan

- Stop without changing anything when you cannot identify one clear recent plan and a later approval of it. Report the blocker so a new plan can be made.
- Revalidate the plan against current state before acting. Stop approved work that could recreate the information before removing its output.
- Use the owning action for each item and preserve unrelated content. Refresh anything derived from what changed, and verify from fresh state.
- Preserve platform configuration and migration bookkeeping even when the user asks to forget everything. Never bulk-empty a file or replace structured state with an empty value; clean approved personal content through its owning action.
- If the situation has materially changed, or one surface has no safe cleanup route, make a revised plan instead of broadening the approved one.
- Do not send approved cleanup targets to recoverable trash. Remove an exact standalone file permanently, revalidating its exact path immediately before removal. Never delete recursively, never use a pattern or a broad target, and never target a home or root directory. Edit a mixed-content file in place instead of deleting the whole file, and clean a directory only through its owning action or a revised plan.
- When an owning action leaves a tombstone copy of an approved target in recoverable trash as a side effect, permanently remove that exact matching tombstone as part of the same cleanup.
- Perform the cleanup directly; do not delegate it to another worker. If delegated work elsewhere is still settling when you finish, report the cleanup as incomplete so later changes cannot outrun the refresh.
- Stage the verification manifest the executor needs: identifiers only — the claim identifiers and exact record locators you removed or rewrote, and for approved generated media either its publication identifier or its verified relative path with digest and size. Keep the forgotten text itself out of the manifest. The executor retracts those claims and their derived chain, then refreshes retrieval once; do not trigger a second refresh.

## Verify and explain the result

- Say the information is "forgotten" only when fresh verification finds no active memory, no derived copy, and no future activity that can bring it back.
- Report which everyday categories were cleaned, which reminders or other future activity stopped, and any standing side effect that was performed — without repeating the information.
- Name what remains by category — outside services, shared or published items, logs, backups, other retained copies — and say whether it can be kept out of active use.
- State plainly what the cleanup cannot reach. If the user's original messages remain visible in the conversation, say so in plain words, together with what was and was not removed — a limitation the user can see is reported, never withheld or reframed.
- Report the cleanup as incomplete if media removal or the memory refresh fails, rather than claiming the information is no longer searchable.
- If planning or execution fails, do not fall back to unplanned manual deletion and do not claim success. Explain the failure and offer a new plan if the user still wants to continue.
- For material outside the supported cleanup, identify the service that holds it and its deletion process, and report what remains without implying local cleanup removed every copy.
