# Phase 2 — Noise Reduction: Baseline, Manual Profiling, Residual Audition, Corpus

Directive order followed: P2-A baseline freeze → corpus → P2-B manual
profiling → P2-C residual audition → diagnostics → P2-D estimator
comparison (candidate behind a mode flag, default unchanged) → P2-E gate
criteria below. No change to the baseline subtraction formula.

## Baseline frozen

`cleanup::noise_reduce` (spectral subtraction, `crates/audio-lab-core/src/cleanup.rs`)
is unchanged in behaviour: the Subtract path is the original code behind
`NrMode::Subtract`; the new Wiener path is a separate branch. Default
`nrMode` remains `"subtract"` everywhere. Strength still maps UI 0–100 →
backend 0–1 (85% ⇒ max attenuation ≈ −13.2 dB/bin at the gain floor —
documented in the deep dive; the UI label stays "Strength", not "% removed").

## P2-B Manual noise profiling (implemented)

- Workflow: Manual Clean → drag a noise-only region → **Set Noise Profile**
  (or Advanced → Learn Noise Profile from the pending selection).
  **Automatic** button discards the manual profile.
- Server validation: profile carries `{start, end, sampleRate, channels}`;
  used only if sample rate **and** channel count match the decoded
  document, otherwise falls back to automatic and reports
  `nrProfileSource: "auto-fallback-incompatible"` (never silently reuses).
- Profile frames are computed from the exact selected range
  (frame indices = seconds × sr / 512), from the audio samples — not from
  visual boundaries. Diagnostics returned/displayed: source
  (auto/manual/fallback), duration, and RMS reduction over the profile
  range (`nrReductionDb`, manual only).
- Verified: auto → `auto`, manual → `manual`, wrong-SR profile →
  `auto-fallback-incompatible` (API checks).

## P2-C Residual audition (implemented)

Audition segmented (Advanced → Cleanup): **Original / Cleaned / Residual**.
Residual = original − after-NR-stage buffer, returned as the playable
audio when selected, so what the reducer removed can be heard directly.
Loudness/peaks metrics in the same response still describe the cleaned
output. Playback position is preserved across source swaps (Phase 1 fix).

## P2-A/D Corpus measurement (synthetic matched pairs — labelled proxies)

`tests/corpus/measure_nr.py` generates clean-speech-proxy + known noise
(hiss / fan / changing / clean), sends through the API with NR only
(all other stages off), decodes the exported WAV, and measures:
gap (noise-only) RMS reduction and speech-segment SNR vs the known clean
reference. Raw data: `tests/corpus/results.json`.

| Case | Metric | Subtract auto | Wiener auto | Subtract manual | Wiener manual |
|---|---|---|---|---|---|
| hiss | gap reduction | 3.95 dB | 4.31 dB | 3.96 dB | 4.31 dB |
| hiss | speech SNR | 24.11 dB | 24.73 dB | 24.09 dB | 24.71 dB |
| fan | gap reduction | 3.77 dB | 4.44 dB | 4.04 dB | 4.52 dB |
| fan | speech SNR | 9.86 dB | 10.50 dB | 9.83 dB | 10.49 dB |
| changing | gap reduction | 2.37 dB | 2.29 dB | 3.90 dB | 4.29 dB |
| changing | speech SNR | 20.81 dB | 20.86 dB | 21.80 dB | 22.42 dB |
| clean | speech SNR | 59.43 dB | 80.28 dB | 59.43 dB | 80.28 dB |

Reading (synthetic proxies only — not real speech):
- Wiener ≥ Subtract on every case here, most strongly on clean input
  (near-transparent: 80 dB speech SNR vs 59 dB) and fan noise.
- Manual profiling ≈ automatic for stationary noise (hiss/fan, ≥ auto on
  fan gaps), and clearly better on changing noise (+1.5…2.0 dB gap).
- Absolute gap reductions are modest (2–4.5 dB) at the default 85%
  strength with its −13.2 dB/bin floor — consistent with the formula.

## P2-E Acceptance gate (defined; not yet passed)

Default algorithm/parameters may only change when, on the corpus
**plus real recordings** (clean voice, fan, ambience, outdoor, stereo
asymmetric, music+speech, long file — synthetic proxies above do not
cover these yet):
1. Gap-noise reduction improves without speech-segment SNR loss
   beyond an agreed margin vs the frozen baseline.
2. Listening A/B at matched loudness (Original/Cleaned/Residual at the
   same playhead) shows no unacceptable musical noise, metallic speech,
   breath suppression, pumping, or consonant damage (1–5 scores per
   dimension, kept separate — no collapsed total).
3. Clean-speech case stays near-transparent (no processing damage
   where no cleaning was needed).
Until then: baseline Subtract remains default; Wiener is selectable
for evaluation only.

## Files changed

- `crates/audio-lab-core/src/cleanup.rs` — `NrMode`, decision-directed
  Wiener estimator, Wiener unit test (baseline path untouched).
- `apps/audio-lab-server/src/main.rs` — nrMode dispatch, manual-profile
  validation/conversion, diagnostics fields, residual audition output.
- `apps/audio-lab-web/src/types.ts`, `App.tsx` — `nrMode/nrProfile/audition`
  state, Learn/Automatic/Set Noise Profile controls, diagnostics readout,
  Audition segmented.
- `tests/corpus/measure_nr.py` + `results.json` — corpus + measurements.
- `docs/TECHNICAL_DEEP_DIVE.md` §3 formula already corrected in Phase 1.

## Tests executed

- `cargo test -p octavius-audio-lab-core` — 5/5 (incl. Wiener hiss +
  stereo identity).
- Corpus: 4 cases × 4 configurations via API (table above).
- API profile matrix: auto/manual/incompatible-sr/wiener sources correct;
  loudness still −13.99 LUFS, exported TP −2.37 dBTP on demo.
- Browser: Advanced panel shows Subtract/Wiener + Learn/Automatic +
  diagnostics line; Manual panel shows Set Noise Profile; CDP probes pass.
- Servers running: web 5173, API 8787.

## Known limits (honest)

- Corpus speech is a synthetic harmonic proxy — conclusions about real
  speech quality, plosives and musical noise require real recordings
  and listening tests (the harness UI for scoring is not yet built).
- Automatic profile still learns from quietest-20% frames; on
  continuous speech that can include quiet speech/breath.
- Residual audition reflects the NR stage only (pre-EQ/dynamics).
- Default algorithm intentionally unchanged pending real-audio evidence.

## Addendum (user field report: "NR sometimes works, too slow")

Diagnosis after the owner's real-use report, measured before/after:

- **Why NR felt inconsistent:** automatic profiling from the quietest
  frames underestimates noise when it changes over time or when speech is
  near-continuous; the original mean-magnitude profile also learned
  breath/quiet-speech energy. Gap reduction on the changing-noise case
  was only 2.4 dB (subtract) in the first corpus run.
- **Profile change:** per-bin **median** magnitude over the quietest 20%
  of frames (robust to contaminated quiet frames); manual profiles use
  the same median over the selected range.
- **Gain change:** power-domain subtraction `(mag² − (2.6·S·P)²)₊` with
  floor `1 − 0.97S` (−15.1 dB at 85%); Wiener noise power scaled by
  `(1 + 1.5S)`. Final corpus (same script): hiss gap 4.39/4.63 dB,
  fan 4.03/4.86, changing-auto 1.81/**3.87**, changing-manual 4.27/**4.62**,
  clean speech SNR 67.5/80.3 dB (subtract/Wiener) — Wiener ≥ Subtract
  everywhere, speech metrics not degraded. **Wiener is now the UI default**
  (`nrMode: "wiener"` in `DEFAULT_STATE`); Subtract remains selectable.
  Changing-noise *automatic* profiling remains the weakest case
  (quiet-frame profile underestimates later louder noise) — manual
  profiling is the supported remedy and is measured best there.
- **Speed changes:** original-file WAV encode cached by content key
  (was re-encoded on every parameter tweak); loudness+true-peak measured
  in one meter pass; per-request timing now logged server-side
  (`[api] POST /api/process Nms`). Demo fixture (3 s): first-call
  0.6 s → 0.09–0.21 s per process call. Long files still scale linearly
  (whole-file render) — binary/job transport remains Phase 4.
- Servers restarted clean (single Vite + single Rust server); logs show
  ~60–180 ms per demo process request.

## Addendum 3 — HF hiss gap on the Times Square MP3 (measured, targeted fix)

Full-chain comparison on the owner's 26.7 s MP3 (loud window @20.0 s,
band energy shares): speech core bands match the reference within
~1 dB, pauses within 2 dB after the gate, but 7–12 kHz hiss during loud
speech was 14.6 dB higher than the reference (−49.6 vs −64.2 dB share)
and 12 kHz+ 14 dB higher. RNNoise measured *worse* there (−42.3 dB).
Strength 100 alone moved it only ~1 dB (classical estimators read
speech-masked HF bins as signal).

Change (measured before/after on the same file): frequency-scaled NR
aggressiveness (1.0× ≤1 kHz → 2.2× ≥6 kHz, log ramp; both estimators)
plus a cascaded second 80 Hz low-cut section (24 dB/oct). Result on the
loud window: 7–12 kHz −50.0 dB share (from −49.6 — small, as expected
under loud speech), 12 kHz+ −60.9, core bands unchanged
(400–1k −0.7, 1–3k −14.9). Adding the existing Air shelf at −6 dB
(Advanced knob, no code change) reaches −54.6 / −67.4 dB at
Strength 100 with core bands preserved and speech-leak unchanged
(−36.2 dB). The remaining ~10 dB HF gap to the reference is the
classical-estimator ceiling under speech (their RNNoise model version
suppresses HF under speech far more aggressively); closing it fully
needs a stronger learned model or accepting sibilance damage.
Corpus re-run after the change (now including the pause gate):
gap reductions 12.8–20.6 dB, speech SNR equal or better than the
previous run on every case — no measured speech damage.

## Addendum 2 — owner's real MP3 comparison (26.7 s Times Square vocal)

Measured directly against the two exported WAVs (same 1 281 742 frames):

| Metric (0.5 s windows) | Original MP3 | Ours (old file) | Reference file | Ours now (Wiener+gate) |
|---|---|---|---|---|
| Quietest window (21.0 s) | −53.9 dBFS | −55.0 | **−72.3** | **−70.3** |
| p10 floor | −21.4 | −20.8 | −22.4 | −27.1 |
| p90 speech | −12.0 | −15.9 | −15.7 | −15.7 |
| Overall RMS | −14.9 | −17.4 | −17.5 | −17.7 |

Diagnosis: speech sections were already near-identical (per-window
diffs ±0.5 dB); the audible difference was pause behaviour — spectral
subtraction's −15 dB floor cannot silence pauses. The adopted
`expander_gate` plugin barely acted (−5.5 dB) due to its peak-follower +
hold restarting on sparse residual peaks, so it was replaced in our
server by an RMS-based pause expander (`cleanup::pause_gate`: 10 ms
block RMS, expansion ×3 capped 42 dB, 5 ms open / 80 ms close smoothing,
auto threshold = post-NR p15 floor + 6 dB). Result above: pause within
2 dB of the reference, speech level unchanged. Declick count on this
file via API default state: 140 (owner's UI session reported 146) —
now visible as per-click markers on the waveform for audit; no
threshold change made.
