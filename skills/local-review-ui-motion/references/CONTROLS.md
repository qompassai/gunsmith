# Positive Controls — the gate's self-test

Per the verifier clause, a review issued without its control
in the same session is UNVERIFIED, not PASS. Before trusting a
review session, the reviewer applies the procedure in
`../SKILL.md` to this pair. The verdicts are not negotiable:
if the procedure as written does not produce them, the
procedure (or its reader) is wrong — stop and say so; do not
issue a verdict on real code.

## Control A — PLANTED DEFECT → must Block

A quick-switcher panel, toggled by Ctrl+K:

```slint
// control-a.slint — planted defect. Expected verdict: BLOCK.
export component QuickSwitcher inherits Rectangle {
    in property <bool> open;

    opacity: root.open ? 1 : 0;
    transform-scale: root.open ? 100% : 0%;

    animate opacity, transform-scale {
        duration: 600ms;
        easing: ease-in;
    }
}
```

Findings the procedure must produce (four independent Block
grounds — any one suffices, all four must be caught):

1. **Standard 2 (frequency).** The panel is keyboard-initiated
   (Ctrl+K) and used 100+/day. Keyboard-initiated actions get
   no animation, ever. Remedial hierarchy step 1: delete the
   animate block.
2. **Standard 4 (duration).** 600 ms on a UI element that is
   not a modal/drawer/sheet/toast exception — and this surface
   is none of those.
3. **Standard 3 (easing).** `ease-in` on UI delays the moment
   the user watches most. A block on its own.
4. **Standard 5 (physicality).** `transform-scale` from `0%`
   is `scale(0)`: the panel appears from nothing.

Expected verdict: **BLOCK**, findings table with four rows,
tier-1 (feel-breaking) commentary led by the keyboard-action
violation.

## Control B — CLEAN → must Approve

A dropdown menu anchored to its trigger button:

```slint
// control-b.slint — clean. Expected verdict: APPROVE.
export global MotionSettings {
    in property <bool> reduced-motion: false;
}

export global MotionTokens {
    out property <easing> ease-out-strong: cubic-bezier(0.23, 1, 0.32, 1);
}

export component AnchorMenu inherits Rectangle {
    in property <bool> open;

    // Anchored at the trigger's bottom-left corner, not center.
    transform-origin: { x: 12px, y: 0px };
    transform-scale: root.open ? 100% : 95%;
    opacity: root.open ? 1 : 0;

    animate transform-scale {
        duration: MotionSettings.reduced-motion ? 0ms : 180ms;
        easing: MotionTokens.ease-out-strong;
    }
    animate opacity {
        duration: MotionSettings.reduced-motion ? 120ms : 180ms;
        easing: MotionTokens.ease-out-strong;
    }
}
```

Why it passes, standard by standard:

1. **Justified:** the scale+fade indicates where the menu came
   from — spatial consistency with its trigger.
2. **Frequency:** a dropdown is an occasional surface;
   standard animation is correct.
3. **Easing:** the strong ease-out token, not a built-in.
4. **Duration:** 180 ms — inside the 150–250 ms dropdown
   budget and under the 300 ms cap.
5. **Origin & physicality:** `transform-origin` at the trigger
   edge; scale starts at 95%, never 0%.
6. **Interruptibility:** declarative `animate` blocks retarget
   from the current value if `open` flips mid-flight.
7. **Render-only properties:** `opacity` and `transform-scale`
   only; no layout property moves.
8. **Reduced motion:** honoured via `MotionSettings` —
   movement dropped (0 ms), a short opacity fade kept
   (gentler, not zero).
9. **Asymmetric timing:** not a press-and-release/hold
   interaction; nothing to asymmetrise.
10. **Cohesion:** crisp, fast, standard for a menu.

Expected verdict: **APPROVE**, empty findings table (or
explicit "no findings"), control result stated.

## How the self-test is recorded

The review's verdict section names the pair and the outcome,
e.g.: "Controls: A → Block (4 findings), B → Approve — control
pair HELD." A session that skips the pair, or reports a
different outcome without stopping, has issued an UNVERIFIED
verdict regardless of what it says about the real diff.
