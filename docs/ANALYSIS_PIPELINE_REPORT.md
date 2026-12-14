# Analysis Pipeline Report — waveform / spectrogram / residual / declick diagnostics

Context: owner compared Octavius vs GFXMentor waveform screenshots of the
same 26.7 s vocal MP3 and reported (a) our waveform looks densely filled
even in quiet sections, (b) 146 clicks removed. Question posed: is NR
failing, or is the renderer making cleaned audio look noisy?
This pass implements the independent analysis layer (P0/P1 items from the
owner's Phase-2 review). No NR formula changed in this pass except the
already-measured tuning recorded in `PHASE2_NOISE_REDUCTION_REPORT.md`.

## What was wrong with the waveform (renderer, confirmed)

- Peaks were fixed 480 min/max columns for any duration: a 26.7 s file
  got 0.056 s/column, and min/max envelope fills saturate in noisy
  passages, so quiet-but-noisy sections looked as loud as speech.
- **Fix:** adaptive multiresolution columns (480–6000, ~128 samples/column)
  carrying `[min, max, rms]` per column. Drawing now layers the RMS
  envelope (dark, differentiated) under the min/max whisker, so pauses
  and quiet passages are visually distinct. At 16× zoom a 5-minute file
  still shows region-based detail from the same buffer; a true peak
  pyramid (range requests) remains future work.
- The spectrogram and residual below now let a quiet section be judged
  by *frequency content*, not amplitude alone.

## Independent spectrogram (new)

`crates/audio-lab-core/src/lib.rs:spectrogram_db` — STFT (2048 Hann,
hop = frames/240) of the mono mix, log-resampled to 96 frequency rows ×
240 time columns, dB clamped [−72, 0]. Computed purely from PCM samples
(original or processed buffer), never from NR gain internals — the
analyzer cannot flatter the processor. UI: Spectrum tab in Advanced
renders it as a heatmap (verified screenshot: formant bands during
bursts, hiss floor and tonal lines visible in gaps).

## Noise residual + speech leakage (new)

- Residual audition existed (Original/Cleaned/Residual); it now also
  returns **residual peaks** (same adaptive columns, drawn when Residual
  is selected) and a **speech-leakage metric**: residual RMS relative to
  original RMS over the loudest decile of 4096-sample blocks
  (`speechLeakageDb`, shown in Advanced diagnostics; demo fixture:
  −38.1 dB API / −33.6 dB in-browser session). Lower (more negative) =
  less speech in the residual. This is the quantitative answer to
  "is it removing speech?" without a VAD.
- NR diagnostics also return the **learned profile spectrum**
  (64 log bins, median profile — the exact estimator the reducer uses,
  shared code path `select_profile_frames`), drawn as a sparkline under
  the Noise card next to source/duration/reduction readouts.

## Declick diagnostics (146-click investigation support)

- `declick_with_locations` returns every repair location (seconds);
  server returns `clicks[]`; the waveform draws a red tick per detection
  at the top of the LCD. The owner can now click-seek to each of the
  146 detections on their MP3 and audition: real click vs plosive/
  consonant. Sensitivity slider + Small/Large remain the controls;
  per directive, **no threshold change was made** — diagnostics first.
- Controlled evidence (fixture): 0 detections on clean synthetic speech
  at sensitivity 100; planted impulses detected monotonically
  (Rust tests, 6/6 core tests pass).

## DSP-vs-visualization verdict (what the evidence supports)

- The dense look was substantially a **renderer** artifact (min/max-only,
  fixed 480 columns); RMS-layered adaptive peaks + spectrogram now
  separate "quiet but noisy" from "speech" visually.
- NR effectiveness is separately measurable: corpus gap reductions
  4.4–4.9 dB (hiss/fan) with speech SNR preserved/improved, and the
  residual/leakage metrics above. On the owner's 26.7 s MP3 the server
  logs show 1.4–2.4 s process time per render — most of the perceived
  lag is whole-file re-render per tweak (Phase 4 transport work), not
  per-request overhead.
- Remaining genuine DSP weakness: automatic profiling on *changing*
  noise (gap reduction 1.8–3.9 dB auto vs 4.3–4.6 dB manual-profiled in
  the corpus). Manual profiling is the supported path for such material.

## Tests executed

- `cargo test -p octavius-audio-lab-core` — 6/6 (incl. click locations,
  profile spectrum, Wiener, stereo identity).
- API field checks: peaks triples (1125 cols on 3 s demo), spectrogram
  240×96 finite, profile spectrum 64 finite bins, leakage −38.1 dB,
  residual audition returns audio, clicks [] on clean fixture.
- Browser: Advanced screenshot shows spectrogram heatmap, profile
  sparkline, `speech leak −33.6 dB` diagnostics, Audition segmented
  (Original/Cleaned/Residual), Wiener default selected.
- Servers running: web 5173, API 8787 (new binary).
