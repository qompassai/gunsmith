# Ambient Life — Bevy/Rust notes

Sketches, not drop-in code. One component + one system per class; all
ambient systems share a global scale resource for the reduced-motion
/ pause gate.

## Shared scaffolding

```rust
#[derive(Resource)]
pub struct AmbientScale(pub f32); // 1.0 normal, 0.0 off (reduced motion)

fn ambient_active(scale: Res<AmbientScale>) -> bool {
    scale.0 > 0.001
}
```

Run every ambient system with `.run_if(ambient_active)` and multiply
amplitudes by `scale.0`. Gameplay must be unaffected at 0.

Cheap 1D value noise (no dependency):

```rust
pub struct Noise1d { table: [f32; 64], t: f32 }

impl Noise1d {
    pub fn sample(&mut self, dt: f32, rate: f32) -> f32 {
        self.t += dt * rate;
        let x = self.t % 64.0;
        let i = x as usize % 64;
        let j = (i + 1) % 64;
        let f = x - x.floor();
        let s = f * f * (3.0 - 2.0 * f); // smoothstep
        self.table[i] * (1.0 - s) + self.table[j] * s // in [-1, 1]
    }
}
```

Fill `table` with `rand -1..1`. One `Noise1d` per flickering light
(different rates), or one shared with per-light phase offsets.

## Twinkle field

```rust
#[derive(Component)]
pub struct Twinkle {
    pub base: f32, pub amp: f32,
    pub omega: f32, pub phase: f32,
    pub sparkle: bool,
}

fn twinkle_system(
    time: Res<Time>, scale: Res<AmbientScale>,
    mut q: Query<(&Twinkle, &mut Sprite, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for (tw, mut sprite, mut tr) in &mut q {
        let k = 0.5 + 0.5 * (tw.omega * t + tw.phase).sin();
        let sharp = k.powf(2.5);
        sprite.color.set_alpha((tw.base + tw.amp * sharp) * scale.0);
        if tw.sparkle {
            let s = 1.0 + 0.6 * k.powi(3);
            tr.scale = Vec3::new(s, s, 1.0);
        }
    }
}
```

Spawn: 40–120 entities at scene setup, random pos/phase/rate. Use one
shared 4-point sparkle texture; tint via `sprite.color`.

## Dust motes

```rust
#[derive(Component)]
pub struct Mote {
    pub home: Vec2, pub ax: f32, pub tx: f32, pub px: f32,
    pub ay: f32, pub ty: f32, pub py: f32,
}

fn mote_system(time: Res<Time>, mut q: Query<(&Mote, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (m, mut tr) in &mut q {
        tr.translation.x = m.home.x
            + m.ax * (TAU * t / m.tx + m.px).sin();
        tr.translation.y = m.home.y
            + m.ay * (TAU * t / m.ty + m.py).sin();
    }
}
```

Additive blend: Bevy sprites default to alpha blend; for additive use a
custom material or `bevy_sprite` with `Sprite { color, .. }` — in
practice, draw motes with a `Mesh2d` + `ColorMaterial` using
`AlphaMode::Add`, or accept alpha blending at low alpha (fine for
faint motes). Keep one shared soft-dot texture.

## Light flicker

Attach `Flicker { noise: Noise1d, rate: f32 }` to the lamp sprite; the
system samples noise and writes alpha (and optionally a paired tint
rect's alpha at 10% strength — link via component or children).

```rust
fn flicker_system(time: Res<Time>, mut q: Query<(&mut Flicker, &mut Sprite)>) {
    let dt = time.delta_secs();
    for (mut f, mut sprite) in &mut q {
        let n = f.noise.sample(dt, f.rate); // [-1, 1]
        sprite.color.set_alpha(f.base_alpha * (1.0 + 0.06 * n));
    }
}
```

## Beams + floor pools

Beam entity: tall gradient texture, additive. Pair each beam with a
floor-pool ellipse child so they share phase:

```rust
#[derive(Component)]
pub struct Beam { pub base_alpha: f32, pub phase: f32, pub noise: Noise1d }

fn beam_system(time: Res<Time>, mut q: Query<(&mut Beam, &Children)>, mut sprites: Query<&mut Sprite>) {
    // sample noise once per beam, apply to beam sprite and pool child
}
```

Simpler: make the pool a child entity and propagate via a second query
on `ChildOf`. Width swell via `transform.scale.x`.

## Rune rings

```rust
#[derive(Component)]
pub struct RuneRing { pub omega_deg: f32, pub phase: f32 }

fn rune_ring_system(time: Res<Time>, mut q: Query<(&RuneRing, &mut Transform, &mut Sprite)>) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    for (r, mut tr, mut sprite) in &mut q {
        tr.rotate_z(r.omega_deg.to_radians() * dt);
        sprite.color.set_alpha(0.55 + 0.25 * (TAU * 0.8 * t + r.phase).sin());
    }
}
```

Counter-rotation: spawn rings with +12, −20, +7 deg/s. Elliptical view:
set `scale.y = 0.6` once at spawn; rotation composes correctly because
Bevy applies rotation before scale in the local transform... note:
`Transform` composes T·R·S, so rotating then scaling squashes the ring
in world Y — which is exactly the tilted-floor look. 

## Day/night grade

```rust
#[derive(Resource)]
pub struct DayNight { pub t: f32, pub dur: f32 } // t: 0 day → 1 night

fn grade_system(
    time: Res<Time>,
    mut dn: ResMut<DayNight>,
    mut tint: Query<&mut Sprite, With<GradeTint>>,
    mut lights: Query<&mut Sprite, (With<LampLight>, Without<GradeTint>)>,
) {
    dn.t = (dn.t + time.delta_secs() / dn.dur).clamp(0.0, 1.0);
    let x = dn.t * dn.t * (3.0 - 2.0 * dn.t); // smoothstep
    let tint_color = Color::srgb(1.0, 0.98, 0.94).lerp(Color::srgb(0.62, 0.55, 0.85), x);
    for mut s in &mut tint { s.color = tint_color.with_alpha(0.35 * x); }
    for mut s in &mut lights {
        s.color = Color::srgb(1.0, 0.9, 0.7).lerp(Color::srgb(0.7, 0.75, 1.0), x);
    }
}
```

`GradeTint`: a fullscreen sprite on a layer above the world, below UI,
alpha-blended. Drive `dn.t` from gameplay time instead of wall time for
game-tied cycles.

## Spawning pattern

Build one `spawn_ambient Scene` function per scene that creates all
twinkles/motes/debris/beams with randomized phases in a loop. Keep
counts as constants at the top so the Owner can tune density per scene.
Despawn the whole ambient root entity on scene exit — parent everything
under one `AmbientRoot` entity.
