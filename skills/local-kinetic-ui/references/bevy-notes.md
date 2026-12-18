# Kinetic UI — Bevy/Rust notes

Sketches. Bevy's text stack (`Text`, `Text2d`) doesn't expose per-glyph
rects easily — notes below say where to reach for `cosmic-text` /
`glyph_brush` layout or monospace math.

## Typewriter

```rust
#[derive(Component)]
pub struct Typewriter {
    pub full: String,
    pub reveal_at: Vec<f32>, // seconds, per char index
    pub t: f32,
    pub shown: usize,
}

impl Typewriter {
    pub fn new(full: &str) -> Self {
        let mut reveal_at = Vec::with_capacity(full.len());
        let mut t = 0.0;
        let mut chars = full.chars().peekable();
        while let Some(c) = chars.next() {
            t += 1.0 / 45.0;
            match c {
                ',' => t += 0.15,
                '.' | '!' | '?' => t += 0.30,
                _ => {}
            }
            // '…' : handle as single char with +0.55
            reveal_at.push(t);
        }
        Self { full: full.to_string(), reveal_at, t: 0.0, shown: 0 }
    }
}

fn typewriter_system(
    time: Res<Time>,
    mut q: Query<(&mut Typewriter, &mut Text)>,
) {
    for (mut tw, mut text) in &mut q {
        tw.t += time.delta_secs();
        let n = tw.reveal_at.iter().filter(|&&rt| rt <= tw.t).count();
        if n != tw.shown {
            tw.shown = n;
            text.0 = tw.full.chars().take(n).collect();
            // TODO: per-char pop needs per-glyph entities (see below)
        }
    }
}
```

Advance/skip: on input, set `tw.t = f32::MAX` (reveals all). Blinking
cursor: separate `Text` entity with the next char or "▾", toggled by a
1.8 Hz timer once `shown == full.len()`.

Per-character pop / emphasis: spawn one `Text2d` entity per character
(monospace advance math for x positions) instead of a single `Text`.
Cost is fine for dialogue-length strings (<200 entities). Then each
char entity gets its own pop tween on reveal.

## Dialogue panel

Panel = 9-slice or plain bordered `Node` (UI) / sprite (world). Pop:

```rust
// reuse the Gesture tween pattern from sprite-acting's bevy-notes:
// scale 0.92 -> 1.0 with ease_out_back over 0.22 s, translate +12px -> 0
```

Queue: a `DialogueQueue(Vec<Line>)` resource; the panel system shows
the head line, advances on input. Portrait: `Image` node swapped per
speaker. Keep the panel entity alive across lines; only swap text.

## Personality progress

```rust
#[derive(Component)]
pub struct Loader {
    pub actual: f32,   // 0..1 real progress
    pub shown: f32,    // eased display value
    pub stall_t: f32,
    pub status_i: usize,
    pub status_t: f32,
}

fn loader_system(time: Res<Time>, mut q: Query<(&mut Loader, &mut Text, &Children)>) {
    // shown: fast to 0.7, crawl to 0.99, stall, snap to 1.0
    // status lines: curated [&str], advance every 0.8..1.4 s
    // barber-pole: scroll a striped texture's UV offset while actual < 1
}
```

Bar rendering: a `Node` with a clipped fill child (width % = shown);
barber-pole via a repeating stripe texture with `background_position`
scroll — in Bevy UI, animate a shader or swap to a `TextureAtlas` with
2 stripe frames. Simpler: two overlapping stripe sprites alternating
visibility at 8 Hz reads as motion.

Stall: when `actual >= 0.99` and real work isn't done, hold `shown`
at 0.99 for up to 2.5 s with status "almost there…" then snap.

## Glitch text

Burst component with a timer; while active, offset 2–3 colored copies:

```rust
#[derive(Component)]
pub struct Glitch { pub t: f32 } // counts down from 0.1 (6 frames)

fn glitch_system(mut q: Query<(&mut Glitch, &mut Transform, &mut TextColor)>) {
    // while t > 0: random slice offsets on x, rgb-split via 3 stacked
    // text entities (red/cyan tints, ±2px). Restore on expiry.
}
```

Practical setup: the glitching line is 3 entities (R, G, B tinted
copies) normally co-located; the system separates them during bursts
and restores after. Char scramble: swap `Text.0` with a scrambled copy
for 1 frame (keep the original in the component).

## Text disintegration

Needs glyph rects. Options:
1. **Monospace math**: `x = origin + col * advance` — exact for
   monospace fonts, zero dependencies. Recommended for pixel-art UIs.
2. `bevy_cosmic_edit` / manual `cosmic-text` layout to get real rects.

Per word (left→right, 90 ms stagger): spawn 6–12 particles from the
word's rect (use the pooled particle system from game-feel-juice —
same pool, glyph-colored), fade the word's text entity over 0.25 s.

```rust
#[derive(Component)]
pub struct Disintegrate { pub delay: f32, pub t: f32 }

fn disintegrate_system(
    time: Res<Time>, mut q: Query<(Entity, &mut Disintegrate, &mut TextColor, &GlobalTransform)>,
    mut particles: EventWriter<SpawnParticle>, // your pool's event
    mut cmds: Commands,
) {
    for (e, mut d, mut color, gtr) in &mut q {
        d.t += time.delta_secs();
        if d.t < d.delay { continue; }
        let k = ((d.t - d.delay) / 0.25).clamp(0.0, 1.0);
        color.0.set_alpha(1.0 - k);
        if !d.emitted {
            d.emitted = true;
            let p = gtr.translation().truncate();
            for _ in 0..10 {
                particles.write(SpawnParticle {
                    pos: p + rand_in_rect(),
                    vel: Vec2::new(rand(-70.0, 70.0), rand(40.0, 140.0)),
                    color: glyph_color, life: rand(0.5, 0.9),
                });
            }
        }
        if k >= 1.0 { cmds.entity(e).despawn(); }
    }
}
```

Reassembly: same component with `delay` and reversed velocity sign +
gather ease — or simply run the particle pool backward conceptually:
spawn particles at scattered positions with velocity *toward* the
glyph rect, fade the glyph in as they arrive.

## Count-up

```rust
#[derive(Component)]
pub struct CountUp { pub from: f32, pub to: f32, pub t: f32, pub dur: f32 }

fn count_up_system(time: Res<Time>, mut q: Query<(&mut CountUp, &mut Text)>) {
    for (mut c, mut text) in &mut q {
        c.t += time.delta_secs();
        let x = (c.t / c.dur).clamp(0.0, 1.0);
        let e = 1.0 - (1.0 - x).powi(3); // easeOutCubic
        text.0 = format!("{}", (c.from + (c.to - c.from) * e) as i64);
    }
}
```
