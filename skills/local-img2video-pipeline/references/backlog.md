# Backlog — img2video pipeline

Items the Owner has ruled into the pipeline's future work. Each entry names its trigger; nothing here runs until its trigger fires or the Owner commissions it.

## LTX-2.5 shot-list pattern (Owner ruling 2026-11-29, D-R12 remainder walk)

- **Pattern:** drive LTX-2.5 image-to-video generation from a structured shot list — per-shot framing, motion, and duration as data — rather than one prose prompt per clip. The shot list is the authoring surface; generation consumes it shot by shot; the existing deterministic ffmpeg finishing stage assembles the shots.
- **Why:** multi-shot pieces (trailers, vignettes, presenter B-roll) currently have no authoring structure above the single clip. The shot list gives the pipeline the same data-first discipline the rest of the estate uses, and makes a multi-shot render resumable per shot.
- **Trigger:** a free A6000 heavy-compute slot AND a multi-shot piece actually commissioned. The LTX-2.5 base is 22B-class — A6000 work; the 4070 only via an unverified quant route.
- **Licence note:** LTX-2.x Community License (§4 restrictions) governs the base; the 2-step distill LoRA seen in the 2026-11-17 rollup is a USE-the-LoRA item only (its OpenVid-1M training footage is NOT estate training data).
- **Status:** backlog only — no lane, no download, no spend authorised by this entry.
