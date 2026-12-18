---
name: local-task-management
description: >
  Capture, organize, update, and review a person's tasks in their own
  task store. Use for task management, capturing commitments, due dates,
  priorities, assignments, recurring work, and workload reviews.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'task-management', method-only, 2026-12-17"
---

# Task Management

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over commitments, dates, and priorities in the user's timezone
- Searching existing records before creating new ones
- Drafting clear, action-first task titles

Bindings:
- **Task store** (required): the person's own system of record for tasks, projects, labels, due dates, recurrence, assignees, and comments. Check that it is reachable before claiming a task does or does not exist.
- **Reminder scheduler** (optional): fires a time-based reminder or follow-up when the task store cannot alert, or when no task store exists.
- **Long-term aim store** (optional): holds durable goals that outlive individual tasks, kept separate from the task list.
- **Calendar** (optional): holds time blocks for important tasks whose due dates keep slipping.

Approval discipline: confirm with the user before changing many tasks at once, before reassigning work to another person, and before completing or deleting a task whose result is not clearly achieved. Single captures and updates the user asked for need no extra approval.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `task-management`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `task-management` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Keep the lists separate

- Your own working checklist for the job in front of you is not the
  user's task list; never put the user's tasks there or read it as theirs.
- The user's tasks live in their task store; use the one they already use.
- Without a task store, you can still carry a single commitment or a
  timed follow-up through the reminder scheduler.
- A lasting aim belongs in the long-term aim store, not as a task.
- A simple personal list can live in the user's notes if they prefer.

## Capture a clear task

- Search for an existing task before creating one, so each commitment
  has exactly one record.
- Title the task with its next concrete action, in verb form.
- Link or note its source: the message, meeting, or conversation it
  came from.
- Keep a project separate from its tasks, and a recurring routine
  separate from one-off work.
- Split a task only when its parts can be done separately, or when
  one part unblocks another.

## Set dates, owners, and priority

- Use a due date only for a real deadline.
- Use a start or scheduled date for planned work.
- Keep the user's timezone, and check that a recurrence lands on the
  days they actually meant.
- Some stores keep only a date; never promise a time of day or an
  alert the store cannot give.
- Assign a task only to someone in the workspace who owns it.
- Ask when responsibility is undecided rather than guessing an owner.
- Use high priority sparingly, so urgent work still stands out.

## Update and close

- Read the current task before changing it.
- Preserve unrelated labels, watchers, links, and description text.
- Expect comments, mentions, and reassignments to notify other people;
  treat them as outward-facing acts.
- Mark a task complete only when its result is achieved.
- Otherwise record what remains and what blocks it.
- Verify the saved result; after an uncertain write, read the task
  before retrying, because the first attempt may have succeeded.

## Review the workload

- Start a review with overdue and due-soon work.
- Then look at blocked tasks and anything without a next step.
- Suggest dropping, deferring, delegating, or combining work that no
  longer serves its goal.
- Confirm before changing many tasks at once.

## Moving and coordinating

- When moving tasks between stores, use the target store's import
  route, then spot-check dates, recurrence, and assignees.
- Update teammates in a comment on the task itself rather than in a
  separate message, so the history stays in one place.
- For an important task whose date keeps slipping, offer a calendar
  time block as the corrective.
