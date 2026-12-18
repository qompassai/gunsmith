# Bounded parameter sets

Three dials, each 1–10, chosen per surface class. The numbers are
budgets, not vibes: each band names what it permits.

| Surface class | Variance | Motion | Density |
|---|---|---|---|
| Operate — tools, editors, settings | 3–4 | 2–3 | 5–7 |
| Operate — data-dense (grids, dashboards) | 3 | 2 | 7–8 |
| Operate — consumer app screen | 4–6 | 3–5 | 4–6 |
| Persuade — product landing | 6–8 | 4–6 | 3–4 |
| Persuade — trust-first (medical, public, finance) | 3 | 2 | 5 |
| Read — docs, help | 3–4 | 1–2 | 4–5 |
| Experience — showcase | 7–9 | 5–7 | 2–3 |

- **Variance**: layout symmetry → asymmetry. High variance is spent
  in one named place (the lock's single bold moment); the rest of
  the surface stays quiet.
- **Motion**: an allowance ceiling. The realised motion still passes
  `local-review-ui-motion` (sub-300 ms UI budgets, ease-out tokens,
  interruptibility, reduced-motion) and OE-1b. A motion parameter of
  6 never licenses what those gates block.
- **Density**: information per viewport. Density above 6 requires
  the state matrix (local-screen-contract) to be complete — dense
  surfaces fail on missing states, not on looks.

Deviations: one line in the lock, naming the dial, the value, and
the reason. Unexplained deviation is drift.
