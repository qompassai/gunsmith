# Eval sets and rater calibration

## Building the set

- Sample journeys from real use first (session records, support
  questions, the surface's own logs). Synthetic journeys fill named
  gaps only, and are marked synthetic.
- Every set includes: the top happy-path journeys; the messy middle
  (partial input, changed mind, interrupted task); the adversarial
  edge (nonsense, self-contradiction attempts, prompt-injection
  shaped input, requests the surface must refuse).
- Each journey states: starting state, user actions, what success
  looks like per dimension, and the failure that would score zero.
- Journeys that attach a file, share a result, or trigger a
  notification include the platform-service leg: on Linux/Wayland,
  the `xdg-desktop-portal` flow under Hyprland, including cancel and
  denial; on intended Android/Windows builds, the adapter's
  equivalent flow. Record the platform beside the journey so a
  conformance failure is never mistaken for an AI-quality score.
- Size the set to the decision: a ship gate wants breadth (30+
  journeys); a regression re-run wants the same set, unchanged.

## Gold examples and calibration

- 5–8 journeys are gold: scored by the Owner or by consensus, with
  the reasoning written beside the score.
- A rater calibrates by scoring the gold set blind. Agreement =
  share of gold journeys scored within ±10 of gold on every
  dimension. Below 80% agreement, the rater is briefed on the
  disagreements and recalibrates, or does not rate.
- Calibration results are recorded in the eval report. An eval whose
  raters never calibrated is reported as uncalibrated, in those
  words.
