# Tiger Style for Verse — Reference Device (detail)

Full §16 of `TIGER_STYLE_VERSE.md`. Open when an example device or
in-island test shape is wanted. § references are to the main guide.

One small `creative_device` demonstrating the standard: declared narrow
effects, validated `@editable` input, a bounded counter, a transactional
failure context with a single commit point, and a `race` with a named
timeout arm. Its in-island test cases follow the main guide §14
`?failure` convention (sketched, not shipped as a framework).

> **Caveat — read before copying.** Unlike the Rust guide's reference
> module, this device **cannot be compiled by any gate available to
> this guide**: there is no headless Verse compiler (see
> `TOOLCHAIN_AND_DIVER.md`). It was written against the shipped-language
> documentation and digest conventions cited there and reviewed by hand
> against the main guide §§1–14. The verification it still owes is a
> manual one: paste it into a UEFN project at the pinned digest, run
> Build Verse Code, and run its suite in-island. Until that record
> exists, treat it as a reviewed draft of the standard, not as
> gate-verified code.

```verse
using { /Fortnite.com/Devices }
using { /Verse.org/Simulation }

# pulse_gate_device: while its button is pressed, opens a barrier for a
# bounded pulse, at most PULSES_MAX times. Demonstrates Tiger Style
# Verse: validated editables, narrow effects, one commit point.
pulse_gate_device := class(creative_device):

    # ── Editable fields: external input, validated in OnBegin (§10) ──
    @editable
    Button: button_device = button_device{}

    @editable
    Barrier: barrier_device = barrier_device{}

    @editable
    PulseSeconds: float = 2.0

    # ── Constants: every bound is named (§7) ──
    PULSE_SECONDS_MAX: float = 10.0
    PULSES_MAX: int = 64

    # ── State: one owner, this device (§8) ──
    var PulsesUsed: int = 0
    var PulseOpen: logic = false

    OnBegin<override>()<suspends>: void =
        # Trust boundary: an out-of-range editable gets a defined
        # behaviour — clamp and log — never silent trust (§10).
        if (PulseSeconds <= 0.0 or PulseSeconds > PULSE_SECONDS_MAX):
            Print("pulse_gate_device: PulseSeconds out of range, clamped")
            set PulseSeconds = 2.0
        Button.InteractedWithEvent.Subscribe(OnButtonPressed)

    OnButtonPressed(Agent: agent): void =
        # The failable work happens inside TryClaimPulse; the visible
        # effects happen here, after it succeeded — the commit point.
        if (TryClaimPulse[]):
            set PulseOpen = true
            Barrier.Enable()
            spawn { RunPulse() }

    # Mutate-then-validate (§5): the increment is provisional; the
    # bound check is the last failable expression. On failure the
    # increment rolls back and the caller sees only failure.
    TryClaimPulse()<transacts><decides>: void =
        set PulsesUsed = PulsesUsed + 1
        PulsesUsed <= PULSES_MAX

    # The pulse lifetime is a race with a named timeout arm (§9): the
    # barrier closes when the pulse elapses; the other arm exists so
    # a future early-close signal wins the same race by construction.
    RunPulse()<suspends>: void =
        race:
            Sleep(PulseSeconds)
            Sleep(PULSE_SECONDS_MAX)
        set PulseOpen = false
        Barrier.Disable()
```

In-island tests (§14 shape; `?failure` returns, tag-gated suite):

```verse
# Validation: a fresh device claims exactly PULSES_MAX pulses.
TestClaimBound(): ?failure =
    Device := pulse_gate_device{}
    for (N := 0..PULSES_MAX):
        if (not Device.TryClaimPulse[]):
            return failure{Msg := "claim failed inside the bound"}
    if (Device.TryClaimPulse[]):
        return failure{Msg := "claim succeeded past PULSES_MAX"}
    return false

# Adversarial: rollback — a failed claim leaves the counter unchanged.
TestClaimRollback(): ?failure =
    Device := pulse_gate_device{}
    for (N := 0..PULSES_MAX):
        Device.TryClaimPulse[]
    Before := Device.PulsesUsed
    if (Device.TryClaimPulse[]):
        return failure{Msg := "expected failure past the bound"}
    if (Device.PulsesUsed <> Before):
        return failure{Msg := "failed claim mutated the counter"}
    return false
```
