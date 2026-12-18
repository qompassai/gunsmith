# Kinetic UI — Slint procedures (callable forms)

Named, callable Slint procedures for techniques that previously existed
only as prose (techniques.md), Bevy sketches (bevy-notes.md), or dated
SKILL.md amendments. Authored 2026-11-29 by the UI-domain lane.
Every procedure carries its Bloch label + origin. All durations are
checked against the `local-review-ui-motion` gate budgets where the
procedure animates an application surface; in-game dialogue
performance timing follows techniques.md (the gate's out-of-scope
carve-out for animated interface text), except OE-1b, which binds
everywhere: no procedure here flashes, strobes, or swings luminance
rapidly.

Shared tokens (use the gate's values of record; do not re-invent):

```slint
export global KineticTokens {
    out property <easing> ease-out-strong: cubic-bezier(0.23, 1, 0.32, 1);
    out property <duration> panel-in: 220ms;   // dialogue panel entrance
    out property <duration> panel-out: 180ms;  // asymmetric exit (Std 9)
    out property <duration> char-pop: 90ms;    // newest-char settle
}
```

## P1 — `DialoguePanel` (procedure: `show-line` / `advance`)

Label: **mechanism-extract, sfw**. Origin: Dream in Code installer/
dialogue study + BurnCrowSP MMBN walkthrough (both SFW tutorial
material); panel shape per Amendment 2026-11-27 (bottom bar, square
left portrait inset, name tag).

```slint
export component DialoguePanel inherits Rectangle {
    in property <string> speaker;
    in property <string> visible-text;   // host-driven substring (P2)
    in property <bool> typing;
    in property <bool> thought;          // P7 interiority styling
    in property <image> portrait;
    in property <bool> mouth-open;       // host flips ONLY while typing
    in property <bool> open;
    callback advance();

    height: 132px;
    background: #101418ee;
    border-width: 2px; border-color: #cfd8e3;
    border-radius: 8px;
    opacity: root.open ? 1 : 0;
    y: root.open ? 0px : 12px;           // 12px rise, no scale-from-0%
    animate opacity, y {
        duration: MotionSettings.reduced-motion ? 120ms : 220ms;
        easing: KineticTokens.ease-out-strong;
    }
    HorizontalLayout { padding: 12px; spacing: 12px;
        // square portrait inset, left (MMBN check #2)
        Rectangle { width: 96px; height: 96px;
            Image { source: root.portrait; width: 100%; height: 100%; }
            // mouth flap: a 6px overlay toggled by host while typing;
            // settles closed when typing == false (Amendment 2026-11-27)
            Rectangle { visible: root.mouth-open && root.typing;
                width: 18px; height: 6px; x: 39px; y: 62px;
                background: #402020; border-radius: 3px; }
        }
        VerticalLayout {
            Text { text: root.speaker; font-weight: 700;
                   color: root.thought ? #9fb4c8 : #ffd98a; }
            Text { text: root.visible-text; wrap: word-wrap;
                   color: root.thought ? #b9c9da : #f2f5f8;
                   font-italic: root.thought; }
            Text { text: root.typing ? "" : "▾";  // continue cursor
                   horizontal-alignment: right; }
        }
    }
    TouchArea { clicked => { root.advance(); } }
}
```

Host contract: the Rust host owns the reveal schedule (P2), sets
`mouth-open` at ~6 Hz **only while `typing`**, stops the blip (P3)
the instant typing ends, and `advance()` during typing completes
the line instantly (never replays).

## P2 — `reveal-schedule` (typewriter timing, host-side)

Label: **mechanism-extract, sfw**. Origin: techniques.md §1 (Dream
in Code). Callable form of the Bevy sketch, host-agnostic:

```
fn reveal_times(text) -> [ms]:        # precompute once per line
    t = 0
    for ch in text:
        t += 22                       # 1/45 s base interval
        if ch == ',':        t += 150
        if ch in '.!?':      t += 300
        if ch == '…':        t += 550
        if ch == '\n':       t += 400
        emit t
```
Per-character pop (newest char 1.3→1.0 over 90 ms easeOut) is
**not expressible per-glyph in Slint 1.19** (no per-glyph layout
access) — recorded as a platform gap, not faked; the panel-level
entrance above carries the motion instead.

## P3 — `blip-schedule` (dialogue blip, audio-as-files only)

Label: **mechanism-extract, sfw**. Origin: BurnCrowSP MMBN
walkthrough, Amendment 2026-11-27.
Procedure: while `typing`, emit one blip event per 2 chars revealed;
pitch is a per-speaker constant (regulars recognisable by ear);
blip ceases in the same tick typing ceases; thought lines (P7)
emit **no** blip. Estate audio rule binds: blips are files handed
to the audio owner, never played during generation/QC on primo.
**No blip asset exists in the estate yet** — this is a schedule
spec, not a shipped sound (see census: torogao `sfx/` holds
recipes only, zero .wav/.ogg).

## P4 — `PersonalityProgress` (installer bar with a stall)

Label: **mechanism-extract, sfw**. Origin: Dream in Code installer
(~1:02), techniques.md §3.
Callable mapping (host computes `displayed` from real progress):
fast 0→70 % in the first 40 % of elapsed, crawl 70→99 % over the
next 50 %, stall at 99 % **≤ 2500 ms** with the status line cycling
every 800–1400 ms from a curated list, then snap 99→100 % in
150 ms. Bar fill scrolls while active and **freezes during the
stall** (the freeze is the honesty signal). Percentage text uses
the eased value, never the raw value. Slint surface: a Rectangle
fill whose `width` binds to `displayed` — this is the gate's
*named measured exception pattern* inverted: progress fill is the
component's own content, not a layout-fed entrance; keep the
panel itself on opacity/transform only.

## P5 — `glitch-burst` (system/alien voice)

Label: **mechanism-extract, sfw**. Origin: techniques.md §4.
Procedure: bursts of 2–6 frames only — RGB-split (±2–3 px red/cyan
copies), 2–4 slice offsets (±4–12 px), 10–20 % char scramble for
1 frame — then clean 0.5–2 s. **OE-1b fence:** a burst is a text
offset effect, never a luminance flash; full-screen or repeated
>3 Hz glitch patterns are prohibited outright (gate escalation
trigger). Never glitch a line's first read.

## P6 — `count-up` + `digit-roll`

Label: **mechanism-extract, sfw**. Origin: techniques.md §6.
`shown = target * easeOutCubic(t)` over 600–1200 ms, integer
rendered; digit-roll staggers columns 40 ms apart, right to left.
In Slint: host-driven integer property + `animate` on a proxy
float is not available — drive from the host tick (this is
content performance, not a UI entrance; the gate's Timer finding
applies to rapidly-triggered UI motion, not score counters —
name the distinction in the adopting diff so the gate can judge).

## P7 — corpus performance procedures (2026-11-29 amendment, callable form)

Labels: **mechanism-extract** (devices harvested from corpus
DIALOGUE records; mechanism only, no corpus text). Origin:
`~/workspace/dialogue-consumer-20261129/REPORT.md` devices
D6/D7/V1/D2 + D10.

- `repeat-identically(line)`: a verbatim repeat reuses the stored
  reveal schedule, blip pitch, and register of its first
  performance — never recompute (D6/V3).
- `escalation-ramp(lines, peak)`: across planned repeats, scale
  the reveal interval ×0.92/step and blip pitch +2 %/step toward
  the named peak line, then reset; varies rate/intensity of the
  *same* performance only (Operating Rule 3 intact); peak line
  must still pass the readability floor (D7).
- `silent-beat(duration)`: hold the panel, stop blip and flap,
  leave the last line standing for the scripted duration; a
  pacing device, not dead air (V1).
- `interiority(line)`: thought channel — no blip, no mouth flap,
  `thought: true` styling on DialoguePanel (D2).
- `register(line, mode)`: delivery-mode variation as a typing
  parameter — whisper (interval ×1.4, smaller text), shout
  (interval ×0.8, bold), fragment/stutter (extra 90 ms pause
  after every 3rd char) (D10; newly incorporated here — the
  2026-11-29 codification mapped D10 to manga-pages lettering
  only, never to presentation timing).

**Walled out (not incorporated):** D11 trigger/echo phrasing —
narrative mechanism, nsfw-lane, lives in local-manga-pages'
walled section; it does not cross into this SFW procedure file.
