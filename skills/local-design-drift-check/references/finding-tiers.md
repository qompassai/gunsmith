# Finding tiers and score

| Tier | Meaning | Disposition |
|---|---|---|
| `must` | Universal defect: accessibility floor broken, dead focus path, unresolvable token, value the lock forbids | Fix before done |
| `drift` | Off the surface's own system: raw value where a semantic token exists, component re-implemented instead of reused, spacing off the lock's scale | Fix by using the system's own token/component |
| `taste` | A known generic-default pattern the lock is silent on | Weigh; fix in new code; in existing code only when asked or when the lock is being revised |

**Kept as theirs:** the report lists what the surface's system does
on purpose that a generic checker would flag (declared gradients,
blurs, radii, separation technique), with the lock line that declares
it. These are never findings and never "fixed".

**Score:** findings weighted must=5, drift=2, taste=1, summed over
the checked files. Bands: 0 clean · 1–10 light · 11–25 noticeable ·
26+ heavy. The score is a triage number, not a grade: a single
`must` blocks regardless of band.
