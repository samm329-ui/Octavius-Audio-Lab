# Critical Noise-Reduction Correctness Audit — Root-Cause Report

Date: 2026-12-14. Directive: correctness investigation, **baseline frozen**
(Rule 1). No Wiener/Subtract equation, profile estimator, floor, smoothing,
preset or production default was changed in this audit. The only DSP
correction applied is the **confirmed** RNNoise wrapper defect (D1/D2
below), plus diagnostics-only instrumentation that provably does not alter
output samples. Human listening evaluation was **not** performed and nothing
here should be read as perceptual validation.

## Verdict in one paragraph

The prior RNNoise evaluation is **invalid**: our wrapper fed normalized
floats (−1…1) to a C API that expects signed-16-bit-scale floats
(−32768…32767), so the neural model was bypassed on essentially every frame
(D1, confirmed, fixed). It also emitted a one-frame (480-sample) delay the
official demo discards (D2, confirmed, fixed). After the fix, on the owner's
recording RNNoise reduces the quiet window by **23.6 dB** (Wiener: 4.6 dB)
while preserving speech level (−11.7 vs −11.6 dBFS p90). The Wiener
reducer's weakness is **not** a formula/scaling bug — its mathematics audit
clean (Section 4) — it is the inherent ceiling of a static-profile
single-channel Wiener gain: energy-weighted gain during speech is
**−0.16 dB** (Section 5). The impressive full-chain pause numbers were
mostly the separate pause gate, as suspected. A third confirmed defect
(D3) was found in the full chain: the Q=30 hum-notch cascade rings after
loud passages and refills RNNoise-cleaned pauses.

---

## 1. Confirmed defects

### D1 — RNNoise input amplitude scale wrong (CRITICAL, FIXED)

- **Official contract:** `Assests/rnnoise-src/examples/rnnoise_demo.c:53-58`
  reads `short tmp[480]`, then `x[i] = tmp[i]` (the integer PCM value as
  float, e.g. −32768…32767, **no normalization**), calls
  `rnnoise_process_frame(st, x, x)`, converts back to `short`.
- **Our old wrapper** (`crates/rnnoise/src/lib.rs`, pre-fix `process_frame`):
  passed decoder-normalized floats (−1…1) directly to the same C function.
- **Mechanism:** `denoise.c:389` — `if (!TRAINING && E < 0.04)` with
  `E` = sum of per-band energies `Ex[]` (lines 382-388). Band energies are
  quadratic in amplitude; at normalized scale they are ~(32768)² ≈ 1.1e9×
  smaller than at int16 scale, so `E < 0.04` held on (nearly) every frame:
  features were zeroed, `compute_rnn` never ran, and output was a
  one-frame-delayed high-passed pass-through. The earlier "RNNoise barely
  suppresses anything / reshapes spectrum" conclusion was measuring this
  bypass path, not RNNoise.
- **Reproduction (before fix, `cargo test -p rnnoise`):**
  `loud_speech_like_input_engages_model` FAILED — 0 of 300 frames with
  VAD > 0.1; `noise_only_is_suppressed` FAILED — white noise RMS
  0.011549 → 0.011573 (no suppression); first frame RMS exactly 0 (D2).
- **Fix (wrapper only, `crates/rnnoise/src/lib.rs:62-102`):** normalized
  input ×32768 before the C call, ÷32768 after; non-finite → 0, clamp
  ±4.0 FS (safety bound only; legitimate >1.0 float peaks pass unclipped).
  Public API is now explicitly normalized-in/normalized-out, documenting
  the int16-scale C contract (module docs lines 12-19).
- **After fix (same tests pass):** VAD engages (20 frames > 0.1 on the
  harmonic fixture); white noise 0.011549 → 0.000051 (−47 dB) at level
  0.02 and 0.000577 → 0.000007 at level 0.001; silence stays exact
  silence; near-full-scale output finite/bounded (peak 0.043 on a 0.99
  sine — see pure-tone note in Section 3); no DC (test assert < 1e-3).
- **Reference equivalence:** `crates/rnnoise/src/denoise.c` is
  byte-identical to upstream (SHA-256 `39060AF2…B8C` both), and the wrapper
  now performs the demo's exact conversion. Remaining differences vs the
  demo file path: input is decoder float rather than int16-quantized
  (< 1 LSB), and we flush one extra frame at EOF instead of dropping the
  final frame's processed output as the demo does.

### D2 — RNNoise one-frame delay not compensated (CONFIRMED, FIXED)

`rnnoise_process_frame` synthesizes the **previous** frame's spectrum
(`denoise.c:478-496`, `delayed_X`); the demo discards the first output
frame (`rnnoise_demo.c:59`). Our old `denoise_mono` kept it, emitting an
all-zero first frame (verified: RMS exactly 0.0) and shifting all audio
480 samples late, losing the final frame. Fix
(`lib.rs:85-102`): process padded input + one zero flush frame, drop the
first output frame, trim to original length. Output duration and alignment
now match input.

### D3 — Hum-notch ringing refills cleaned pauses in the full chain (CONFIRMED — RESOLVED in Phase 2D, see `docs/PHASE2D_HUM_RINGING_REPORT.md`: hum moved before NR at Q=15; full-chain quiet −70.9/−58.8 → −93.5/−95.8 dBFS)

Stage-isolated measurements on the owner's MP3 with fixed RNNoise
(quiet window @21.0 s): isolated −77.5 dB; +gate −98.1; +loudness −76.9;
+compressor −79.0; +declick −77.5 (218 repairs, no change); **+hum only
−58.7**. Decay signature confirms ringing, not added noise: first
100 ms of the window −51.9 dB vs last 100 ms −90.1 dB (Wiener+hum shows
the same early-window raise: −59.1 → −52.9 dB, tail unchanged). Cause:
`cleanup::hum_notch` (`crates/audio-lab-core/src/cleanup.rs:482-487`) —
five cascaded Q=30 notches (50–250 Hz) whose tails ring after preceding
loud passages, and the notch stage sits **after** NR+gate in the chain
(`apps/audio-lab-server/src/main.rs:289`). Not fixed here: reordering or
Q changes are design decisions outside the frozen NR baseline. Recommended
separate fix: run hum before NR/gate (or reduce Q / add ringing fade) and
re-measure.

---

## 2. RNNoise state & framing audit (Rules 2–3)

| Check | Result |
|---|---|
| Frame size | 480 @ 48 kHz — `rnnoise_get_frame_size()`, unit-tested (`frame_size_is_480`) |
| Input scale | D1 (was wrong, fixed; tests cover sine, speech-like, silence, low-level noise 0.001, near-full-scale 0.99) |
| State per channel | One `RnNoise::new()` per channel per file — server `main.rs:245-248`, eval `apps/rnnoise-eval/src/main.rs`. **Not** recreated per frame; persists across all frames inside `denoise_mono` |
| Stereo | Independent state per channel (official API is mono). Identical channels stay identical; decorrelated stereo may image-shift — documented limitation, unchanged |
| Sample rate | Server resamples non-48 kHz → 48 kHz → back (`main.rs:241-252`). Owner's file is native 48 kHz (`resampled=false`) |
| Delay/alignment | D2 (fixed): first frame no longer zero (before: exactly 0.0; after: processed first frame, warm-up attenuated like the demo's first written frame) |
| Tail | Zero-pad partial frame + 1 flush frame; output trimmed to input length; frame-boundary continuity follows the C overlap synthesis (no wrapper-introduced discontinuity; first-frame test + sine/silence tests) |
| Clipping/finite/DC | Conversion clamps ±4 FS, non-finite → 0; tests assert finite, bounded peak, |DC| < 1e-3 |

**Pure-tone caveat (not a defect):** after the fix a steady 1 kHz / 0.99
sine is suppressed to ~1e-3…1e-5 RMS ratio. RNNoise is a *speech* model;
steady non-speech tones are exactly what it removes. Sine-stack synthetic
"speech" is therefore an **invalid proxy for RNNoise speech preservation**
(it measures tone rejection). Real-speech preservation is evidenced on the
owner's recording below. The unit tests encode this honestly (finite/
bounded/no-DC assertions, no sine-amplitude assertion).

---

## 3. Wiener mathematics audit (Rule 4) — no formula defect found

All in `crates/audio-lab-core/src/cleanup.rs`, `noise_reduce_mode`:

| Variable | Code | Verdict |
|---|---|---|
| STFT magnitude `mag` | `fft_in[b].norm()` (:272ff), Hann 2048, hop 512 (:11-12) | Same window/FFT scale for profile and signal → all ratios scale-free. No RNNoise-style scaling bug possible here |
| Profile magnitude `profile_mag[b]` | Per-bin **median** of |X| over selected frames (:229) | Median is a magnitude statistic; correct for Rayleigh-distributed noise magnitudes |
| Noise power | `profile_mag² × 1.443 × (1 + 1.5·S·hf_scale)` (:297) | **Amplitude→power is correct**: for complex-Gaussian bins E|X|² = median²/ln 2 = 1.4427·median². The `(1+1.5·S·hf)` factor is a deliberate over-estimation bias (2.28× at S=0.85, LF; 5.5× total at HF) — a tuning choice, frozen, not an error. Empirically validated: §5 stationary-hiss profile error ±0.7 dB in every band |
| A-posteriori SNR `gamma` | `mag² / noise_pow` (:298) | Standard |
| A-priori SNR `xi` | `0.98·G_prev²·gamma_prev + 0.02·max(gamma−1,0)` (:300) | Textbook decision-directed (Ephraim–Malah), α=0.98 standard |
| Gain | `(xi/(1+xi)).clamp(floor,1)`, floor `1−0.97·S` = 0.176 (−15.1 dB) at S=0.85 (:260, :301) | Standard Wiener gain |
| Smoothing | 3-bin frequency average; Subtract adds temporal 0.25/0.75 (:312-313); Wiener relies on the ξ recursion | As designed; unchanged |

**Why it nevertheless barely touches speech (mechanism, not bug):** with
the inflated noise estimate (3.28×median² at LF, S=0.85), a bin where
speech magnitude is 10× the noise median has γ≈30 → gain ≈0.97 (−0.3 dB);
at 4× median, gain ≈0.76 (−2.4 dB). Noise *inside* speech-dominated bins
is indistinguishable from speech to any static-profile gain rule — that is
the algorithm's ceiling. The owner's complaint ("no trace of anything"
during speech) and the reference file's HF-under-speech suppression are
both explained by this, plus the gate doing the pause work.

Minor deviations noted (suspected, negligible, **not** changed):
S-a) ξ recursion uses frequency-smoothed `prev_gain` but unsmoothed
`prev_gamma`; S-b) first-frame transient (`prev_gamma=0` ⇒ first frame
gain ≈ clamp(0.02·max(γ−1,0)/(1+…)) — up to ~−9 dB on loud bins for the
first ~10 ms only).

---

## 4. Suppression diagnostics (Rule 5) — actual applied gains

Instrumentation added to `cleanup.rs` (`NrDiagnostics`,
`noise_reduce_wiener_diag`/`noise_reduce_diag`): post-smoothing applied
gains, 0.25 dB histogram; unit test proves output samples are **bit-identical**
with and without collection. Frame classes: speech-active = mono RMS >
2× median profile-frame RMS; noise-only < 1.25×.

**Owner's MP3, Wiener S=0.85 (isolated):** mean −7.14 dB, median −4.6 dB;
bins attenuated ≥3 dB: 56.8%, ≥6: 46.5%, ≥10: 39.5%, ≥15: 32.4%.
Speech frames: mean −6.22 dB, median −3.4 dB, **energy-weighted mean
−0.16 dB**. Noise-only frames: mean −13.9 dB (≈floor), median −15.1 dB,
energy-weighted −4.6 dB. Per-band noise-frame mean gains ≈ −13.5…−14.7 dB
(all bands). Subtract is similar (speech weighted −0.14 dB).

Reading: unweighted speech-bin attenuation is mostly *empty* bins hitting
the floor (inaudible); the bins carrying speech energy are essentially
untouched (−0.16 dB weighted). This is the quantitative form of the
owner's complaint.

**Synthetic stationary hiss (valid calibration case):** Wiener weighted
speech gain −0.28 dB, weighted noise gain −15.1 dB (floor), 99% of bins
≥15 dB attenuated; **profile vs actual gap band power error −0.7…+0.5 dB**
in all 7 bands → median→power calibration confirmed correct.

**Real-file profile representativeness (suspected limitation):** the
static profile (median over quietest-20% frames, 500 frames spread over
the whole file) vs the anomalous −53.9 dBFS window @21.0 s overestimates
LF power by +13…+29 dB — but that window is a near-dropout (next quietest
0.5 s window is −24.1 dB), not representative ambient noise. Vs normal
quiet windows it *under*estimates by up to −24 dB in speech bands, but
those windows contain quiet singing/breath, so this file alone cannot
separate "profile error" from "signal in the reference window". The
synthetic stationary test is the valid calibration evidence and it passes.

---

## 5. Isolated processors (Rule 6) — owner's MP3, S=0.85, no normalization

Outputs in `apps/rnnoise-eval/out-real-fixed2/` (A orig, B wiener,
C rnnoise, D subtract + residuals for B/C/D). Gate/EQ/comp/saturation/
loudness/declick/hum all OFF for A–D.

| | Original | Wiener | Subtract | RNNoise (broken, old) | RNNoise (fixed) |
|---|---|---|---|---|---|
| Overall RMS dBFS | −14.9 | −15.0 | −15.0 | −15.7 | −15.8 |
| Peak dBFS | +0.8 | +0.7 | +0.8 | −0.3 | +0.9 |
| Speech p90 dBFS | −11.6 | −11.7 | −11.7 | −13.5 | **−11.7** |
| Quiet @21.0 s dBFS | −53.9 | −58.5 | −58.4 | −53.8 | **−77.5** |
| Quiet reduction | — | 4.6 dB | 4.5 dB | 0.1 dB | **23.6 dB** |
| Diff-to-orig RMS | — | −48.2 | −50.0 | −12.7 | −12.4 |
| Loud-window (20 s) band shares 120–400 / 400–1k / 1–3k / 7–12k | −9.1 / −0.7 / −15.6 / −46.4 | −9.3 / −0.7 / −15.8 / −50.3 | −9.2 / −0.7 / −15.8 / −50.0 | −5.2 / −1.9 / −13.6 / −43.1 | −8.4 / −0.8 / −15.2 / **−50.3** |

Residual speech leakage proxy (loud-window residual RMS): Wiener
−45.8 dBFS, Subtract −47.5, fixed RNNoise −5.9 — **not comparable across
classes** (phase-preserving gains vs per-band resynthesis); band shares
above are the fairer evidence and show fixed RNNoise now preserving the
loud-speech spectrum comparably to Wiener while outperforming it in
pauses by ~19 dB. It still does not match the reference's 7–12 kHz
suppression *under loud speech* (−50.3 vs −64.2 dB share) — remaining gap.

**E — Full chain** (server defaults, loudness −14): Wiener quiet −70.9 dB
(LUFS −14.03, TPexp −0.98, clicks 151); Subtract −70.6; fixed-RNNoise
**−58.8** (LUFS −14.07, TPexp −0.97, clicks 236) — degraded solely by D3
(hum ringing); RNNoise+gate without hum would measure −98.1 dB at that
window. Full-chain numbers must not be used to rank noise reducers (D3 +
gate + loudness confound them), exactly as the audit directive states.

## 6. Controlled signals (Rule 7) — isolated server calls, gate OFF

Matched clean/noisy synthetic pairs (speech = harmonic-burst proxy;
traffic/wind/fan/hiss as generated in `tests/corpus/measure_nr.py`
methodology; isolated runner at `tests/audit/audit_corpus.py`).

| Case | Subtract gap red. | Wiener gap red. | RNNoise gap red. | Wiener speech SNR | Clean-case SNR |
|---|---|---|---|---|---|
| hiss | 4.6 dB | 4.6 dB | 50.6 dB | 24.8 dB | Subtract 67.5 dB |
| fan | 4.1 | 4.9 | 44.5 | 10.4 | Wiener 80.3 dB |
| changing | 3.8 | 4.4 | 54.1 | 22.7 | (transparent) |
| wind | 1.9 | 3.8 | 50.4 | 16.9 | |

Isolated (gate-off) Wiener/Subtract gap reduction is only **2–5 dB** —
the previously reported ~20 dB corpus gaps included the pause gate.
RNNoise speech-SNR figures against the sine-stack proxy (−1 dB, speech
RMS −7…−23 dB) are **invalid as speech-preservation evidence** (Section 2
pure-tone caveat); its noise-only gap figures are valid directionally.
Real-recording corpus beyond the owner's MP3 + these proxies is still
missing (background conversations / real traffic with matched references
not available). Processing time (this machine): fixed RNNoise ≈7–16 s per
26.7 s stereo file in eval (≈3–8× realtime, load-dependent) vs Wiener
≈0.25 s plain (0.6 s with diagnostics). Peak memory not re-measured in
this audit (prior eval process ≈76 MiB). **Listening: not done.**

---

## 7. Suspected defects / limitations (not confirmed, not changed)

- **S1 — Mono profile applied per channel** (`cleanup.rs` mono mix for
  profile, per-channel gains): for *decorrelated* stereo noise the mono
  magnitude underestimates per-channel noise power (~2× for equal-power
  uncorrelated channels), biasing γ up and suppression down. Owner's file
  is dual-mono (corr ≈ 1.0), unaffected. By construction from code; needs
  a decorrelated-stereo test to quantify. Fix belongs to the frozen
  profile estimator — separate decision.
- **S2 — Static profile vs non-stationary noise:** one median spectrum
  for the whole file; changing traffic/wind level shifts are mis-estimated
  in loud/quiet stretches (synthetic "changing" still works because the
  median tracks the mid-level). Inherent to the design.
- **S3 — Quietest-20% contamination:** if a file has <20% noise-only
  frames, quiet speech enters the profile (median mitigates, not eliminates).
- **S4 — ξ-recursion smoothing asymmetry + first-frame transient** (§3).
- **S5 — RNNoise stereo image:** independent per-channel states can shift
  decorrelated stereo balance; dual-mono material unaffected.
- **S6 — HF-under-speech ceiling remains** even for fixed RNNoise on this
  file (−50.3 vs reference −64.2 dB share @7–12 kHz, loud window).

## 8. Before / after (confirmed corrections only)

| Measurement | Before | After |
|---|---|---|
| RNNoise VAD-engaged frames (speech-like fixture) | 0 / 300 | 20 / 300 > 0.1 (rest ≤0.1; fixture is tones, not speech) |
| White-noise suppression (unit, level 0.02) | 0.011549 → 0.011573 (0 dB) | 0.011549 → 0.000051 (−47 dB) |
| First output frame | exactly 0.0 | processed, non-zero |
| Owner MP3 quiet @21 s (isolated) | −53.8 dBFS (0.1 dB red.) | −77.5 dBFS (23.6 dB red.) |
| Owner MP3 speech p90 (isolated) | −13.5 dBFS (distorted) | −11.7 dBFS (orig −11.6) |
| RNNoise eval time, 26.7 s stereo | 0.45–0.76 s (bypass) | ≈7–16 s (model actually running) |
| Wiener/Subt. output samples | baseline | **bit-identical** (diag test) |

## 9. Unchanged baseline components (Rule 1 compliance)

Wiener equation, Subtract equation, profile estimator (median +
quietest-20%/manual selection), suppression floor, frequency smoothing,
temporal smoothing, `hf_scale`, all presets and UI defaults (default
remains Wiener; RNNoise remains non-default selectable), pause gate,
declick, EQ/dynamics/loudness chain in `apps/audio-lab-server/src/main.rs`
(server source untouched this audit; binary rebuilt only to carry the
wrapper fix, and restarted — health verified, web 5173 + API 8787).

## 10. Files changed in this audit

- `crates/rnnoise/src/lib.rs` — D1+D2 fix (process_frame scaling,
  denoise_mono delay compensation), contract docs, 7 unit tests.
- `crates/audio-lab-core/src/cleanup.rs` — diagnostics only
  (`NrDiagnostics`, collectors, `*_diag` entry points, classification,
  energy-weighted gains, 1 test). No gain/profile/floor/smoothing change.
- `apps/rnnoise-eval/src/main.rs` — Subtract-only output + residuals,
  diagnostics JSON in metrics.
- `apps/rnnoise-eval/out-real-fixed2/`, `out-synth-fixed2/` — isolated
  A–D outputs + residuals (the earlier `out-real/` RNNoise files are
  superseded/broken-path artifacts).
- `docs/RNNOISE_EVALUATION.md` — superseded banner (its RNNoise
  measurements predate D1 fix).
- Server binary rebuilt/restarted with the fixed wrapper.

## 11. Reproduction

```bash
cargo test --offline -p rnnoise -p octavius-audio-lab-core
cargo run --offline -p octavius-rnnoise-eval -- "<owner MP3>" apps/rnnoise-eval/out-real-fixed2
cargo run --offline -p octavius-rnnoise-eval -- --synthetic apps/rnnoise-eval/out-synth-fixed2
# measurements: tests/audit/audit_measure2.py, profile_check.py,
# profile_synth.py, audit_corpus.py, audit_stages*.py, audit_fullchain.py
```

## 12. Outstanding (explicitly not claimed)

1. **Human listening** of fixed RNNoise vs Wiener (same file, level-matched)
   — required before any default decision. Metrics say fixed RNNoise
   suppresses pauses 19 dB more than Wiener and preserves loud-speech
   level/bands; artifacts (musical noise, speech damage) are inaudible to
   metrics and unmeasured here.
2. D3 hum-ringing fix (separate change + re-measure full chain).
3. S1 decorrelated-stereo quantification if stereo material matters.
4. Real-recording corpus with matched references (traffic, conversations,
   wind) replacing sine proxies.
5. Performance pass on RNNoise (Priority 4, after listening verdict);
   production default deliberately **unchanged** by this audit.
