# The ten heuristics as checks

For each: what to check, and the violation shapes that earn a
finding. Severity = frequency × impact × persistence, rated
0 (not a problem) to 4 (usability catastrophe).

1. **Visibility of system status.** Every action answers: what just
   happened, where am I, what's happening now, what's next? Flag:
   actions with no feedback; silent background work (saving,
   syncing); loading with no indicator.
2. **Match with the real world.** The user's language, not the
   system's. Flag: error codes and internal terms in user copy
   ("token expired" instead of "that password doesn't match");
   information in unnatural order.
3. **User control and freedom.** Undo, cancel, and exits that work.
   Flag: destructive actions with no undo and no confirmation;
   flows that trap; processes that cannot be interrupted.
4. **Consistency and standards.** Same words, same actions, same
   places — inside the surface and against platform convention.
   Flag: one concept with two names; a control that moves between
   screens.
5. **Error prevention.** Better than good messages: no error. Flag:
   free-text where a constrained choice exists; destructive action
   beside the common one; no confirmation where the cost is real.
6. **Recognition over recall.** The interface remembers so the user
   doesn't have to. Flag: options hidden behind memorised gestures;
   state from three screens ago required now, nowhere shown.
7. **Flexibility and efficiency.** Accelerators for the frequent
   user that never tax the new one. Flag: expert paths that are the
   only paths; repetitive work with no shortcut or batch.
8. **Minimalist design.** Every element competes with the relevant
   ones. Flag: decoration that outranks the task; dialogs carrying
   rarely-needed information at the same weight as the decision.
9. **Help users recover from errors.** Plain language, precise
   problem, constructive fix. Flag: errors that name no field, no
   cause, or no next action; input erased on failure.
10. **Help and documentation.** Findable at the moment of need,
    task-shaped, short. Flag: help that documents the system's
    structure instead of the user's task; no help where the flow is
    novel.
