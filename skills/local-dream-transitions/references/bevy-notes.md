# Dream Transitions — Bevy/Rust notes

Sketches. A transition manager owns the whole sequence as a tiny state
machine; scenes are just entity roots swapped underneath. Freeze
gameplay by gating game systems on `!transition_active`.

## Transition manager skeleton

```rust
#[derive(Resource, Default)]
pub struct Transition {
    pub phase: TransPhase,
    pub t: f32,
    pub dur: f32,
}

#[derive(Default, PartialEq)]
pub enum TransPhase { #[default] Idle, Departure, Passage, Arrival }

pub fn transition_active(tr: Res<Transition>) -> bool {
    tr.phase != TransPhase::Idle
}
```

Drive it in one system; each phase spawns/despawns its effect entities
and advances `t`. On `Arrival` end: despawn effect root, set
`phase = Idle`. Game systems add `.run_if(not(transition_active))`.

## Flash quad

> **OE-1b — HELD (D-785).** This sketch implements the
> light-flash cut, held under the fence in `../SKILL.md`
> Operating Rule 7 and `techniques.md` §3: rapid near-white
> fullscreen flashes are an automatic Block under
> `local-review-ui-motion`'s OE-1b override, the gate of
> record. Retained as record, not a standing prescription.

Fullscreen sprite on a UI-layer camera entity (always on top):

```rust
#[derive(Component)]
pub struct Flash { pub alpha: f32 }

fn flash_system(time: Res<Time>, mut q: Query<&mut Sprite, With<Flash>>) {
    let dt = time.delta_secs();
    for mut s in &mut q {
        // exponential decay after a 2-frame hold
        s.color.set_alpha(s.color.alpha() * (-14.0 * dt).exp());
    }
}
```

Spawn with alpha 0.85, color near-white, despawn when alpha < 0.02.
Hold: skip decay for the first 2 frames via a `hold: u8` counter.

## Particle-bloom open

Reuse the pooled burst from game-feel-juice (or a local pool): spawn
80 sparks at center with radial velocities, plus a scene-fade:

```rust
// scene root alpha: fade via a fullscreen black rect in reverse,
// or per-sprite — cheapest is a black overlay rect fading OUT:
#[derive(Component)] pub struct FadeRect;
fn fade_out_system(time: Res<Time>, mut q: Query<&mut Sprite, With<FadeRect>>) {
    let mut s = q.single_mut();
    let a = (s.color.alpha() - time.delta_secs() / 0.5).max(0.0);
    s.color.set_alpha(a);
}
```

Sequence: black rect at 1.0 → mote appears (0.15 s) → burst + rect
fades over 0.5 s → done.

## Iris wipe (shader or stencil)

Cheapest robust approach: a fullscreen shader material with a
`radius` uniform:

```glsl
// fragment: d = distance(uv, center); alpha = smoothstep(radius, radius + soft, d)
```

In Bevy: `Material2d` with uniforms `radius`, `center`, `soft`,
`invert` (wipe out vs in). Animate `radius` in the transition system.
Pixel-art stepped edge: quantize `d` before the smoothstep
(`d = floor(d * steps) / steps`). If shaders are heavy for the target,
fake it: a black fullscreen sprite with a circular hole is hard
without stencil — prefer the shader; it's one tiny material.

## Push/slide with parallax

Move scene roots (parent entities of all layer roots):

```rust
#[derive(Component)]
pub struct SlideRoot { pub dir: Vec2, pub depth: f32 } // depth 0 far .. 1 near

fn slide_system(time: Res<Time>, mut q: Query<(&SlideRoot, &mut Transform)>, mut tr: ResMut<Transition>) {
    let x = (tr.t / tr.dur).clamp(0.0, 1.0);
    let e = ease_in_out(x); // or ease_out for arrival
    for (s, mut t) in &mut q {
        let dist = SLIDE_PX * (0.6 + 0.7 * s.depth); // parallax factor
        t.translation.x = s.dir.x * dist * (1.0 - e);
    }
}
```

Two roots (outgoing, incoming) with opposite `dir`, staggered start
times — track per-root delay in the component.

## Scale punch

On the main camera (or a camera parent):

```rust
// passage: scale 1.0 -> 1.06 (ease_out), arrival: 1.06 -> 1.0 (ease_in_out)
camera_scale = 1.0 + 0.06 * punch_curve(phase_t);
```

Apply to an intermediate camera-rig entity, never the camera with UI
children — punching UI reads as a bug.

## Particle handoff

The stream entity lives under the transition manager root (not the
scene root), so scene swap doesn't kill it:

```
TransitionRoot
├── StreamEmitter (persists across swap)
├── SceneA_Root (despawned at swap)
└── SceneB_Root (spawned at swap)
```

Emitter rate: thicken (×3) during departure, thin (×0.3) during
arrival. Same seed/color/direction throughout — continuity is the
effect.

## State-freeze contract

While `transition_active`: no input handling, no gameplay timers, no
physics. Simplest: schedule game systems in an `Update` sub-schedule
gated by `not(transition_active)`, transition systems in their own
schedule that always runs. Document this in the game's schedule —
a transition that lets a timer expire mid-wipe is a real bug class.
