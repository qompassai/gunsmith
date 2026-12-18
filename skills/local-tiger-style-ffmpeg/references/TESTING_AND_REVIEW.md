# Tiger Style FFmpeg — Testing, Review, Anti-Patterns

Detail for `TIGER_STYLE_FFMPEG.md` §§18–20; section numbers match the
main document. Open when writing or reviewing a converter suite, running
a review, or checking a command against known failure shapes.

## 18. Testing

Converter suites are **half validation, half adversarial**, run on
the machine + ffmpeg version the converter is pinned to, and re-run
on any version change.

Validation half:

- Known-clip round-trips: a short checked-in clip with known probe
  census; each converter's output probed and compared field-by-field
  against its contract.
- Decoded-content equality: extraction of a known frame compared
  pixel-for-pixel against the reference PNG.
- Determinism check: the same converter run twice on the same input
  produces identical output hashes (or identical decoded content
  where §8 scopes the claim that way).
- GIF assembly: frame count, dimensions, and loop behaviour verified
  by decoding the result.

Adversarial half:

- **VFR source** (phone capture): converters must normalize or reject
  per contract, never emit frame-indexed claims from it raw.
- **Rotation-tagged source:** extraction output orientation matches
  the contract's stated choice.
- **Missing audio stream:** `audio-pull@1` fails loudly; video
  converters that don't need audio succeed and record the absence.
- **Odd dimensions** (non-multiple-of-2 heights for `yuv420p`):
  the converter pads/crops explicitly or rejects — never lets the
  encoder fail cryptically or silently scale.
- **Corrupt/truncated input:** post-probe catches short output; no
  partial file at the deliverable path.
- **Zero-length and single-frame inputs:** bounds logic holds; no
  divide-by-zero in fps-divisor selection.
- **Untagged colour:** output carries the contract's stated
  interpretation, pinned in argv.
- **Wrong delivery shape:** a file that violates its delivery
  profile (wrong codec, wrong aspect, wrong loudness) MUST be
  rejected by `delivery-check@1` with FAIL rows naming the facts —
  the positive control for §24. A conforming file MUST pass.
- **Changed input under a plan:** executing a §25 plan after the
  input changed MUST refuse (`plan_inputs_changed`); executing it
  against the unchanged input MUST succeed.
- **Destination equals input:** a converter MUST refuse and leave
  the input's hash untouched (§25).

---

## 19. Review Checklist

- [ ] Machine probed (`ffmpeg -version` line, encoder/filter census)
      and recorded; converter pinned to that version.
- [ ] Input ffprobe census recorded: streams, codecs, pix_fmt, rate
      class, rotation, colour tags, duration.
- [ ] Converter named and versioned; full argv in the run record;
      wrapper follows tiger-style-bash.
- [ ] Every re-encode has explicit quality (`-crf`/`-preset` or
      equivalent); lossless intent uses a lossless path and says so.
- [ ] `-c copy` only with pre/post probe evidence; cut points
      verified, not assumed.
- [ ] Colour space, range, and `pix_fmt` stated in the contract and
      pinned in argv wherever reinterpretation is possible.
- [ ] Bounds named: fps divisor + frame cap, tile geometry, timeout,
      scratch dir; two-pass where a size bound governs.
- [ ] Measurement claims state instrument + thresholds; loop claims
      keep the diff-series CSV; verdict claims use two thresholds or
      two instruments.
- [ ] Determinism claim scoped (input hash, converter, machine,
      version) and gated on decoded comparison where it matters.
- [ ] No playback anywhere; loudness reported as numbers; `ffplay`
      absent.
- [ ] Output post-probed against the contract and hashed; no partial
      output at a deliverable path; scratch deleted.
- [ ] Tier A media stayed in its tree; outputs carry provenance.
- [ ] Script converters emit their contract from their own parser
      (§22) and return the §23 structured result; no hand-maintained
      duplicate schema exists.
- [ ] Deliverables with a named profile passed `delivery-check@1`;
      the check result is filed with the run record (§24).
- [ ] Destructive or long encodes were planned before they ran;
      the plan's input fingerprint matched at execution (§25).
- [ ] Required capabilities were resolved available by the §26
      census on the machine that ran the job — not assumed, and
      never read off an `unknown`.

---

## 20. Anti-Patterns

| Pattern | Why it fails | Do this instead |
| --- | --- | --- |
| `ffmpeg -i in.mp4 out.gif` | Default palette, banding, huge file, unstated rate/loop | `gif-assembly@1`: palettegen/paletteuse, stated fps/loop (§11) |
| Omitting `-crf`/`-preset` | Quality policy is a library default | Explicit quality in every re-encode (§5) |
| `-c copy` cut assumed frame-exact | Cuts land on keyframes | Verify actual in/out by probe/frame (§6) |
| `-ss` after `-i` for a big grid | Decodes everything up to each seek | Input seeking for grids; exact shape only for cited frames (§14) |
| Trusting exit code 0 | Dropped streams and zero-frame outputs exit 0 | Post-probe against the contract (§15) |
| Unbounded `fps=1` dump | Hours of video → tens of thousands of frames | fps divisor computed from probed duration + frame cap (§9) |
| JPEG frames for judging | Compression artefacts become "findings" | PNG at judging resolution (§7) |
| Single-threshold scene scan as a cut list | Fades invent cuts; matched lighting hides them | Two thresholds, agreement stated (§13) |
| Re-encoding per pipeline step | Generation loss compounds | Decode once to lossless interchange, encode once (§5) |
| Letting scale default the range/matrix | Silent colour reinterpretation | Pin matrix/range in argv (§7) |
| Playing output to "check" it | Violates the audio silence rule; proves nothing numeric | loudnorm/astats numbers (§12) |
| Leaving grids/proxies in the workspace | Scratch becomes permanent clutter | One scratch dir, deleted at task end (§16) |
