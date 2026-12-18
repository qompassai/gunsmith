# UI Motion Audit Playbook — Slint edition

The eight audit categories, what to look for in each, and the
exact target values to cite in findings and plans. Ported from
Emil Kowalski's `improve-animations/AUDIT.md`
(github.com/emilkowalski/skills @ `64eb3deb`, MIT) from CSS/React
to Slint 1.19.1 + Rust hosts. Never approximate a value that
appears here — copy it.

Where an upstream rule has **no Slint analogue**, the section
says so explicitly and gives the estate form instead. Nothing
was dropped silently.

Token form used throughout: Slint has no CSS variables. Estate
motion tokens live in a `global` block in the app's `.slint`
files, referenced as `Motion.<name>`:

```slint
global Motion {
    out property <duration> dur-press: 120ms;
    out property <duration> dur-ui: 200ms;
    out property <duration> dur-sheet: 350ms;
    out property <easing> ease-out-strong: cubic-bezier(0.23, 1, 0.32, 1);
    out property <easing> ease-in-out-strong: cubic-bezier(0.77, 0, 0.175, 1);
    out property <easing> ease-sheet: cubic-bezier(0.32, 0.72, 0, 1);
    out property <bool> reduce-motion: false; // settings-backed, see §6
}
```

No shared token-file skill exists — the former forward
reference to a planned `local-animate-ui` never landed and
was removed 2026-12-01 (U-MEDIA, per A-MEDIA M-4). Each app
carries its own `global Motion`; a plan that introduces a value
adds it there, never inline as a fresh literal.

## 1. Purpose & frequency

Every animation must answer "why does this animate?" — spatial
consistency, state indication, feedback, explanation, or
preventing a jarring change. "It looks cool" on a
frequently-seen element is not a purpose.

| Frequency | Decision |
| --- | --- |
| 100+ times/day (keyboard shortcuts, dialogue advance, screen/tab switches) | No animation. Ever. |
| Tens of times/day (hover effects, list navigation, frequent toggles) | Remove or drastically reduce |
| Occasional (modals, drawers, sheets, toasts) | Standard animation |
| Rare / first-time (ident, onboarding, feedback, celebrations) | Can add delight |

Hunt for: animations on keyboard-initiated actions; transitions
on the dialogue-advance path in visual-novel surfaces (the
single highest-frequency interaction there); decorative motion
on list rows or hover states hit constantly. The strongest fix
is often **delete the animation**.

## 2. Easing & duration

Decision order for easing (Slint keywords: `linear`, `ease`,
`ease-in`, `ease-out`, `ease-in-out`, `cubic-bezier(...)`):

- Entering or exiting → **ease-out** (starts fast, feels responsive)
- Moving / morphing on screen → **ease-in-out**
- Hover / color change → **ease**
- Constant motion (progress, ambient cycles) → **linear** or a
  driven curve (see §4 on clock-driven ambient motion)
- Default → **ease-out**

**`ease-in` on UI is always a finding** — it starts slow,
delaying the exact moment the user is watching. Slint's built-in
keywords are too weak for deliberate motion; plans introduce the
strong custom curves as tokens:

- `cubic-bezier(0.23, 1, 0.32, 1)` — strong ease-out for UI
- `cubic-bezier(0.77, 0, 0.175, 1)` — strong ease-in-out for on-screen movement
- `cubic-bezier(0.32, 0.72, 0, 1)` — iOS-like sheet/drawer curve

Duration budgets — **UI animations stay under 300 ms. Modals,
drawers, sheets, and toasts are the documented exceptions**
(modals and drawers up to 500 ms; toasts 400 ms `ease`):

| Element | Duration |
| --- | --- |
| Button press feedback | 100–160 ms |
| Tooltips, small popovers | 125–200 ms |
| Dropdowns, selects | 150–250 ms |
| Modals, drawers, sheets | 200–500 ms |
| Marketing / explanatory | Can be longer |

Hunt for: `ease-in` anywhere; bare `ease`/`linear` on entrances
(toasts excepted); durations > 300 ms on UI elements other than
modals, drawers, sheets, toasts; the same hand-typed duration
literal repeated with near-miss values (a §7 consolidation
finding as well).

## 3. Physicality & origin

- **Never appear from nothing** — upstream's "never `scale(0)`".
  Slint form: no entrance that starts at zero size, zero scale,
  or fully transparent with no offset. Target: start at
  0.9–0.97 scale-equivalent (or a small positional offset) +
  `opacity: 0`.
- **Trigger-anchored elements grow from their trigger**, not
  from screen center: popovers, dropdowns, sheets summoned by a
  button. Slint mechanism: `transform-origin` on
  transform-driven motion (rotation, and scale where the element
  carries it), or — where the element can't transform — animate
  `x`/`y`/`opacity` from the trigger's rectangle, passed in as
  properties. **Flag:** upstream's CSS form
  (`transform-origin: var(--transform-origin)`, supplied by the
  component library) has no Slint equivalent indirection; the
  trigger's geometry must be plumbed explicitly. **Modals are
  exempt** — they appear centered; center origin is correct
  there. Do not report it.
- **Press feedback**: a pressed-state change on every pressable
  (background shift, or scale 0.95–0.98) within 100–160 ms,
  ease-out. In Slint this is the `TouchArea.pressed` binding —
  instant state changes with an `animate` on the visual property
  are the standard form.

Hunt for: entrances from nothing; pure-fade entrances on
trigger-anchored elements with no positional story; pressables
with no pressed feedback.

## 4. Interruptibility

The mechanism distinction that matters in Slint:

- **`animate` blocks are transitions.** When the target property
  changes mid-flight, the animation retargets from the current
  value. Anything triggered rapidly or reversible mid-motion
  (toggles, expand/collapse, stacking toasts, screen chrome)
  must be an `animate` block (or a spring, below).
- **Rust `Timer` clocks are the keyframe analogue.** A
  `TimerMode::Repeated` callback writing a property every tick
  does not retarget: interrupt it and it restarts, fights the
  new target, or snaps. Timer-driven motion is correct for
  **continuous ambient cycles** whose phase is the point
  (breathing, sway, a pendulum, a trance grade — the D-1397
  layered-plates-and-numbers pattern), and a finding when it
  drives **triggered, reversible UI motion**.
- **Pointer-follow motion tracks 1:1.** During a drag or a
  pointer-driven parallax, the driven property follows the
  pointer directly. Smoothing it with a fixed-duration `animate`
  block lags the hand by up to the full duration and keeps
  drifting after the pointer stops. Smoothing belongs to the
  release/settle phase only.
- **Gesture release uses springs with velocity handoff**, not
  fixed-duration tweens: dismiss on velocity
  (|distance|/elapsed > ~0.11 px/ms) not distance alone; rising
  friction (rubber-banding) at drag boundaries instead of hard
  stops. The estate implementation is the shared spring utility
  (`local-spring-gesture-physics`); an audit flags fixed-tween drag
  releases and names that utility as the target.
- **Asymmetric timing**: deliberate phases (press, hold,
  destructive confirm) animate slower; the system's response
  snaps. Slint mechanism: `states` with separate `in`/`out`
  transitions carrying different durations. Symmetric timing on
  press-and-release is a finding.
- Spring character when a spring is specified: bounce subtle
  (0.1–0.3); visible bounce reserved for drag-to-dismiss and
  playful moments.

Hunt for: Timer-driven triggered motion; `animate` blocks
smoothing pointer-follow properties; drag releases on fixed
tweens; symmetric press/release timing.

## 5. Performance

- **Cheap properties** (no re-layout): `opacity`, `x`, `y`,
  `transform-rotation`, transform scale. **Expensive**:
  animating `width`/`height` (or any property a layout reads)
  inside `VerticalLayout`/`HorizontalLayout`/`GridLayout`
  re-runs layout for the subtree every frame. Prefer moving a
  wrapper's `x`/`y` over resizing layout-managed children;
  measured-height reveals (accordions) are the documented
  exception.
- **Upstream's `transition: all` has no Slint syntax** — Slint
  animates named properties only. Its estate analogue is the
  **hot binding chain**: a root property written per tick that
  dozens of bindings read re-evaluates every dependent each
  tick. Audit the fan-out of clock-driven properties, not just
  their count.
- **Per-frame host work**: a `Timer` callback that allocates,
  formats strings, or rebuilds models every tick is the
  setState-per-frame trap in Rust form. Flag it; the fix is
  computing on change, not on tick.
- **No CSS/WAAPI-vs-rAF question exists in Slint** — the
  framework renders; the host's job is to not feed it garbage
  per tick (above). **Flagged, no analogue.**
- **Blur**: upstream's blur-mask crossfade and sub-20px blur
  budget have **no Slint analogue** — Slint has no arbitrary
  element blur filter. Crossfades in Slint are opacity-only; a
  double-exposure crossfade is a §7 finding with no blur cure.
  **Flagged, no analogue.**

Hunt for: `animate width`/`animate height` inside layouts;
clock properties with wide binding fan-out; per-tick allocation
in Timer callbacks.

## 6. Accessibility & motion safety

- **OE-1b (estate law, outranks feel)**: no flashing, strobing,
  or rapid full-screen luminance swings; dynamic-stage
  transitions must be slower, flicker-free. Any violation is a
  HIGH finding in every mode, and a DELETE/SLOW ground in remove
  mode regardless of the animation's purpose or frequency.
- **Reduced motion**: upstream's `prefers-reduced-motion` media
  query has **no Slint analogue the framework reads** —
  **flagged**. Estate form: the app-level `Motion.reduce-motion`
  bool (settings-backed), checked by motion that moves position
  or scale. Reduced means fewer and gentler, **not zero**: keep
  opacity/color transitions that aid comprehension, drop
  movement. An implementation that nukes all feedback is a
  finding, as is movement with no reduced-motion path.
- **Hover gating**: upstream's `@media (hover: hover)` also has
  no direct Slint form — **flagged**. Estate form: hover-driven
  motion (`TouchArea.has-hover` and friends) is a finding on
  touch-first surfaces (MoonDeep mobile, torogao-mobile) unless
  it is inert decoration that never carries state — touch fires
  false hovers on tap, and state must never ride on hover alone.

Hunt for: flashing/looping luminance effects; movement with no
reduced-motion handling; hover-carried state on touch builds.

## 7. Cohesion & tokens

- Motion matches the product's personality — a negotiation
  game's parchment register is not the workbench's crispness.
  One bouncy component in a crisp app is a finding.
- Curves and durations live as shared tokens (the `global
  Motion` block). Five hand-typed near-identical
  `cubic-bezier(...)` literals is a consolidation finding —
  census them with the duration sweep from the SKILL.
- Group entrances: **30–80 ms stagger**, non-uniform, one
  entrance per container. Slint mechanism: `animate` `delay:
  index * <30–80>ms` on repeated elements. Stagger is
  decorative — it must never block interaction.
- Crossfades that visibly double-expose both states are a
  finding; the upstream blur mask is unavailable (§5), so the
  estate cure is a shorter crossfade or a hard cut with an
  opacity bridge.

Hunt for: duplicated near-identical easings/durations; list/grid
entrances with no stagger at occasional frequency; double-expose
crossfades.

## 8. Missed opportunities

The additive category — places that don't animate but should.
In this skill it is also find mode; the gate and output format
live in the SKILL.md.

- State changes that teleport (screen swaps, `if`-block content,
  layout jumps) where a brief transition prevents a jarring
  change.
- Spatially-connected UI (a panel summoned by a trigger) with no
  motion explaining where it came from.
- Rare, high-emotion moments (first-run, signing, success)
  rendered with none of the delight budget they're allowed.
- Use parent-relative geometry (percentages of the element's own
  size/parent), never hardcoded pixel offsets, for entrances —
  upstream's `translateY(100%)` rule in Slint form.

Report at most 4 in audit mode (5–7 in find mode, gate-passed),
grounded in observed UX seams — not a wishlist.
