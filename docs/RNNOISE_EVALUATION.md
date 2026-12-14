# Neural Noise Suppression Evaluation — RNNoise vs Existing Wiener

> **SUPERSEDED (2026-12-14):** the RNNoise measurements in this document were
> taken through a wrapper that fed normalized floats to an API expecting
> int16-scale floats, so the model was bypassed (defects D1/D2). Do not cite
> its RNNoise numbers. See `docs/CRITICAL_NR_AUDIT_REPORT.md` for the
> corrected audit and valid measurements.

Directive: isolated evaluation only. **Baseline preserved:** the Wiener
implementation, subtraction estimator, profile estimator, floor and
smoothing constants are unchanged (`crates/audio-lab-core/src/cleanup.rs`
Wiener/Subtract paths untouched in this pass). RNNoise is wired as a
non-default selectable mode (`nrMode: "rnnoise"`); the UI default remains
Wiener. Nothing was integrated into the production default.

## 1. RNNoise integration facts (verified from official source)

Source adopted: `github.com/xiph/rnnoise` @ `70f1d256…` (shallow clone),
model tarball checksum verified against `model_version`
(`0a8755f8…`, SHA-256 match) before extracting `src/rnnoise_data.c` (78 MB
float weights) + header. Copied into this repo at `crates/rnnoise/`
(C sources + `include/rnnoise.h` + `COPYING`), built via `cc` in `build.rs`
(scalar + SSE4.1 + AVX2 translation units; MSVC needs `/arch:AVX2` plus
explicit `__SSE4_1__`/`__AVX2__` defines — the sources guard on GCC-style
macros). First build compiles the 78 MB weights file (minutes); incremental
builds reuse it.

| Property | Verified value |
|---|---|
| License | BSD-3-Clause (`COPYING`, Xiph/Valin/Mozilla/Amazon) — permissive |
| Sample rate | **48 000 Hz only** (README + frame design); other rates need resample in/out |
| Frame size | 480 samples (10 ms) via `rnnoise_get_frame_size()` (`include/rnnoise.h:62`) |
| Channels | Mono API (`rnnoise_process_frame`); stereo = one state per channel (independent gains, image may shift) |
| Streaming | Yes — state retained across frames; offline use pads the tail frame |
| Windows | Builds/runs: MSVC (VS2022) via cc crate; SIMD variants included |
| CPU (measured, this machine) | 26.7 s stereo: RNNoise 449–757 ms vs Wiener 175–232 ms (≈2.5–3× slower, still ~50× realtime); 6 s mono synthetic: 47 ms vs 30 ms |
| Memory | Eval process peak working set 75.9 MiB (whole process incl. buffers/weights pages; RNNoise recurrent state itself is small) |
| Resampling cost | This file is already 48 kHz (zero cost, `resampled=false` in eval log); non-48 kHz inputs go through taken Kaiser-sinc `offline::resample` in the server path (code present, not separately timed) |

## 2. Comparative measurements — exact same recording

Input: owner's 26.7 s MP3 (stereo, 48 kHz, 1 281 742 frames). Raw NR only
(eval binary: no EQ/dynamics/loudness/gating on either side, no
normalization applied to either output before measurement):

| Metric | Original | Wiener (A) | RNNoise (B) |
|---|---|---|---|
| Overall RMS | −14.9 dBFS | −15.0 | −15.7 |
| Peak | +0.8 dB | +0.7 | −0.3 |
| p10 window RMS | −21.4 | −21.6 | −21.4 |
| p90 (speech) RMS | −12.0 | −12.0 | −13.5 |
| Quiet window 21.0 s | −53.9 | −58.4 | −53.8 |
| Diff-to-original RMS | — | −48.8 dB | −12.7 dB |

Same-window band shares (loud window @20.0 s, % of window energy in dB):
orig 20–120 −31.4 / 120–400 −9.1 / 400–1k −0.7 / 1–3k −15.6 / 3–7k −29.7 /
7–12k −46.4 · Wiener −33.2/−9.3/−0.7/−15.8/−30.5/−49.8 ·
RNNoise −26.0/**−5.2**/−1.9/**−13.6**/−28.3/**−43.1**.
Quiet window @21.0 s: RNNoise band shares ≈ original (it does not
silence this near-silent gap; Wiener −4.5 dB there).

Synthetic matched pair (6 s mono, speech proxy + hiss, gap 0.05–0.45 s):
gap RMS orig −30.8 dB → Wiener −35.4 dB (**4.6 dB reduction**),
RNNoise −30.8 dB (**0.0 dB**). RNNoise is nevertheless heavily modifying
the signal (diff RMS −19.1 dB): it reshapes spectrum rather than
attenuating pauses — consistent with its design (per-band gains from a
speech/noise model; it does not gate silence).

Full-chain API comparison (same MP3, all other stages on):
Wiener: −14.00 LUFS, exported TP −1.00 dBTP, pause −70.3 dB, clicks 146.
RNNoise: −14.12 LUFS, exported TP **−0.95 dBTP (0.05 dB over the −1.0
ceiling — a real, if tiny, guard miss on this path)**, pause −68.6 dB,
clicks 133. The pause numbers are dominated by the shared pause gate.

Metric caveat: waveform-difference "leakage" (orig−processed RMS in loud
blocks) is **not comparable across algorithm classes**: Wiener −37.9 dB
(phase-preserving gains, output ≈ input during speech) vs RNNoise
+1.6 dB (per-band resynthesis changes the waveform itself even where
speech is preserved). Band-preservation in the loud window (above) is
the fairer speech-integrity evidence and shows RNNoise shifting
relative band energy (120–400 Hz and 1–3 kHz up, 400–1k down) —
perceptual effect must be judged by listening.

Diagnostics artifacts: `docs/rnnoise-eval/waveforms.png` (orig/Wiener/
RNNoise envelopes), `docs/rnnoise-eval/spectrograms.png` (STFT heatmaps,
same order), WAVs + residuals in `apps/rnnoise-eval/out-real/`.

## 3. Listening evaluation

Not performed by the agent (no listening capability — stated plainly).
For the owner, in-app: Advanced → Noise → **RNNoise** vs **Wiener**,
Audition Original/Cleaned/Residual at matched loudness target.
Score per dimension 1–5 (5 = best; artefacts inverted), do not collapse:

| Dimension | Wiener | RNNoise |
|---|---|---|
| Noise suppression (traffic/wind) | _ | _ |
| Noise suppression (hiss/fan) | _ | _ |
| Speech preservation | _ | _ |
| Consonant/breath preservation | _ | _ |
| Naturalness (metallic artefacts, inverted) | _ | _ |
| Musical-noise artefacts (inverted) | _ | _ |
| Transient preservation | _ | _ |

## 4. Recommendation

**Do not switch the default.** On the evidence here RNNoise is not a
drop-in win for this material: it barely touches pauses/steady hiss
(0–4.5 dB where Wiener+gate reaches −70 dB pauses), reshapes speech
band balance, costs ~3× CPU, and its full-chain exported true peak
missed the ceiling by 0.05 dB (fixable with a lower sample ceiling or
more guard iterations in RNNoise mode — do that before any default
discussion). Its potential advantage — speech-aware suppression of
*competing sounds during speech* (traffic/people) — is exactly what the
band metrics cannot settle; only the owner's listening scores above can.
Keep Wiener default; RNNoise stays selectable for that test.

## 5. Files changed in this evaluation

- `crates/rnnoise/` (adopted C sources + wrapper + build.rs)
- `apps/rnnoise-eval/` (isolated A/B binary, no production role)
- `apps/audio-lab-server/src/main.rs` (nrMode dispatch incl. RNNoise
  resample path; non-default), `Cargo.toml` (workspace member)
- `apps/audio-lab-web/src/{types,App}.tsx` (RNNoise option in the
  algorithm segmented control; default still Wiener)
- `docs/rnnoise-eval/*.png`, `docs/RNNOISE_EVALUATION.md` (this file)
- Baseline `cleanup.rs` Wiener/Subtract: **unchanged**.

Servers running with this build: web 5173, API 8787.
