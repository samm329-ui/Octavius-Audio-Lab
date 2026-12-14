# Phase 2E — Candidate C Validation and Listening Gate

Date: 2026-12-14. Implementation **frozen** for this phase: Candidate C
(hum Q=15 before NR), Wiener, RNNoise wrapper, profile estimator, floor,
smoothing and the Wiener UI default are unchanged; no parameter was tuned
during validation. RNNoise remains a selectable non-default mode.

**Gate verdict: NOT PASSED (yet).** Automated validation passes on
determinism, duration, channels and suppression improvement, but (a) human
listening has **not** been performed — the agent cannot listen, and no score
below is invented — and (b) the exported true peak misses the −1.0 dBTP
ceiling by 0.013 dB (Wiener) / 0.026 dB (RNNoise) deterministically.
The production default is therefore **not** switched.

---

## 1. Automated test results

`cargo test --offline -p octavius-audio-lab-core -p rnnoise`:
**12 passed + 7 passed, 0 failed** (Phase 2D hum regression suite +
RNNoise scaling/framing suite + pre-existing core tests; code frozen
since Phase 2D except comments).

## 2. Reproducibility (§2 of directive)

Exact same source (owner's 26.7 s MP3) through frozen Candidate C full
chain, 3 runs per mode (`tests/audit/phase2e_artifacts.py`,
`listening-phase2e/manifest.json`):

| Check | Wiener full | RNNoise full |
|---|---|---|
| Output SHA-256 (first 16) | `d2df0673e42916f7` — **identical all 3 runs** | `e2f4a364e7b29c67` — **identical all 3 runs** |
| Frames | 1,281,742 (= input, 26.703 s) | 1,281,742 |
| LUFS after | −14.0035 (identical) | −14.0732 (identical) |
| True-peak exported | −0.987 dBTP (identical) | −0.974 dBTP (identical) |
| Quiet window @21 s | −93.53 dBFS (identical) | −95.79 dBFS (identical) |
| L/R balance | −0.001 dB | −0.001 dB |
| Samples ≥0.999 FS | 0 | 0 |
| Declick repairs | 163 | 256 |

No ringing after loud passages in the full chain (objective): quiet-window
early 100 ms −90.1 dBFS (Wiener) / −88.8 (RNNoise) decaying to late
−92.3 / −159.3, vs the old after-NR hum placement's early −51.9 dBFS.
Determinism confirmed; the only instability is wall-clock time (§5).

## 3. Objective measurements (level-matched artifacts)

Artifacts in `tests/audit/listening-phase2e/` (`objective.json`):
A original, B Wiener+Candidate C, C RNNoise+Candidate C,
D GFXMentor reference — all level-matched to −14 LUFS by constant gain
only where needed (A: −2.432 dB gain, measured LUFS −11.568;
D: −0.157 dB, measured −13.843; B/C as exported at target −14).
No per-algorithm EQ/compression/loudness differences were introduced
for the comparison. Residuals (`residual_wiener.wav`,
`residual_rnnoise.wav` = A−B, A−C aligned) and excerpts (speech
18.0–20.5 s, transition 20.8–22.3 s, noise-only pause 21.0–21.5 s × A/B/C/D)
are included.

| Metric | A original | B Wiener C | C RNNoise C | D reference |
|---|---|---|---|---|
| Overall RMS dBFS | −17.36 | −17.85 | −17.92 | −17.64 |
| Sample peak dBFS | −1.67 | −1.0 | −1.0 | −1.27 |
| Quiet @21 s dBFS | −56.31 | **−93.53** | **−95.79** | −72.41 |
| Loud-window (20 s) RMS | −11.53 | −14.24* | −14.09* | −14.44 |
| Loud bands 120–400/400–1k/1–3k/7–12k | −9.1/−0.7/−15.6/−46.4 | −10.0/−0.6/−14.9/−50.0 | −8.5/−0.9/−14.4/−49.3 | −10.9/−0.5/−15.8/−64.2 |
| L/R corr / balance | 1.0 / 0.000 | 1.0 / −0.001 | 0.9999 / −0.001 | 1.0 / 0.000 |

\*B/C/D loud RMS ≈3 dB below A because A was gain-matched to −14 LUFS
integrated while full-chain outputs sit at −14 LUFS with different crest
factor after limiting; band *shares* are the comparable speech-integrity
evidence. Suppression improvement vs previous full chain (same window):
Wiener −70.9 → −93.5 dBFS, RNNoise −58.8 → −95.8 dBFS. Caveat carried
from the audit: the 21 s window is a near-dropout pause, so these numbers
overstate continuous-ambience suppression under speech (isolated
measurements in `CRITICAL_NR_AUDIT_REPORT.md` remain the honest
under-speech evidence: fixed RNNoise HF-under-speech still −50.3 vs
reference −64.2 dB share).

## 4. Performance (§5 of directive)

Server wall times on the 26.7 s stereo file (0.445 min), 2 runs each
(`listening-phase2e/perf.json`); includes MP3 decode/encode + HTTP:

| Config | Wall (best of runs) | Per minute of input |
|---|---|---|
| Wiener NR only | 0.95 s | 2.1 s/min |
| RNNoise NR only | 8.1 s | 18.2 s/min |
| Full chain Wiener (C) | 2.3 s (2.3–2.8 across runs) | 5.2 s/min |
| Full chain RNNoise (C) | 9.3 s (9.3–13.0 across runs) | 20.9 s/min (up to ~29 under load) |

Server process peak working set after RNNoise calls: **132.4 MiB**
(whole long-lived server process incl. whole-file buffers and model
pages; not an isolated allocation measurement). No optimization was
attempted (directive §5/§6 of Phase 2D carried forward).

## 5. Human listening results

**NOT PERFORMED.** The agent has no listening capability; automated
measurements above do not substitute for listening, and no scores are
claimed. Level-matched artifacts and excerpts are prepared in
`tests/audit/listening-phase2e/` for the owner. Score each dimension
1–5 (5 = best; artefacts inverted) for A/B/C/D on the full files, then
the excerpts (transition excerpt first for ringing/attack, speech excerpt
for consonants/breath/coloration, noise-only excerpt for residual character):

| Dimension | A Original | B Wiener+C | C RNNoise+C | D Reference |
|---|---|---|---|---|
| Traffic/outdoor ambience suppression | _ | _ | _ | _ |
| Continuous fan noise suppression | n/a† | n/a† | n/a† | n/a† |
| Background conversations suppression | _ | _ | _ | _ |
| Speech consonants preserved | _ | _ | _ | _ |
| Breathing natural | _ | _ | _ | _ |
| Low-frequency voice coloration (inv.) | _ | _ | _ | _ |
| Metallic artefacts (inv.) | _ | _ | _ | _ |
| Musical noise (inv.) | _ | _ | _ | _ |
| Stereo image stability | _ | _ | _ | _ |
| Hum-ring tails after loud passages (inv.) | _ | _ | _ | _ |

† This recording contains no fan; a fan dimension needs the synthetic
fan corpus rendered through Candidate C (not generated here — §3
artifacts are from the supplied recording only). Residual files
(`residual_*.wav`) are for auditioning *what was removed* (speech
leakage into the residual = damage), not for quality scoring directly.

## 6. Acceptance criteria (§6 of directive) — itemised verdict

| Criterion | Verdict | Evidence |
|---|---|---|
| No new audible hum ringing in full chain | **Automated PASS, perceptual PENDING** | Early-pause −90.1/−88.8 dBFS (old: −51.9); listening row above outstanding |
| Speech coloration acceptable | **PENDING (human)** | Objective only: core loud bands within 0.9 dB of original shares; isolated hum-stage error −13.3 dB rel. @f0=85 (Phase 2D) |
| Suppression meaningfully better than previous full chain | **PASS (automated)** | −70.9→−93.5 (Wiener), −58.8→−95.8 (RNNoise) same window/config class; dropout-window caveat in §3 |
| Speech intelligibility maintained | **PENDING (human)** | No ASR/intelligibility test exists in-repo; speech RMS/bands preserved objectively |
| No unacceptable transient/stereo artifacts | **Objective PASS, perceptual PENDING** | L/R corr 1.0/0.9999, balance 0.001 dB, deterministic; declick counts 163/256 (vs 151/236 pre-move — perceptual check outstanding) |
| True-peak ceiling satisfied | **FAIL (strict)** | Exported TP −0.987 / −0.974 dBTP vs −1.0 ceiling, identical all runs (miss by 0.013/0.026 dB). Needs a guard-iteration fix in a separate change; not tuned here under freeze |

**Overall gate: NOT PASSED.** Two human-dependent criteria and the
true-peak criterion remain open. Production default stays Wiener;
RNNoise stays selectable.

## 7. Unresolved limitations

- Listening gate outstanding (scorecard §5); fan-noise dimension needs
  synthetic-corpus artifacts.
- True-peak guard misses −1.0 dBTP by ≤0.03 dB on this file (both modes);
  fix separately (more guard iterations / lower ceiling), then re-run §2.
- 21 s quiet window is a dropout, not representative ambience; under-speech
  HF suppression gap to the reference remains (−49.3/−50.0 vs −64.2 dB share).
- Dual-mono source (L/R corr 1.0): stereo-image stability is trivially
  preserved here; decorrelated stereo untested (also audit item S1/S5).
- Peak memory is whole-server working set, not per-request allocation.
- Performance: RNNoise full chain ≈21 s/min at best, load-sensitive;
  profiling/optimization deferred until after the listening verdict.

## Addendum — owner listening found crackle; declick-first fix confirmed

After this report, the owner listened to the Candidate C RNNoise file
and reported crackling plus wind-like swell at phrase ends. Isolation
excerpts (`listening-phase2e/crackle-isolation/`) were generated;
the owner confirmed **only the full chain (all stages)** crackled —
removing either the gate or the declicker eliminated it. Root cause:
the declicker ran after NR+gate and false-repaired gate-chopped edges
(256 repairs, RNNoise mode). Fix applied in the server ordering only:
**declick → hum Q15 → NR → gate → rest** (no DSP parameter changes;
Wiener default unchanged). Measured: repairs 256→73 (RNNoise) /
163→73 (Wiener) — the same 73 source clicks in both modes; loud bands
and quiet-window suppression unchanged (≤0.1 dB / −95.6 dBFS).
The owner then listened to the declick-first RNNoise speech and
transition excerpts (`listening-phase2e/crackle-fix/`) and confirmed:
**"Now this time is fine"** — crackle/wind-swell resolved.

Scope of that confirmation, honestly: it covers the crackle/transition
perception on those excerpts. The full §5 scorecard (all dimensions,
all files) is still outstanding, and the true-peak criterion still
fails (−0.952 dBTP exported vs −1.0 ceiling). The Phase 2E gate
therefore remains **not passed** for default-switch purposes, but the
hum-ringing and crackle defects are both closed with measured evidence.

## 8. Reproduction

```bash
cargo test --offline -p octavius-audio-lab-core -p rnnoise
python tests/audit/phase2e_artifacts.py   # §2 reproducibility + artifacts (server :8787)
python tests/audit/phase2e_perf.py        # §5 timings + peak WS
python tests/audit/phase2e_objective.py   # §3 objective table
```
