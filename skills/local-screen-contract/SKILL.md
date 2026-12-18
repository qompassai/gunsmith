---
name: local-screen-contract
description: >-
  Before implementing any estate screen from a
  brief, sketch, screenshot, or prior product, produce a structural
  screen contract — regions, component mapping, token bindings, and
  the full state matrix — and get it confirmed; generation proceeds
  only against the contract. Applies to Slint screens and web pages.
  Use when asked to build a screen from a design input, or when a UI
  lane keeps drifting from the intended structure. Adapted clean-room
  from cosmefae's screen-contract and chudarin's flow/state planning
  (design-skills review, 2026-12-09).
metadata:
  content_label: sfw
---

# Screen Contract

## References index

- `references/contract-schema.md` — the contract's fields (JSON) and
  the rules for filling each: region extraction, component anatomy,
  token binding categories, the visual-delta list.
- `references/state-matrix.md` — the state matrix format and the
  minimum state set per screen type.

Load the body first; open references when producing a contract.

## The rule

Never generate a screen directly from an image or a paragraph. The
contract is the checkpoint between input and code: structural,
reviewable in a minute, and binding on the build. It is how a screen
stays dual-usable — the agent builds from the contract as data; the
human confirms the same contract as a readable summary.

## Workflow

1. **Load the surface context.** The surface's design lock
   (`local-design-lock`) names the token source and component
   catalogue. No lock and no declared token source → stop and say
   so; never assume another project's conventions.
2. **Identify the input.** Brief (text), screenshot/sketch (visual),
   or existing screen (port). Ambiguous input is clarified before
   extraction, in one question.
3. **Extract regions and anatomy.** Split the screen into semantic
   regions (header, list-area, cta-area — never layer names). For
   each main component, record its anatomy as structure, not
   impression: outer layer { inner parts } + sibling layers, from
   what the input actually shows.
4. **Map components.** Every region maps to an existing component
   from the catalogue, or is explicitly marked `new` with the reason
   no existing component covers it. Ad-hoc duplicates of existing
   components are a contract defect.
5. **Bind tokens.** Each region/component lists the semantic tokens
   it uses (see the binding table in the schema). Raw values in a
   contract are defects; a needed token that does not exist is
   listed as a lock amendment, not invented inline.
6. **Declare platform services.** For each screen, enumerate every
   OS-provided service it invokes — file chooser, sharing,
   notifications, or an explicit `none`. Estate surfaces are
   Wayland-first: on Linux/Wayland each service is mediated through
   `xdg-desktop-portal` (Hyprland is the named target), never an
   X11-only or compositor-specific path. Record the platform-neutral
   service contract separately from the Linux/Wayland, Android, and
   Windows adapters; a platform with no equivalent names its
   limitation and fallback. Portal cancellation, denial, and
   unavailable-service outcomes belong in the state matrix.
7. **Write the state matrix.** Every screen in the contract carries
   its states (default, loading, empty, error, success, disabled,
   focus, and the flow's entry/exit/interruption paths) per
   `references/state-matrix.md`. A screen whose matrix is missing
   states is not ready to build.
8. **Confirm, then build.** The contract is presented (Owner or the
   commissioning lane's gate) and confirmed before code. For a port,
   the contract also carries the **visual delta**: each place the
   target's current values differ from the input's, with the action
   (fix / add / update) — no silent drift in either direction.
9. **Build to the contract; deviations amend it.** If implementation
   discovers the contract is wrong, the contract is amended and
   re-confirmed for that item — the code never just wanders off.

## Quality gates

- Contract exists and is confirmed before implementation starts.
- Every region maps to a catalogued component or a justified `new`.
- Token bindings are semantic; zero raw values; zero invented tokens.
- Platform services are enumerated per screen, portal-mediated on
  Linux/Wayland, and abstracted for Android/Windows adapters.
- State matrix complete for every screen in the contract, including
  portal cancellation, denial, and unavailable-service outcomes.
- Ports carry an explicit visual-delta list.
