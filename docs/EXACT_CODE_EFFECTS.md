# Exact Code — How Each Effect Is Applied, and Why It Sounds Subtle

Written 2026-12-14 at the owner's request: exact code, exact parameters,
exact arithmetic. No DSP changes accompany this document — the NR code
below is the running code (tracking experiment reverted before deploy).
Line references are to this repository as of BF (current HEAD working tree).

## 1. The exact chain order (server)

`apps/audio-lab-server/src/main.rs:196-370` (`process_request`), in order:

```rust
if on("master", true) {
    // manual room-tone fill (only if state.roomTone set)          main.rs:204-213
    // noise reduction (subtract | wiener | rnnoise)                main.rs:214-257
    // pause gate (if gateOn)                                       main.rs:263-282
}
if on("clickOn", true)  { cleanup::declick_with_locations(...) }  main.rs:284-288
if on("humOn", true)    { cleanup::hum_notch(&mut buf, humHz, 5) } main.rs:289
// de_esser / saturator / compressor plugin specs built              main.rs:295-308
// low-cut + warmth/clarity/air tilt biquads + 10-band cascade       main.rs:315-331
// plugin chain in 8192-frame blocks                                 main.rs:332-335
// loudness: drive-iterated maximizer last + true-peak guard         main.rs:336-370
```

Note the gate sits **inside** the `nrOn` block (it only runs when Noise is on).

## 2. Noise reduction — exact code (`crates/audio-lab-core/src/cleanup.rs`)

Constants: `WIN = 2048`, `HOP = 512` (`cleanup.rs:14-15` region).
Profile (`cleanup.rs:65-82`): per-bin **median** magnitude over selected
frames (automatic = quietest 20% by window RMS, `select_profile_frames`).

Wiener gain (default mode), `cleanup.rs:106-115`:

```rust
let noise_pow = profile_mag[b] * profile_mag[b] * 1.443 * (1.0 + 1.5 * strength * hf_scale[b]);
let gamma = (mag * mag) / (noise_pow + 1e-12);
let xi = 0.98 * prev_gain[b] * prev_gain[b] * prev_gamma[b] + 0.02 * (gamma - 1.0).max(0.0);
(xi / (1.0 + xi)).clamp(floor, 1.0)   // floor = 1.0 - strength * 0.97
```

Subtract gain, `cleanup.rs:99-105`:

```rust
let sub = 2.6 * strength * hf_scale[b] * profile_mag[b];
((mag * mag - sub * sub).max((floor * mag) * (floor * mag))).sqrt() / mag
```

`hf_scale` (`cleanup.rs:92-97`): 1.0 ≤1 kHz → 2.2 ≥6 kHz (log ramp).
Reconstruction (`cleanup.rs:130-140`): `fft_in[b] *= gains[b]`, inverse
FFT, Hann-windowed overlap-add, divide by Σw² envelope per sample.

**Numeric trace (Wiener, strength 0.85, low frequency, hf=1):**
noise power multiplier = 1.443 × (1+1.5×0.85) = 3.28 (relative to P²).
- Noise-only bin, `mag = P` (median): γ = 1/3.28 = 0.30 → ξ ≈ 0.02·max(γ−1,0)+… ≈ 0 → **G = floor = 0.176 (−15.1 dB)** before smoothing; 3-bin smoothing against neighbours raises typical effective gain, which is why measured pause reduction lands ~4–5 dB, not 15 dB.
- Speech bin, `mag = 4P`: γ = 16/3.28 = 4.87 → steady-state decision-directed gain ≈ **0.76 (−2.4 dB)** on that bin.
- Loud vowel bin, `mag = 10P`: γ = 30.5 → G ≈ 0.97 (−0.3 dB).

So during speech the reducer moves most bins by roughly **0 to −2.5 dB** —
that is the mathematical reason it sounds like "almost nothing changed"
on a loud vocal: the gains are honest but small, by design of the floor
and the `(1+1.5S)` noise-power scaling at the default strength.

## 3. Every other effect — exact parameters in code

From `main.rs` (lines above), at UI defaults:

| Stage | Code | Exact parameters | Max audible change at defaults |
|---|---|---|---|
| Pause gate | `cleanup::pause_gate(buf, thr, 3.0, 42.0)`, thr = p15 floor + 6 dB clamped [−60,−12] (`main.rs:278-279`) | expansion ×3, cap 42 dB | Pauses only: up to −42 dB (measured −70.3 dB @21 s) |
| Declick | threshold `MAD×(44−28s)`, s=0.5 → ×30; local-RMS gate ×3 (`cleanup.rs:124-135`) | Large = ±24 samples, linear interpolation | Inaudible when correct (only removes spikes) |
| Hum notch | `hum_notch(buf, 50, 5)`: Q=30 notches at 50/100/…/250 Hz (`cleanup.rs`) | — | Near-zero unless pure hum present |
| De-esser | `main.rs:295`: freq 6000 Hz, range 12 dB, threshold −30 dB | dynamic shelf dip ≤12 dB, only while HF envelope > −30 dB | Only sibilant moments, a few dB |
| Low-cut | two cascaded HighPass 80 Hz Q0.707 (`main.rs:297`) | 24 dB/oct below 80 Hz | Rumble only; voice fundamentals ≥85 Hz mostly untouched |
| Warmth/Clarity/Air | shelves/peaks **only if ≠ 0** (`main.rs:298-300`); defaults all 0 | ±6 dB max when turned | **Zero at defaults** (skipped in code) |
| 10-band EQ | Peak cascade Q=1.41 (`main.rs:322-330`), Natural gains | max −1.5 dB (250 Hz), −0.5 dB (500 Hz), rest 0 | ≤1.5 dB in one band |
| Saturation | **off by default**; if on: drive = satAmt×0.18 dB (`main.rs:302`) | tanh waveshaper | Zero at defaults |
| Leveler (comp) | `main.rs:307`: thr −20, ratio 3, atk 10 ms, rel 150 ms, knee 6, makeup +3 dB | GR on peaks above −20 dBFS ≈ up to ~5 dB, +3 makeup | Crest squashed ~2 dB net perceived |
| Loudness | drive-iterated maximizer, ceiling −1 dB, target −14 LUFS (`main.rs:347-370`) | Final level normalised to target | **Undoes level differences**: processed output is re-gained to −14 LUFS, so A/B loudness ≈ equal by design |

## 4. Why the total effect feels "unnoticeable"

1. **Loudness normalization hides level changes.** Everything is finally
   gained to −14 LUFS (your file: −11.6 → −14.0). NR/EQ/comp changes are
   level-compensated, leaving only timbre/noise-floor differences.
2. **Default EQ is nearly flat** (Natural = −1.5 dB max) and
   Warmth/Clarity/Air/Saturation are literally skipped in code at 0/off.
3. **NR gains during speech are 0.76–1.0** (see trace above) — the
   audible win is concentrated in pauses, which the gate already handles.
4. **De-esser/compressor only act above thresholds** (−30 dB HF env;
   −20 dB peaks) — most of the signal passes untouched.
5. **Declick/hum repairs are local and short** — correct behaviour is
   near-inaudible; you hear them only by A/B at the marked tick.

## 5. Settings that make each effect obvious (no code change — UI only)

| To hear… | Set | Expected measurable change |
|---|---|---|
| NR working | Audition = **Residual** | You hear exactly what was removed (hiss burst in pauses) |
| NR stronger | Strength 100 + manual profile from a loud noise gap | Gap reduction ↑ (corpus: wiener-manual best everywhere) |
| EQ tone | Warmth +6 / Air −6 | Shelf ±6 dB audible immediately |
| Saturation | Sat LED on, Drive 80 | tanh harmonics obvious |
| Dynamics | Leveler is fixed-preset; use Loudness −16 vs −14 | 2 dB level + more limiting |
| Whole chain | Effects button OFF/ON (B) | The true A/B — level-matched |

## 6. Honest ceiling

At default settings the chain is intentionally conservative (reference
defaults). The measured gaps vs the reference file on your MP3 are:
pauses −70.3 vs −72.3 dB ✓, speech core bands ±0.5 dB ✓, HF hiss during
loud speech −50.0 vs −64.2 dB share ✗ (classical-estimator ceiling;
see `docs/RNNOISE_EVALUATION.md`). No parameter within the current
design closes that last gap — it needs a stronger learned model
decision, which is yours to make, not a hidden change.
