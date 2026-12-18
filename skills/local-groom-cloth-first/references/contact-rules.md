# Contact rules for cloth on an animated character

Failure-derived rules for cloth resting on, sliding over, or caught
between parts of a moving, skinned body — plus the stability rules
that came with them and a port-verification shape worth reusing.

> **Provenance.** Re-authored in the estate's own words from
> three-drape (Serdar Öztürk), https://github.com/serdarozturk/three-drape,
> read 2026-12-10 at commit `00246cab600d2f8eceafba5bec3f3f2517b563fb`
> (2026-12-09). Licence: Apache License 2.0, verified at the repo
> root (`LICENSE`, `NOTICE`) on the day of reading. Sources within
> the repo: `README.md` and `docs/notes.md`. No source text is
> reproduced; every rule below is restated from the failure it was
> learned from. three-drape is itself a port of NeDO (Zhou et al.,
> Apache-2.0); the contact rules in §B and the per-vertex margin
> machinery are three-drape's own additions per its NOTICE. The
> measurements quoted are the source's (Apple M2, WebGPU) and are
> cited as evidence for the rule, not as estate numbers.

How to read a rule: **failure** (what was observed) → **rule**
(what to do) → **estate** (how it lands on the Blender cloth-first
route in this skill: pattern → sew → simulate → skin, collision
against the body mesh, final frame applied, BVH census).

## A. Colliders and margins

**A1. Only cloth vertices collide, so flat cloth cuts corners.**
*Failure:* collision is tested per cloth vertex; a cloth triangle
spanning a curved collider dips below the surface between its
corners — for a sphere, by `sqrt(R² + (d/2)²) − R` for edge length
`d` (6 mm for a 10 cm edge on a 20 cm sphere).
*Rule:* inflate analytic colliders by that dip, computed from the
cloth's actual edge length, not a global constant.
*Estate:* Blender cloth is also vertex-driven. Our flat
`thickness_outer 4 mm / distance_min 6 mm` pair is a starting
point, not a law: on coarse garments over tight body curves
(elbows, knees, bust) the margin must cover the edge's sagitta or
the census will find the cloth inside the body mid-edge even when
every vertex is clean.

**A2. Margin follows the sagitta: `d² / (8R)`.**
*Failure:* coarser cloth cut deeper across a knee; the demo sets
margin per resolution (6 mm at 56 waist segments, 12 mm at 40).
*Rule:* margin ≈ edge length squared over eight times the body
curve's radius — it grows with the *square* of edge length, so
halving mesh resolution quadruples the margin the same body needs.
*Estate:* when a garment is re-meshed coarser for solve speed,
re-derive the collision distances from the new edge length;
carrying the fine mesh's distances over is a silent penetration
source.

**A3. Parts thinner than a cloth edge get their own margin.**
*Failure:* fingers are thinner than the dress's edges; cloth
vertices pass either side of a finger and the cloth slowly wraps
the hand and stays wrapped. Two cures, both measured: ~half a
cloth edge of extra per-vertex margin on the thin part, or a
convex-hull "mitten" collider on the hand bone with the hand's own
triangles excluded from collision.
*Rule:* any body part thinner than the garment's edge length is
collided as a padded proxy, never as its drawn triangles.
*Estate:* hands are the standing case on rigged characters; a
hull proxy on the hand bones belongs in the collision setup for
any garment with sleeves or a skirt that can reach the hands.
(The estate's known armscye/underarm penetration pockets are the
same family: thin, fast, close to cloth.)

**A4. The push side comes from triangle facing.**
*Failure:* inside/outside is read from the closest triangle's
winding; an inconsistently wound collider pushes cloth to the
wrong side, and an open mesh only works while cloth stays on its
front.
*Rule:* collider meshes are consistently outward-facing, checked
before the solve; mirrored (negative-scale) parts need explicit
handling, not luck.
*Estate:* verify the body collision mesh's normals as a pre-flight
step. A garment "exploding" on one body region is a facing defect
until proven otherwise.

## B. Contact arbitration on a moving body

**B1. Query contact at the start pose; carry it with the surface.**
*Failure:* contact looked up at the end pose misses thin parts
that move further than their own thickness within one step — the
part is simply not where the lookup happens.
*Rule:* find each vertex's contact against the surface where the
step *starts*, then carry that contact along with its triangle to
the end of the step.
*Estate:* at bake frame rates an estate limb moves centimetres
per frame. Any contact or census logic that only sees final poses
will miss exactly the fast, thin parts (fingers, elbows in a
swing). Substeps (quality steps) shrink the gap; the rule is to
evaluate contact against the motion, not the still.

**B2. A resting contact beats a nearer surface.**
*Failure:* a hand settles on a hip. The cloth on the hip now lies
*inside* the hand's volume, so its nearest surface is the back of
the hand — nearest-surface arbitration teleports the cloth out
through the hand.
*Rule:* a vertex in front of a surface and within ~1.5 contact
radii of its margin *keeps* that surface as its contact, even when
another surface is nearer.
*Estate:* layered contact (garment between body and a resting
hand, arm resting on a skirt) needs stickiness in the arbitration,
not pure nearest-distance. When a bake shows cloth popping from
under a resting limb to outside it between frames, suspect this
before tuning stiffness.

**B3. In a gap narrower than two margins, the wider margin yields.**
*Failure:* cloth caught between two facing surfaces (hand and
thigh) has no position that is outside both when the gap is
narrower than the sum of the two margins; naive rules push it
inside one of them, where it vanishes or wraps permanently.
*Rule:* the wider margin gives way; the vertex's contact is the
surface it is deeper into, which holds the cloth in the middle of
the gap.
*Estate:* the second witness is the source's sewn shirt: cloth
caught between upper arm and ribs "has no side to go to", and an
arm kept coming out through a sleeve in the run. What was kept
from that fight: pin the shoulder seams beside the neck, hold the
upper arms off the ribs, a generous collision margin, a *smaller*
contact radius, and a mesh no coarser than ~2.2 cm (coarser failed
sooner). Treat arm-against-torso as a designed contact case, not
an accident.

**B4. If the pose closes the gap entirely, fix the pose.**
*Failure:* the character's clips rest the hands 2–17 mm off the
thighs — less than two margins plus cloth need. No contact rule
tried got out of it; cloth ended inside the leg or wrapped on the
hand for good. The cure was in the animation: open each arm at the
shoulder by a degree or two, leaving two margins and 12 mm
between hand-proxy and thigh.
*Rule:* a garment that fails only in specific clips is a
clearance problem until proven otherwise: measure the clip's
minimum body-part gap against the collision budget (two margins +
cloth thickness) before touching solver parameters. A small pose
offset is a legitimate fitting aid. And cloth that ends a move on
the wrong side of a limb *stays* there — budget a reset, not a
recovery.
*Estate:* this is the same species as the skill's elbow baste pin
— a recorded fitting aid, not a cheat. Record pose clearances in
the garment's build notes the way the baste is recorded.

**B5. Teleporting a collider drags the cloth with it.**
*Failure:* snapping a collider mesh to a new pose by hand makes
it sweep from old pose to new in a single step, dragging cloth
along the sweep.
*Rule:* after any manual re-pose, declare the colliders as
standing where they are; the next step starts from the new pose,
not from a sweep.
*Estate:* when a bake is done in segments with the character
re-posed between them, restart the sim at the new pose (fresh
settle) instead of simulating through the jump.

**B6. Cloth left inside the body is pushed out first.**
*Failure:* a limb swinging into a skirt sinks into it if the
cloth it displaces is left inside the mesh.
*Rule:* before the solve, any cloth a step would leave inside the
collider is moved out to the surface, so the limb carries the
cloth along.
*Estate:* mirrors the skill's census discipline — penetration
pockets are a named residual. Add the push-out as an explicit
pre-apply pass on the final frame rather than accepting the raw
solver frame.

**B7. Thin parts impose a speed limit, not just a margin.**
*Failure:* a part thinner than the distance cloth (or the part)
travels in one step can be crossed outright, whatever the margin.
*Rule:* step size is bounded by (thinnest relevant part's
thickness) against (its speed); if the animation breaks the bound,
the answer is substeps, not a bigger margin.
*Estate:* fast gestures at 24 fps are the risk case; quality
steps are the budget line that buys this bound.

## C. Self-contact and layered garments

**C1. Detection cadence is a speed limit.**
*Failure:* pairs are listed once per substep and clipped updates
(Divide-and-Truncate) stop *listed* pairs passing; an unlisted
pair can meet freely until the next listing. The per-substep move
allowance (0.425 query radii) is therefore a hard speed cap:
2.5 m/s at a 2 cm query radius and 300 substeps/s. A sphere at
3 m/s still put one vertex 2.5 mm inside the cloth when the query
radius did not grow with the mover's speed (72 mm inside without
any contact response); at 6 m/s it went through.
*Rule:* the query radius follows the fastest mover, cloth or
collider; know the fastest vertex in the scene and size detection
to it.
*Estate:* Blender's self-collision has the same shape (distance +
quality). A fast skirt hem against a slow body is two different
detection problems; the hem sets the budget.

**C2. Do not over-filter near neighbours on coarse cloth.**
*Failure:* the reference skips self-contact pairs within two
rings; on a coarse mesh (edges longer than ~6 contact radii)
neighbouring triangles folding through each other is exactly what
makes hard creases, so the port only skips pairs sharing a vertex.
*Rule:* the near-neighbour exclusion shrinks as the mesh coarsens.
*Estate:* estate garments are coarse by web-demo standards; if
fold creases interpenetrate, check the exclusion before the
distances.

**C3. Contact does not untangle.**
*Failure:* folds that passed through each other while contact was
off stay passed through with it on (measured: 558 edge-triangle
intersections with contact off, 0 with it on from the start).
*Rule:* self-contact is on from the first frame of the bake. A
penetrated start state is a restart, not a setting change.
*Estate:* applies verbatim to the Blender route — settle frames
are part of the solve, and the census runs on them too.

**C4. Garments that don't feel each other are a draw-order lie.**
*Failure:* separately simulated cloths do not collide; the
source hides interpenetration at render time with a stencil
draw-order (`layerGarments`) — the outer garment wins every
pixel. It also hides an inner garment that is *rightly* in front
(a skirt blown up over a shirt).
*Rule:* if layers are simulated independently, record which pairs
are truly resolved and which are only draw-masked; give an inner
garment its own larger contact radius against the body when it
must keep clear of one worn under it.
*Estate:* our garments are skinned by weight transfer from an
outfit of record and simulated one at a time — the same blind
spot. The build record for a layered costume should name the
masking, so a later "the shirt clips the dress" report starts
from the truth.

## D. Stability and rest

**D1. Stiffness, mass, step size and iterations trade as one budget.**
*Failure:* a hanging dress (5 cm edges, density 0.2, stretch 20)
exploded at 5 iterations with nothing touching it; stable at
stretch 5 / area 10, at density 0.8, or at 15 iterations. Working
bound: keep `stretchStiffness · dt² / (density · area per vertex)`
near or below 1 at low iteration counts.
*Rule:* when a solve diverges untouched, change one leg of the
budget — softer, heavier, smaller step, or more iterations —
never all four blind.
*Estate:* stated for a learned solver, but the shape is general:
our Blender settings (mass 0.35, tension/compression 12) sit in
the same trade. A divergence is a budget violation first and a
bug second.

**D2. The contact layer must cover per-step travel.**
*Failure:* with a 2 mm contact layer at 60 steps/s, cloth falling
at 2 m/s moves 3 cm per step, lands deep inside the layer, and
the solve diverged at 15+ iterations; a 1 cm layer was stable.
*Rule:* contact thickness ≥ the fastest cloth's per-step travel,
or the step rate goes up until it is.
*Estate:* at bake rates this is the distance_min-vs-frame-rate
version of B7: slow bakes need thick contact or substeps.

**D3. Guard the iteration; cap what it hands on.**
*Failure:* the optimizer has no line search; a hard kick (a
running knee into the skirt) sent one substep's step scale off
and the cloth to NaN at every setting tried.
*Rule:* reject a diverging step — if the final residual is worse
than the best iterate by a wide factor (the source uses 3× the
smallest gradient rms), end at the best iterate and reset the
step scale; converging steps are untouched. Companion cap: what
an iteration passes to the next is at most the per-substep
truncation allowance, so scale cannot feed back runaway.
*Estate:* the Blender route applies the final frame — the
analogue is a census gate *between* solve and apply: a frame
whose BVH census regressed against the previous accepted frame
is rejected and re-solved, never applied blind.

**D4. Friction without sticking creeps forever.**
*Failure:* the reference's friction has no sticking; a landed
sheet kept sliding at ~1.2 mm/s rms for half a minute, folds
slipping every few seconds. More iterations and velocity
thresholds did not change it; a smaller friction epsilon only
slowed it 4×.
*Rule:* carry each contact's accumulated slide across steps and
let friction act on the sum — then a pull smaller than friction
is met in full and the vertex stays. This includes cloth-cloth
pairs, whose slide must be handed over when pairs are re-detected
each step. Measured result: rest in 3–6 s instead of minutes.
*Estate:* if a settled garment creeps in the tail of a bake, the
friction model is the suspect, not gravity or the pattern.

**D5. A large pinned share is itself a risk factor.**
*Failure:* with a fully pinned sheet under a free one, the
learned optimizer jumped vertices by centimetres and one run
diverged. In the dress, pinned-only regions (the bodice) were
finally *excluded* from the solver and drawn at their pins —
including them broke hems as the pinned share grew (skirt came
apart, longest edge 75 cm).
*Rule:* pins are structural and minimal; a region that only
follows its pins should not be solved at all; census the pinned
fraction when a solve degrades.
*Estate:* the skill already pins by geometry after the weld;
add the fraction check — a garment that is mostly pins is a
skinning problem wearing a cloth costume.

**D6. Stacked cloth at low step rates climbs.**
*Failure:* at 60 substeps/s, three 2 mm sheets on a sphere never
rested — gravity moves a sheet 2.7 mm per step, more than the gap
to the sheet below, so they climbed in waves. 3 mm thickness or
10 iterations instead of 5 fixed it.
*Rule:* layer gap must exceed per-step gravitational travel, or
the step rate/iterations go up.
*Estate:* layered garments settled at low frame rates; if layers
pump or climb in the settle, measure this before the contact
distances.

## E. Solve coarse, draw fine — and judge the pair you solved

**E1. The draw mesh is not the solve mesh.**
The source solves coarse and draws a Loop-subdivided surface.
The fine mesh rounds the coarse folds, adds none of its own, and
lies 2–4 mm *inside* the coarse surface on curves — which the
collision margin has to cover as well. It carries no UVs.
*Estate:* the same split as groom cards (solve/guide asset ≠
render asset). Whichever mesh is drawn, the margin budget in §A
must include the draw mesh's inset, or the rendered garment sits
inside the body the solved garment cleared.

**E2. Judge penetration on the step's own pairing.**
*Failure:* when a step resolves late, drawing the collider at its
newest pose while the cloth shows the just-resolved step makes
the collider look as if it passes through the cloth.
*Rule:* verdicts are read from the (collider pose, cloth state)
pair that was actually solved together.
*Estate:* verdict renders must pose the body from the same frame
the cloth was baked at — a re-posed beauty render is not evidence
about penetration, in either direction.

## Port-verification shape (for any future solver port)

three-drape's checks are the estate's parity discipline in
miniature, and they are the reusable part if a Rust cloth solver
is ever commissioned (the NeDO evaluation's gated study). The
shape, in order:

1. **Fixture from the reference itself.** A generator script runs
   the original implementation and writes the fixture
   (`network_ref.json` from the original network + checkpoint).
   The port reproduces the network's outputs on random inputs to
   3e-6 relative error. The reference authors' code makes the
   exam; the port does not grade its own homework.
2. **Gradients against finite differences.** The analytical
   energy gradient and the contact gradient each match finite
   differences of the energy they claim to differentiate — the
   cheapest possible proof that the ported maths is the maths
   intended.
3. **Search structures against brute force.** Pair detection
   returns *exactly* the pair set a brute-force search finds
   (858 vertex-triangle + 2,440 edge-edge on a folded, noisy
   sheet); the BVH's closest points match testing every triangle
   (4,000 random points against a deforming, moving mesh); signed
   distance against an analytic sphere within 0.35 mm.
4. **Two implementations, two substeps, adversarial scenes.**
   GPU solver vs CPU reference solver after exactly two substeps:
   1.4e-7 m on a wrinkled pinned cloth on a sphere (wind, damping,
   friction on), 3.6e-7 m on two sheets in contact — with the pair
   count itself required to match (2,798). Equivalence is proven
   on short horizons before any long run is compared.
5. **Named non-goal, written down.** On a flat cloth in free fall
   the two solvers drift apart: the gradient is near zero, so
   float rounding picks the direction. Recorded as a known,
   explained divergence — not a failure, not hidden.
6. **End-state test with a negative control.** A sheet dropped on
   another comes to rest 1.95 mm above it, zero intersections, on
   both backends; with contact off it falls through. The control
   proves the test can fail.
7. **Public-API tests.** A skinned two-bone arm is followed to
   6e-8 m with no render in between; a mirrored mesh keeps its
   outside; a 6 mm margin moves the contact surface by exactly
   6 mm. The surface users touch is tested, not only internals.
8. **Stated limit.** The complete reference solver was never run
   end-to-end (it needs Linux + an NVIDIA GPU), so no
   trajectory-level comparison exists. The verification is
   layered equivalence checks — and says so.

Estate mapping: this is the same shape as this skill's own
planted-defect controls (C1–C3) and the folds programme's
consumer-parity re-runs, generalised to a solver: fixture from
the reference, finite-difference gate on every gradient,
brute-force oracle for every search structure, two-substep
equivalence before long-run claims, negative controls, and the
non-goals named in advance.
