# Sprite Acting — Bevy/Rust notes

Sketches, not drop-in code: adapt component names to the game's
conventions. Assumes Bevy 0.1x ECS (`Commands`, `Query`, `Res<Time>`,
`Transform`). All angles radians, time seconds.

## Shared: easing helpers

```rust
pub fn ease_out_back(x: f32) -> f32 {
    let s = 1.70158;
    1.0 + (s + 1.0) * (x - 1.0).powi(3) + s * (x - 1.0).powi(2)
}
pub fn ease_in_out(x: f32) -> f32 {
    if x < 0.5 { 2.0 * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(2) / 2.0 }
}
```

## Idle breathe

One component, one system — attach to any character root.

```rust
#[derive(Component)]
pub struct Breathe {
    pub phase: f32,      // randomize per character: rand 0..TAU
    pub amp_px: f32,     // 1.5..3.0 scaled to sprite size
}

fn breathe_system(time: Res<Time>, mut q: Query<(&Breathe, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (b, mut tr) in &mut q {
        let p = b.phase;
        tr.translation.y = b.amp_px * (2.0 * (TAU * 1.1 * t + p).sin()
            + 0.7 * (TAU * 1.73 * t + p + 1.3).sin());
        let s = 1.0 + 0.012 * (TAU * 1.1 * t + p + 0.6).sin();
        tr.scale = Vec3::new(2.0 - s, s, 1.0); // volume-ish preserve
        tr.rotation = Quat::from_rotation_z(0.02 * (TAU * 0.53 * t + p + 2.1).sin());
    }
}
```

Note: writing `translation.y` absolutely each frame fights other
systems (e.g. a hop). Compose instead: keep a `base_y` in the component
or apply breathe to a child "visual" node while gameplay moves the
parent. Child-node layering (root → visual → parts) is the standard fix.

## Squash & stretch run

```rust
#[derive(Component)]
pub struct RunCycle {
    pub phase: f32,        // advances by stride_hz * dt
    pub stride_hz: f32,    // 2.2..3.0
    pub hop_height: f32,   // px
}

fn run_cycle_system(time: Res<Time>, mut q: Query<(&mut RunCycle, &mut Transform)>) {
    let dt = time.delta_secs();
    for (mut r, mut tr) in &mut q {
        r.phase = (r.phase + r.stride_hz * dt) % 1.0;
        let stretch = 1.0 + 0.15 * (TAU * r.phase).sin();
        tr.scale = Vec3::new(1.0 / stretch, stretch, 1.0);
        tr.translation.y = r.hop_height * (PI * r.phase).sin().abs();
        tr.rotation = Quat::from_rotation_z(-0.12); // forward lean
    }
}
```

Footfall events (for dust puffs / landing settle): emit when `phase`
wraps past 0. Use a `prev_phase` field and an `EventWriter`.

## Spring-damper trailer (antenna, hair, scarf)

Trailer entity stores its own pos/vel; anchor read from the primary's
`GlobalTransform` each frame.

```rust
#[derive(Component)]
pub struct Trailer {
    pub stiffness: f32,   // 60..140 snappy, 20..50 floppy
    pub damping: f32,     // ~0.6 * 2*sqrt(k) for wobble
    pub max_len: f32,     // px; clamp radius
    pub vel: Vec2,
}

fn trailer_system(
    time: Res<Time>,
    anchors: Query<&GlobalTransform>,
    mut q: Query<(&Trailer, &AnchorRef, &mut Transform)>,
) {
    let dt = time.delta_secs().min(1.0 / 30.0); // clamp for stability
    for (mut t, aref, mut tr) in &mut q {
        let anchor = anchors.get(aref.0).unwrap().translation().truncate();
        let mut pos = tr.translation.truncate();
        let accel = t.stiffness * (anchor - pos) - t.damping * t.vel;
        t.vel += accel * dt;
        pos += t.vel * dt;
        let off = pos - anchor;
        if off.length() > t.max_len {
            pos = anchor + off.normalize() * t.max_len;
            t.vel *= 0.5;
        }
        tr.translation.x = pos.x;
        tr.translation.y = pos.y;
        tr.rotation = Quat::from_rotation_z((off.y).atan2(off.x) - FRAC_PI_2);
    }
}
```

Stability: semi-implicit Euler (velocity first, as above) is stable for
these k at 60 fps; clamp dt. On teleports, snap `pos = anchor`.

## Blink timer

```rust
#[derive(Component)]
pub struct Blinker { pub next: f32, pub closing: f32 }

fn blink_system(
    time: Res<Time>,
    mut q: Query<(&mut Blinker, &mut Sprite)>, // or swap child visibility
) {
    for (mut b, mut sprite) in &mut q {
        b.next -= time.delta_secs();
        if b.next <= 0.0 {
            b.closing = 0.07; // ~2 frames shut + 2 opening
            b.next = 2.5 + rand::random::<f32>() * 2.5;
        }
        if b.closing > 0.0 {
            b.closing -= time.delta_secs();
            // squash the eye/pupil sprite vertically, or swap texture
        }
    }
}
```

Simplest robust blink: scale the whole eye-child y to 0.1 for 70 ms.
Punctuate: expose `blink_now(&mut Blinker)` and call it on dialogue
line end / state change.

## Gesture tween (overshoot)

A tiny tween runner beats a tween library for one-off gestures:

```rust
#[derive(Component)]
pub struct Gesture {
    pub t: f32, pub dur: f32,
    pub from: Vec3, pub to: Vec3,
}

fn gesture_system(time: Res<Time>, mut q: Query<(Entity, &mut Gesture, &mut Transform)>, mut cmds: Commands) {
    for (e, mut g, mut tr) in &mut q {
        g.t += time.delta_secs();
        let x = (g.t / g.dur).clamp(0.0, 1.0);
        tr.translation = g.from.lerp(g.to, ease_out_back(x));
        if x >= 1.0 { cmds.entity(e).remove::<Gesture>(); }
    }
}
```

## Performance notes

- All of the above is per-entity trig: trivial cost. The pool pattern
  matters only for particles (see game-feel-juice), not for these.
- Detune phases per entity (`rand 0..TAU`) — synchronized breathing
  across characters reads as robotic.
- Pause ambient systems when the game is paused: gate on a
  `GameState` run condition, not on `Time` (which keeps running).
