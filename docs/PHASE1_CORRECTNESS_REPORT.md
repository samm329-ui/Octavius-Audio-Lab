# Phase 1 — Correctness Audit & Fixes Report

Directive: Engineering Improvement Directive, Phase 1 (this pass only;
Phases 2–5 not started). Every item below was verified against actual
source before changing, and re-tested after.

## 1. Level-match sign error — CONFIRMED AND FIXED

- **Before:** `App.tsx` computed `10^((lufsBefore − lufsAfter)/20)`.
  Example: before −12, after −14 → factor 1.259 clamp to 1.0 = no
  attenuation of the louder original. Wrong direction.
- **After:** `levelMatchGain(before, after, match)` in
  `apps/audio-lab-web/src/levelMatch.ts`:
  `clamp(10^((after − before)/20), 0.05, 1)`.
  −12 → −14 gives 0.7943 (attenuates original to processed loudness).
- **Tests:** `src/levelMatch.test.ts` (node:test, 5/5 pass): both
  directions, equal loudness, match-off, floor clamp. Limitation retained
  and documented: browser volume ≤ 1 cannot amplify a quieter original.

## 2. Manual room-tone source — FIXED (explicit selection)

- **Before:** `cleanup::fill_regions` always took tone from the first
  0.5 s of the file (could be speech/breath/plosive).
- **After:** `cleanup::fill_regions_with_tone(buf, regions, tone_range)`
  requires an explicit user-selected range. Server: regions are filled
  **only** when `state.roomTone` is set; otherwise untouched and reported
  (`manualFilledRegions`). UI workflow: drag-select on waveform →
  pending region → **Set Room Tone** (stores pending as `roomTone`) or
  **Replace with Room Tone** (queues pending into `manualRegions`,
  disabled until a tone is set). Verified via API: no tone → filled 0;
  tone [0, 0.4]s + region → filled 1. Rust unit test
  `fill_uses_explicit_tone_range_not_start` proves the fill comes from the
  specified range, not the file start.

## 3. Declick sensitivity scaling — VERIFIED CORRECT, now unit-tested

- Path verified: UI 0–100 (`clickSens`) → server divides by 100
  (`main.rs:132` `(g("clickSens",50.0)/100.0)`) → `cleanup::declick`
  receives 0–1, threshold `MAD × (44 − 28s)` (44× @0, 30× @0.5, 16× @1).
- New Rust test `declick_detects_planted_clicks_and_scales_with_sensitivity`:
  5 planted impulses detected at sens=1.0; counts monotonic
  (hi ≥ mid ≥ lo); clean tone false positives ≤ 2 at sens 0.5. Passes.
  No formula change made (per directive: reproduce first — no failure found).

## 4. Maximizer/loudness ordering + true peak — FIXED (two iterations)

- **First attempt (regressed, caught by measurement):** moving all gains
  before the maximizer created a fixed-point trap — the fixed +6 dB drive
  re-boosted every pre-trim back to −8.55 LUFS with true peak −0.78 dBTP
  (above ceiling). Reverted.
- **Final algorithm (server `loudOn` block):** iterate the maximizer
  **drive** itself (threshold = −drive, starting 6 dB): render from the
  pre-maximizer buffer, measure, `drive += (target − measured)`, clamp
  0…12 dB, repeat ≤5×. The maximizer (sample-peak ceiling −1 dBFS) is
  always last; no gain is ever applied after it. Then a true-peak guard:
  while 4×-oversampled true peak > −1 dBTP, reduce drive by the excess
  and re-impose the maximizer last.
- **Exported-file verification:** response now reports `peakDbAfter`
  (sample), `truePeakDbAfter` (in-memory BS.1770 true peak), and
  `truePeakDbExported` — decoded back from the exact WAV bytes shipped.
  UI shows True peak readout + status `TP … dBTP`.
- **Measured (API, demo fixture):** −14 target → **−13.992 LUFS**,
  sample peak −2.39 dB, **true peak −2.373 dBTP = exported −2.373 dBTP**;
  −16 target → −15.992 LUFS. Stereo 44.1 kHz file → −14.000 LUFS,
  TP −6.595 dBTP, channels preserved.

## 5. Sample-rate filter handling — VERIFIED + TESTED

All server filter designs pass the decoded buffer's actual sample rate
(`Coeffs::design(…, sr as f32)`, `hum_notch` uses `buf.sample_rate`,
plugin `prepare(sr, …)`). New Rust test runs the 50 Hz notch at
44.1/48/96 kHz and asserts the 50 Hz component is removed at each rate.

## 6. Mono/stereo & bypass — TESTED

- Rust test: identical stereo channels remain bit-identical through
  noise reduction (shared gain). API: stereo 44.1 kHz upload processes
  with channels=2 preserved; `master:false` returns before == after
  loudness exactly (−14.317 = −14.317).

## 7. Local server hardening — IMPLEMENTED

- **Host validation:** `Host` must be `127.0.0.1…`/`localhost…`, else 403.
- **Origin allowlist:** only `http://127.0.0.1:5173` /
  `http://localhost:5173` get CORS headers; any other `Origin` on
  requests → 403 (wildcard `*` removed).
- **Body cap:** `Content-Length` > 32 MiB → 413 before reading the body.
- **Concurrency:** max 4 simultaneous handlers, excess → 503.
- Malformed JSON/decode failures already returned structured 400s.
- Verified live: oversize → `413`, evil Origin → `403`, evil Host → `403`.

## Files changed

- `apps/audio-lab-web/src/levelMatch.ts` (new), `levelMatch.test.ts` (new),
  `App.tsx` (formula via helper, room-tone workflow, TP readout, status),
  `types.ts` (`roomTone`, TP fields), `tsconfig.json` (exclude tests)
- `apps/audio-lab-server/src/main.rs` (tone-gated fill, drive-iteration
  loudness + TP guard + exported measurement, host/origin/size/concurrency)
- `crates/audio-lab-core/src/cleanup.rs` (`fill_regions_with_tone`, tests),
  `src/lib.rs` (`measure_true_peak_db`)
- `docs/TECHNICAL_DEEP_DIVE.md` (formula correction)

## Tests executed

- `node --test levelMatch.test.ts` — 5/5 pass (both directions).
- `cargo test -p octavius-audio-lab-core` — 4/4 pass (declick monotonic +
  planted clicks, hum SR matrix, NR stereo identity + hiss reduction,
  explicit-tone fill).
- API matrix (python): default −14, podcast −16, manual no-tone/tone,
  master-off bypass, stereo 44.1 kHz — all pass; 403/403/413 hardening.
- `tsc -b` + `vite build` — clean. Browser CDP: Ready status incl. TP,
  preset cycle, loudness switch, toggles, manual panel with new workflow
  buttons (screenshot inspected).

## Known defects / unverified (honest)

- True-peak *guarantee* is now measured-and-guarded on the exported file
  for tested fixtures; adversarial inter-sample peak material still needs
  a dedicated adversarial test file (Phase 2 corpus).
- Room-tone fill quality (audition before commit) is UI-present but not
  listening-verified; interpolation-repair alternative not yet built.
- Declick monotonicity proven on synthetic impulses only; speech
  false-positive rate on real recordings belongs to the Phase 2 corpus.
- Servers are running for manual testing: web 5173, API 8787.
