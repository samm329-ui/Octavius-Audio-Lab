# Phase 2D — Hum Ringing and Post-NR Chain Correctness

Date: 2026-12-14. Scope: hum-notch ringing defect D3 from
`docs/CRITICAL_NR_AUDIT_REPORT.md`. Frozen baseline preserved: Wiener and
Subtract equations, noise-profile estimator, RNNoise wrapper/state/framing,
NR strength mapping and suppression floor are **unchanged**; production
default remains Wiener (RNNoise selectable, non-default). No RNNoise
performance work (§6 of the directive) was done.

## Decision (adopted, measured)

**Candidate C adopted: hum removal with Q=15 notches moved BEFORE noise
reduction** (chain now: manual fill → hum → NR → pause gate → declick →
remaining chain). Evidence below: candidate A (old order) measured quiet
window −58.7 dBFS after RNNoise+hum; candidate C full chain measures
−93.5 dBFS (Wiener default) / −95.8 dBFS (RNNoise) on the same window,
with loud-speech band shares unchanged (≤0.3 dB core-band difference vs
candidate B) and hum attenuation ≥32 dB at 50 Hz / ≥43 dB at 60 Hz
(probe, steady-state). Candidate B (Q=30 before NR) was also measured and
is a strictly-better-than-A fallback; C beats B on every tail metric at a
small, measured speech-waveform cost (isolated hum stage: error −13.3 dB
rel. at f0=85 Hz vs −19.3 dB for Q=30; in-chain B-vs-C output difference
only −24 dB relative to loud-window level). Q=8 was evaluated and
**rejected** (isolated speech error −7.9 dB rel. at f0=85 Hz — too invasive
for tail gains the downstream gate already provides).

## 1. Root cause (source-level)

`cleanup::hum_notch` (`crates/audio-lab-core/src/cleanup.rs`) cascades
five RBJ notch biquads at 50/60 Hz ×1…×5, previously Q=30
(`Coeffs::design(FilterType::Notch, f, 30.0, 0.0, sr)`,
`crates/soundcraft-dsp/src/biquad.rs:47-60`:
`b=(1,−2cosω₀,1)`, `a=(1+α,−2cosω₀,1−α)`, `α=sinω₀/(2Q)`), TDF-II with
zero-initialized state (`biquad.rs:148-166`). The biquad implementation
and state lifecycle are **correct** (fresh state per channel/harmonic
pass, continuous within each pass, no per-sample/block resets) — there is
no coding bug. The defect is physics + placement:

- Pole radius → ringing decay time-constant **τ ≈ Q/(π·f₀)**. At Q=30,
  50 Hz: τ≈0.19 s (visible tail ~1 s; measured probe §3). The 50 Hz
  section dominates; 250 Hz section τ≈0.038 s.
- The stage sat **after** NR → gate → declick, so its ringing tail was
  generated after all cleanup had already happened, refilling pauses
  (measured: RNNoise-cleaned quiet window −77.5 dBFS → −58.7 dBFS after
  hum; early-window −51.9 vs late −90.1 dBFS decay signature).

## 2. Reproduction (loud → silence decay envelope)

Probe fixture (unit test `hum_ring_probe`, prints per-Q):
0.5·sin100 + 0.25·sin200 + 0.15·sin300 for 1 s → digital silence, 48 kHz,
hum cascade 50 Hz ×5. Tail RMS (dBFS) after transition:

| Q | 0–100 ms | 100–300 ms | 300–600 ms | 600–1000 ms |
|---|---|---|---|---|
| 30 (old) | −12.3 | −24.4 | −44.2 | −70.4 |
| 15 (adopted) | −14.9 | **−36.4** | **−68.5** | −97.6 |
| 8 | −17.7 | −52.7 | −90.2 | −142.5 |

Transient fixture (20 ms noise burst): Q=30 tail 100–300 ms post-burst
region −36.7 dBFS vs Q=15 −75.0 dBFS (probe windows measured 1 s after
burst start; absolute levels differ by fixture timing, ordering consistent).

## 3. Full-chain measurements (§5 protocol, owner's MP3, same source)

Runner: `tests/audit/phase2d_measure.py`; WAVs+metrics in
`tests/audit/out-phase2d-B/` (Q30-before-NR) and `out-phase2d-C/`
(Q15-before-NR). Quiet window = 21.0–21.5 s (early = first 100 ms,
late = last 100 ms). Gate/loudness contributions kept separate by
config; loudness only in `full-*` rows.

| Config | A: old order (Q30 after NR) | B: Q30 before NR | C: Q15 before NR (adopted) |
|---|---|---|---|
| RNNoise only | −77.5 | −77.5 | −77.5 |
| RNNoise + hum (no gate) | −58.7 (early −51.9) | −67.5 (early −60.5) | **−70.4 (early −63.4)** |
| Hum + RNNoise + gate | n/a (was in full) | −92.2 | **−95.6** |
| Hum + Wiener + gate | n/a | −93.9 | **−95.9** |
| Full chain, Wiener default | −70.9 (LUFS −14.03, TP −0.98) | −92.3 (LUFS −14.07, TP −0.96) | **−93.5 (LUFS −14.00, TP −0.99)** |
| Full chain, RNNoise | −58.8 (LUFS −14.07, TP −0.97) | −92.2 (LUFS −14.07, TP −0.96) | **−95.8 (LUFS −14.07, TP −0.97)** |

Speech integrity: loud-window (20.0 s) RMS identical across A/B/C
isolated configs (−9.3 dBFS RNNoise, −9.1/−9.2 Wiener); full-chain loud
band shares B vs C differ ≤0.3 dB in 120–400/400–1k/1–3k bands (largest
diff 1.2 dB in the 20–120 share, which contains the notch region itself);
direct sample difference B-vs-C in loud window = −24.5 dB rel. (Wiener
full) / −23.2 dB (RNNoise full). C channel balance −0.001 dB, DC ≈1e-5.
Original reference row: overall −14.9 dBFS, quiet −53.9, loud bands
−31.4/−9.1/−0.7/−15.6/−29.7/−46.4/−57.1 (20–120…12k+).

Why C's advantage over B is smaller in-chain (gate dominates) than
standalone (~12 dB @100–300 ms): with hum before NR+gate, both tails are
largely cleaned downstream; C's remaining wins are (a) gate-off hum
configurations, (b) early-window tail inside the gate's 80 ms closing
lag, (c) wider stopband tolerance to hum frequency drift (§6).

## 4. Hum attenuation & speech integrity (probe, Q=15 adopted)

- Steady hum (harmonics 1–5, amps 0.2/h, second-half RMS): **50 Hz:
  32.2 dB; 60 Hz: 43.2 dB** (Q=30: 34.4/35.1 dB — its second-half window
  still contains startup-transient ringing, masking its deeper steady
  zero; exact-centre attenuation is Q-independent in steady state ≥1 s).
- Clean speech preservation (harmonic stacks, no hum): f0=120 Hz level
  −0.20 dB, waveform error −17.2 dB rel.; f0=85 Hz level −0.36 dB, error
  −13.3 dB rel. (Q=30: −23.3/−19.3 dB error; Q=8: −11.7/−7.9 dB — rejected).
- Continuous noise through hum stage: RMS ratio in [0.7, 1.05] asserted;
  no DC, finite (regression test).

## 5. Regression tests (all passing)

In `crates/audio-lab-core/src/cleanup.rs` (12 core tests total, incl.
pre-existing legacy `hum_notch` Q=30 API test):

- `hum_candidate_attenuates_50_60_harmonics_all_sample_rates` —
  44.1/48/96 kHz × 50/60 Hz, ≥25 dB each, finite.
- `hum_candidate_tail_decays_after_loud_speech_and_transient` —
  Q15 tails ≤−30 dBFS @100–300 ms and ≤−55 @300–600 ms after loud→silence
  (measured −36.4/−68.5); no tail discontinuities (max sample delta
  <0.002 in tail); 20 ms transient tail ≤−60 dBFS @280–580 ms post-burst.
- `hum_candidate_preserves_speech_stereo_and_adds_no_dc` — f0=85/120:
  level within (−1.5, +0.5) dB, error ≤−10 dB rel., identical stereo
  channels stay bit-identical, |DC| <1e-3; continuous-noise ratio/DC checks.
- `hum_ring_probe` — characterization data for Q∈{30,15,8,5,3} printed
  (no assertions) backing §2/§4 tables.

`cargo test -p octavius-audio-lab-core -p rnnoise`: **12 + 7 passed.**

## 6. Additional finding: Wiener cannot clean tonal ringing

A unit fixture (loud stack+hiss → silence tail) through
hum→Wiener→gate measured tail −37.8 dBFS vs hum-only −36.4 dBFS: the
ringing tones sit ~20 dB above the hiss profile in their bins, so Wiener
passes them at gain ≈1 (same ceiling as speech-masked noise), and the
gate's 80 ms closing lag leaves early-tail energy. This does **not**
contradict the server measurement (hum+Wiener+gate quiet −95.9 dBFS on
the owner's MP3): there the preceding phrase ends softer/earlier, the
auto gate threshold is far below the tail, and RNNoise (used in the
RNNoise rows) suppresses non-speech tones directly. Documented as a
limitation of static-profile Wiener, not changed under the freeze.

## 7. Files changed

- `crates/audio-lab-core/src/cleanup.rs` — `hum_notch_q` (Q-parameterized;
  legacy `hum_notch` preserved at Q=30), Phase-2D regression tests + probe.
  No Wiener/Subtract/profile/floor/smoothing code touched.
- `apps/audio-lab-server/src/main.rs` — hum stage moved before NR and set
  to Q=15 (`hum_notch_q(..., 15.0)`); hum toggle semantics unchanged
  (independent of NR on/off). No other server change.
- `tests/audit/phase2d_measure.py`, `phase2d_compare.py`,
  `out-phase2d-B/`, `out-phase2d-C/` — measurement artifacts.
- This report; `docs/CRITICAL_NR_AUDIT_REPORT.md` D3 marked resolved.

Server rebuilt and restarted with candidate C (health + web verified).
Wiener remains the production default; RNNoise remains selectable.

## 8. Unresolved limitations

- **Hum-only mode still rings**: with NR/gate off, Q15 tail is
  −36.4 dBFS @100–300 ms standalone (vs −24.4 at Q30). Any causal IIR
  notch rings; eliminating it needs a different technique (e.g.
  forward-backward zero-phase filtering — trades post-ringing for
  pre-ringing — or FIR/subtractive hum modelling), out of the A/B/C
  scope of this phase and not evaluated.
- **Startup transient**: zero-state filters ring at file start if the
  opening is loud at notch frequencies (same physics, both placements).
- **Hum frequency drift**: real mains hum drifts ±0.2–0.5 Hz; Q15's wider
  stopband (3.3 Hz @50 Hz) tolerates this better than Q30 (1.7 Hz) —
  directionally favourable, not directly measured with a drifting hum
  fixture.
- **Perceptual validation pending**: Q15 vs Q30 speech coloration near
  100/150/200 Hz harmonics is measured numerically only (error −13.3 dB
  rel. @f0=85 isolated, −24 dB rel. in-chain B-vs-C); human listening of
  the full candidate chain is still required before any default change.
- **RNNoise performance** untouched per directive §6 (7–16 s per 26.7 s
  stereo remains; profile separately).

## Addendum (post-Phase-2E listening) — declick moved before hum/NR/gate

Owner listening of the Candidate C RNNoise full chain reported crackle
plus wind-like swell at phrase ends. Stage isolation
(`tests/audit/crackle_isolate.py`, `listening-phase2e/crackle-isolation/`)
showed only the full chain crackled: removing **either** the pause gate
or the declicker eliminated it — an interaction defect. The declicker's
MAD detector, designed for raw audio, was false-repairing gate-chopped
residual edges after NR+gate (256 repairs in RNNoise mode, 163 Wiener).

Fix (server ordering only, no DSP parameter changes):
**declick → hum (Q15) → NR → gate → remaining chain.** Measured
(`tests/audit/crackle_fix_check.py`,
`listening-phase2e/crackle-fix/`): repairs 256→**73** (RNNoise) and
163→**73** (Wiener) — both modes now find the same 73 source clicks;
loud bands unchanged (≤0.1 dB), quiet window −95.6 dBFS preserved.
Owner listened to the declick-first speech/transition excerpts and
confirmed: crackle resolved. True-peak exported remains −0.952 dBTP
(RNNoise) — the pre-existing guard miss from Phase 2E, unchanged.

## 9. Reproduction

```bash
cargo test --offline -p octavius-audio-lab-core -p rnnoise
python tests/audit/phase2d_measure.py tests/audit/out-phase2d-C   # server on :8787
python tests/audit/phase2d_compare.py                            # B vs C diffs
```
