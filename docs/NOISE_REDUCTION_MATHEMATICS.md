# Noise Reduction System — Full Technical & Mathematical Details

Scope of this document: the noise-reduction system **as it currently runs**
in this repository (`crates/audio-lab-core/src/cleanup.rs`, called from
`apps/audio-lab-server/src/main.rs`). No algorithm changes were made while
writing this except reverting one un-deployed experiment back to the
tested baseline. Companion: `docs/TECHNICAL_DEEP_DIVE.md`.

## 1. Where NR sits in the chain

Server order per request (`process_request` in `apps/audio-lab-server/src/main.rs`):

```
decode (craft-audio) → manual room-tone fill → NOISE REDUCTION →
pause gate → declick → hum notch → de-esser → low-cut/tilts →
10-band cascade → saturation → compressor → loudness gain →
maximizer (+ true-peak guard) → encode WAV → measure exported file
```

NR receives planar f32 (`io[channel][frame]`), sample rate preserved.
It is the **only** stage that estimates a noise profile; the pause gate
after it uses a separate RMS-floor estimate (see §7).

## 2. STFT front-end (the mathematical frame)

- Window length `N = 2048` samples (42.7 ms @ 48 kHz), hop `H = 512`
  (10.7 ms), Hann window `w(n) = 0.5 − 0.5·cos(2πn/(N−1))`, `n = 0..2047`.
- Frames start at `s = 0, 512, 1024, …` while `s < len`; samples past the
  end are zero-padded. Bins `k = 0..1024` (N/2+1), bin freq `k·sr/N`
  (23.4 Hz/bin @ 48 kHz).
- Forward transform per frame: `X(k,t) = Σₙ x(s+n)·w(n)·e^(−j2πkn/N)`
  (rustfft, in-place). Only magnitudes `|X|` drive decisions; phases are
  reused unchanged on reconstruction.
- Downstream consequence of 42.7 ms windows: transients shorter than the
  window (plosive onsets ~5–20 ms) are smeared across neighbouring
  frames — a known, measured limitation of this configuration.

## 3. Noise profile estimation

Mono mix `m(t) = mean over channels` is used **only** for profile
selection/estimation statistics; gains are then computed per channel
from that channel's own magnitudes (identical channels → identical
results; asymmetric stereo channels get different gains per channel).

Selection (`select_profile_frames`):
- **Manual:** frames whose start lies in `[start, end)` seconds
  (converted: frame `k ↔ k·512/sr` seconds).
- **Automatic:** the quietest 20% of frames by window RMS
  `sqrt(mean(x²))` over the 2048-sample window.

Profile value per bin: **median** of `|X(k,t)|` over selected frames
(median, not mean — robust when some "quiet" frames contain breath or
quiet speech). This one vector `P(k)` (1025 values) is the entire noise
model. It is **static for the whole file** — it does not adapt when the
background changes mid-recording (Times Square traffic/wind = changing
noise is exactly the hard case; corpus: manual profile from a
representative loud gap beats auto by ~2 dB there).

Server-side validation: a manual profile is used only if its stored
`sampleRate` and `channels` equal the decoded document's; otherwise it
falls back to automatic and reports `auto-fallback-incompatible`.

## 4. Estimator A — spectral subtraction (baseline, `NrMode::Subtract`)

Power-domain subtraction with a gain floor, per bin `k`, frame `t`:

```
S = strength                      (UI 0–100 → /100; default 85 → 0.85)
floor g_min = 1 − 0.97·S          (85% → g_min = 0.176 ≈ −15.1 dB)
sub = 2.6 · S · P(k)
G(k,t) = sqrt( max( |X|² − sub², (g_min·|X|)² ) ) / |X|,  clamped [g_min, 1]
```

Worked example (one bin, `P(k)=1.0`, `S=0.85`, so `sub=2.21`):
- `|X| = 1.0` (pure noise at profile level): `|X|²−sub² < 0` → floored:
  `G = g_min = 0.176` (−15.1 dB).
- `|X| = 4.0` (speech+noise): `sqrt(16 − 4.88)/4 = 0.834` (−1.6 dB).
- `|X| = 10`: `sqrt(100 − 4.88)/10 = 0.975` (−0.2 dB).

Smoothing after the raw gain: 3-bin frequency mean, then temporal
one-pole `G ← 0.25·G_prev + 0.75·G_smooth` per bin.

Why hiss survives at this setting: most noise-only bins sit near
`|X| ≈ P(k)` (Rayleigh-distributed magnitudes fluctuate 0.3×–2× the
median), so gains fluctuate between the floor and ~0.6; after smoothing
and overlap-add the *measured* broadband reduction in pauses is only
~4–5 dB on the synthetic corpus, not 15 dB. The floor is a deliberate
speech-protection limit, not a target.

## 5. Estimator B — decision-directed Wiener (candidate, UI-selectable)

Noise power from the median profile (Rayleigh relation for magnitude
median `m`: power `≈ 1.443·m²`), over-subtracted by `(1 + 1.5S)`:

```
N(k)   = 1.443 · P(k)² · (1 + 1.5S)
γ(k,t) = |X(k,t)|² / N(k)                      (a posteriori SNR)
ξ(k,t) = 0.98 · G(k,t−1)² · γ(k,t−1) + 0.02 · max(γ(k,t) − 1, 0)
G(k,t) = clamp( ξ/(1+ξ), g_min, 1 )            (same floor as above)
```

3-bin frequency smoothing only (temporal smoothing is inherent in the
decision-directed recursion via `G(k,t−1)`, `γ(k,t−1)` state).
Corpus outcome (synthetic matched pairs): Wiener ≥ Subtract on every
case — gap reduction +0.3…+0.7 dB, speech SNR equal or better, and on
clean input near-transparent (80 dB speech SNR vs 67 dB). It is the UI
default; Subtract remains selectable. Neither is validated on real
speech yet (Phase 2 gate).

## 6. Reconstruction (overlap-add)

Modified spectra `Y(k,t) = G(k,t)·X(k,t)` (phase untouched) →
inverse FFT → multiplied by the same Hann window → overlap-added at
hop 512 → divided by the summed squared-window envelope
(`Σ w²` per sample, guard `> 1e-6`). With 75% overlap and Hann windows
the envelope is constant in the interior; edges are normalised by the
envelope itself. No windowing clicks if gains vary slowly — the
smoothing above exists largely to guarantee that.

## 7. Pause gate after NR (why pauses now go quiet)

Separate from NR: per 10 ms block RMS (linked channels),
`GR_target = clamp((threshold_dB − blockRMS_dB) × 3, 0, 42 dB)` where
threshold = (15th-percentile 0.25 s window RMS of the post-NR signal,
in dB) + 6 dB, clamped [−60, −12]. GR is smoothed one-pole per block
(open 5 ms, close 80 ms, plus a backward pass so onsets pre-ramp),
interpolated linearly per sample, applied as `10^(−GR/20)`.
On the Times Square file: pause window −53.9 dB (original) → −70.3 dB
(ours now) vs −72.3 dB (reference file). NR alone only reached −55 dB
there; the remaining ~15 dB is gate, not spectral reduction.

## 8. Declicker mathematics (for the 146 detections)

`d[i] = x[i] − (x[i−1]+x[i+1])/2` (curvature). Threshold from the median
absolute deviation over the whole channel:
`T = MAD(d) × (44 − 28·sens)`, sens ∈ [0,1] from UI/100.
A sample flags only if **both** `|d[i]| > T` **and**
`|x[i]| > 3 × RMS(local 256-sample block)` — the second condition is
what rejects ordinary speech curvature. Neighbouring flags cluster into
regions expanded ±4 samples (Small) or ±24 (Large), repaired by linear
interpolation between boundary samples. On the Times Square MP3 the
default settings flag 140 regions; each is now drawn as a tick and can
be auditioned individually. Plosives (fast attack + burst) satisfy both
conditions easily — that is the expected false-positive class, which is
why sensitivity was frozen pending listening audit.

## 9. Why hiss remains audible during speech (the honest physics)

1. **Overlap in time–frequency:** hiss and speech energy share bins;
   any gain that suppresses those bins during speech also thins the
   speech. The floor (`g_min`) caps this damage — and caps hiss removal
   in speech-active bins to ≲15 dB.
2. **Profile mismatch:** a single static spectrum `P(k)` cannot
   represent wind/traffic that changes every few seconds.
3. **Smoothing trade-off:** temporal smoothing prevents musical noise
   (random per-bin gain flutter) but also slows gain attacks, leaving
   noise bursts between words partially unattenuated.
4. **Window smearing:** 42.7 ms windows blur consonant/noise boundaries.
5. **Reference difference (evidence):** the GFXMentor page source itself
   states its denoise is **RNNoise** (a trained recurrent neural network,
   via rnnoise-wasm) — a learned speech/noise discriminator, not a
   classical estimator. Classical STFT methods have a known quality
   ceiling below that class of model, especially on non-stationary
   outdoor noise. Matching it would mean evaluating an ML denoise
   model as a new adopted component — a Phase 2-D decision, not a
   parameter tweak.

## 10. Processing-time anatomy

Per request (26.7 s stereo file, server log): ~1.3–2.4 s total.
Breakdown by construction: decode (MP3→PCM, craft-audio) + profile pass
(STFT over selected frames) + per-channel STFT/OLA (the dominant cost,
O(frames × N log N)) + declick (O(n log n) sort for MAD) + plugin chain
in 8192-frame blocks + loudness loop (≤5 full-buffer BS.1770 meter
passes, each with 2 biquads/sample/channel + 4-phase true-peak FIR) +
true-peak guard passes + WAV encode of original (cached) and output +
decode-back for exported true peak + base64 both ways. The 3 s demo
measures 0.09–0.21 s after caching. Binary/job transport (Phase 4)
removes the base64/copy overhead; the STFT/meter passes are inherent
to the offline design.

## 11. What is NOT in this system

- No ML/neural denoiser (see §9.5).
- No time-varying (tracking) noise estimate in the running build —
  an experiment with minima-tracking was made and **reverted** at the
  owner's instruction on 2026-12-14; the static profile above is the
  deployed behaviour.
- No stereo-linked gain sharing beyond per-channel gains from each
  channel's own magnitudes (identical channels → identical gains).
- No spectrogram-driven editing (analysis is display-only).
