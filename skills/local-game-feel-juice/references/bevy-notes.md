# Game-Feel Juice — Bevy/Rust Notes

Sketches, not compile-verified code. They use long-stable Bevy APIs
(`Commands`, `Query`, `Transform`, `Res<Time>`, `EventWriter/Reader`);
adapt component paths to your Bevy version. For Light Show, these live
in `game/src/` systems, not in this skill.

## Easing helpers (pure functions — put in one module)

```rust
/// Standard easings. t in [0,1].
pub fn ease_out_cubic(t: f32) -> f32 { 1.0 - (1.0 - t).powi(3) }
pub fn ease_in_quad(t: f32) -> f32 { t * t }
pub fn ease_out_back(t: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}
/// Damped spring step for settle phases. Returns (new_pos, new_vel).
pub fn spring(pos: f32, vel: f32, target: f32, stiffness: f32,
              damping: f32, dt: f32) -> (f32, f32) {
    let accel = (target - pos) * stiffness - vel * damping;
    let vel = vel + accel * dt;
    (pos + vel * dt, vel)
}
```

## Juice event bus

One event type per game moment; systems subscribe. This keeps juice
decoupled from game logic.

```rust
#[derive(Event)]
pub enum JuiceEvent {
    /// position, base color, intensity 0..1
    Burst { pos: Vec2, color: Color, intensity: f32 },
    Shake { trauma: f32 },
    Flash { color: Color, peak_alpha: f32 },
    HitStop { seconds: f32 },
    Hop(Entity), // anticipation->jump->squash on a character
}
```

## Pooled particles

Pre-allocate `MAX` particle entities at startup with `Particle` data;
a burst system re-arms dead ones. Never `spawn` per particle.

```rust
#[derive(Component)]
struct Particle {
    vel: Vec2, life: f32, max_life: f32,
    size0: f32, gravity: f32, drag: f32,
    color: Color,
}

fn burst_system(
    mut events: EventReader<JuiceEvent>,
    mut pool: Query<(&mut Particle, &mut Transform, &mut Sprite)>,
    time: Res<Time>,
) {
    for e in events.read() {
        if let JuiceEvent::Burst { pos, color, intensity } = e {
            let n = (24.0 + 40.0 * intensity) as usize;
            let mut armed = 0;
            for (mut p, mut t, mut s) in pool.iter_mut() {
                if p.life > 0.0 { continue; }          // still alive
                let a = rand::random::<f32>() * std::f32::consts::TAU;
                let sp = 120.0 + rand::random::<f32>() * 200.0;
                p.vel = Vec2::new(a.cos(), a.sin()) * sp;
                p.max_life = 0.6 + rand::random::<f32>() * 0.4;
                p.life = p.max_life;
                p.gravity = 300.0; p.drag = 1.5;
                p.size0 = 3.0 + rand::random::<f32>() * 4.0;
                p.color = *color;
                t.translation = pos.extend(10.0);
                armed += 1;
                if armed >= n { break; }
            }
        }
    }
    let dt = time.delta_secs();
    for (mut p, mut t, mut s) in pool.iter_mut() {
        if p.life <= 0.0 { continue; }
        p.life -= dt;
        p.vel *= 1.0 - p.drag * dt;
        p.vel.y -= p.gravity * dt;
        t.translation += p.vel.extend(0.0) * dt;
        let k = (p.life / p.max_life).clamp(0.0, 1.0);
        s.color.set_alpha(k * k);              // easeInQuad fade
        let sc = p.size0 * (0.3 + 0.7 * k);
        t.scale = Vec3::new(sc, sc, 1.0);
        // hide dead particles instead of despawning
        if p.life <= 0.0 { s.color.set_alpha(0.0); }
    }
}
```

Note: `Sprite.color` alpha animation assumes a white 1×1 texture or a
soft-dot texture; use additive blending via a dedicated material or
`Sprite` with `BlendMode::Add` on newer Bevy (check your version's API).

## Trauma shake (single system, camera only)

```rust
#[derive(Resource, Default)]
struct ShakeTrauma(f32);

fn shake_system(
    mut events: EventReader<JuiceEvent>,
    mut trauma: ResMut<ShakeTrauma>,
    mut cam: Query<&mut Transform, With<Camera>>,
    time: Res<Time>,
) {
    for e in events.read() {
        if let JuiceEvent::Shake { trauma: t } = e {
            trauma.0 = (trauma.0 + t).min(1.0);
        }
    }
    trauma.0 = (trauma.0 - 1.2 * time.delta_secs()).max(0.0);
    let sh = trauma.0 * trauma.0;
    let t = time.elapsed_secs();
    for mut tr in cam.iter_mut() {
        // smooth pseudo-noise: two sines at incommensurate freqs
        let nx = (t * 39.0).sin() + (t * 23.0).sin() * 0.5;
        let ny = (t * 44.0).cos() + (t * 27.0).cos() * 0.5;
        tr.translation.x = nx * sh * 12.0;
        tr.translation.y = ny * sh * 12.0;
        tr.rotation = Quat::from_rotation_z(sh * 0.02 * (t * 31.0).sin());
    }
}
```

Keep a `base_camera_pos` if your camera also follows gameplay; add the
shake offset to the base instead of overwriting.

## Hop (anticipation → jump → squash land)

Drive with a small state machine on a `Hop { phase, t }` component:

- `Crouch` (0.12 s): scale → (1.15, 0.85), y dips 4 px, easeInQuad.
- `Rise` (0.18 s): y += 36 px easeOutCubic, scale → (0.9, 1.1).
- `Fall` (0.22 s): y back to 0, gravity feel via easeInQuad.
- `Squash` (0.08 s): scale → (1.3, 0.7).
- `Settle` (0.25 s): spring scale back to (1,1).

Volume preservation (`x*y ≈ 1`) in every phase is what makes it read
as squash & stretch rather than wobble.

## Hit-stop

```rust
#[derive(Resource, Default)]
struct HitStop { timer: f32 }

// on JuiceEvent::HitStop { seconds }: hitstop.timer = seconds; 
// each frame: if timer > 0 { timer -= real_dt; time_scale = 0.05 }
// else time_scale = 1.0
```

Implement via a `TimeScale(f32)` resource that gameplay systems multiply
their `dt` by; UI/dialogue systems use unscaled dt so text keeps typing.

## Flash quad

> **OE-1b fence (D-785).** The fullscreen flash this sketch
> drives is fenced in `../SKILL.md` Operating Rule 5 and
> `techniques.md` §4: an automatic Block under
> `local-review-ui-motion`'s OE-1b override, the gate of
> record, until a slower, flicker-free form passes it and
> the Owner's eye. Retained as record.

One fullscreen `Sprite` (or `Node` in UI space) with additive blending,
driven by a `Flash { alpha }` component decaying `exp(-12*dt)`. Spawn
once at startup, re-arm per event — same pooling rule as particles.
