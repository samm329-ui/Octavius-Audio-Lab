# Octavius Audio Lab — SoundCraft as processing source (requirements mapping)

Source changed from Audacity to **SoundCraft** (owner decision, 2026-12-14).
Product scope, Basic/Advanced modes, presets and pipeline from
`docs/PROJECT_SCOPE.md` + `docs/TECHNICAL_REQUIREMENTS.md` are unchanged;
only the implementation source in TRD §2 changes. Evidence layer:
`docs/SOUNDCRAFT_DEEP_AUDIT.md` (every file, `path:line`) +
`docs/audit-data/soundcraft_file_inventory.csv`.
All paths below are relative to `Assests/soundcraft-main/soundcraft-main/`.

## 0. What SoundCraft is (audited identity)

Pure-Rust DAW, workspace v0.21.0 (`Cargo.toml:7`), edition 2024, rust-version
1.95 (`Cargo.toml:8-10`), pre-alpha (`README.md:31`). Layered crates
(`crates/`): L0 `time/midi/video`, L1 `dsp/clap-host/vst3-host/au-host`,
L2 `model`, L3 `mix/interchange`, L4 `engine/playback`, L5 `automation`,
L6 `ui-egui` (AGENTS.md layout table). Measured sizes: dsp 34 .rs files /
11 493 lines (incl. tests), engine 94 / 36 331, mix 18 / 9 287 (src only),
playback 7 / 7 229, model is an 11-line facade (`crates/model/src/lib.rs:7`
re-exports external `craft-scraft-format`), ui-egui 185 / 60 777.

**External-source caveat (computed):** audio decode/encode/peaks, the session
format, video codecs and MIDI files come from `craft-*` crates in
storytold/craft-libs pinned at rev `33da5638…` (`Cargo.toml:14,64-87` —
`craft-audio` features `decode, lossless-encode, peaks, serde` at `:75`).
That source was **not in the original tree**. **Update (review correction 1,
executed):** the exact pinned rev `33da5638d0064983fb747f023e9b7e7e5aec3ada`
was fetched to `Assests/craft-libs-src/` (git-ignored, `git rev-parse HEAD`
verified) and built in the PoC (§8). Verified there: craft-audio has native
decoders/encoders incl. MP3/AAC (`crates/audio/Cargo.toml` features
`mp3-encode`, `aac-encode`, aggregate `encode`), a streaming decoder
(`wav_stream.rs`, `read/`), and peaks (`peaks.rs`). Format status below is
now source-verified, not just parity-doc-derived.

## 1. Conflicts with the previous scope, resolved as follows

1. **Language:** previous scope said "no Rust DSP engine / reuse Audacity C++".
   Superseded by the source change: we reuse SoundCraft's existing Rust DSP
   crates as-is. We still build no new DSP engine — except the four small
   missing cores in §3 — and rewrite nothing.
2. **UI:** SoundCraft's own UI is egui (`crates/ui-egui`, 60 777 lines) and its
   repo rules say apps are Rust-only. Our product rule is unchanged: **our UI is
   React/TypeScript** (Octavius ecosystem). We take SoundCraft's L0–L4 crates
   as libraries under our own host; we do not take `ui-egui`, and we do not
   contribute back under their app rules. Flagged, owner decision needed only
   if upstream contribution is ever intended.
3. **Host shape:** SoundCraft already exposes headless control (CLI
   `soundcraft-cli`, JSON-lines control protocol, MCP server — `docs/cli.md`,
   `docs/control-protocol.md`, `docs/mcp.md`). We do **not** drive the product
   through `audiosuite.process` (destructive per-clip replacement,
   `crates/engine/src/cmd/audiosuite.rs:45-161`): our chain needs
   non-destructive preview/bypass. Instead our host links `soundcraft-dsp`
   (+ `craft-audio`) directly and calls the `Plugin` trait on whole buffers —
   the same calls `audiosuite.rs:157-160` makes, minus clip destruction.

## 2. Architecture (unchanged shape, new source)

```
React/TS UI (ours) ──JSON-lines bridge──▶ Rust host process (ours, thin glue)
                                              │  links: soundcraft-dsp (+craft-audio)
                                              ▼
                                   Chain render over planar f32 buffers
                                   (Plugin::process per stage, offline.rs utils)
```

Host glue we write: bridge protocol loop, chain scheduler with dirty stages,
decode/encode via `craft-audio` calls (same call patterns as
`crates/engine/src/io/import.rs`, `autosave.rs:250-252`), peaks extraction,
and the §3 missing cores. Everything else is taken code.

## 3. Requirement-by-requirement mapping (PRD §5 A–H)

Verdicts: **TAKE** = link the file/crate · **COMPOSE** = configure taken
pieces · **BUILD** = small own core in host · **DEFER**.

### A. Import/workspace — mostly TAKE, one external dependency
- Decode WAV/BWF, RF64, AIFF-C, FLAC (read+write), MP3/AAC/ALAC/Ogg/Opus/AC-3
  (read only) — `docs/file-format-parity.md:37-47`. **Review correction 2:**
  write side WAV/AIFF/FLAC-only is SoundCraft's *feature selection*
  (`Cargo.toml:75` enables `decode, lossless-encode, peaks, serde`), not a
  craft-audio limit: pinned craft-audio provides `mp3-encode`/`aac-encode`
  (`crates/audio/Cargo.toml`), and the PoC (§8) exported+re-decoded MP3 by
  enabling `encode`. MP3/AAC export is therefore available to us; it is not
  treated as permanently unavailable.
  Entry points in-tree: `crates/engine/src/io/import.rs` (accept cap
  `MAX_IMPORT_SAMPLES = 1<<30` at `:11`, rate conversion guard `at_rate`),
  `craft_audio::decode/probe` call sites (`crates/engine/src/aaf.rs:190,196`).
  **TAKE** via craft-audio (fetch pinned rev in P1; source.absent caveat §0).
- Video audio extraction: `crates/video` (5 files, 1 403 lines) + external
  `craft-video` h264/prores/mjpeg decode (`Cargo.toml:70`); HEVC/AV1 ❌
  (`docs/file-format-parity.md:77`). **TAKE** demux, accept codec limits.
- Waveform peaks: `craft_audio::peaks` (`docs/file-format-parity.md:52`,
  in-memory overviews) — host asks craft-audio, UI draws. **TAKE**.
- Play/pause/stop/loop, before/after, undo/redo: engine command registry
  (243 `cmd!` ids extracted, deep audit §4) + `crates/playback` (cpal,
  `crates/playback/src/lib.rs`); before/after = host chain bypass (ours);
  undo = our `FxState` snapshots (their session undo is document-level).
- Zoom/fit/selection: UI-side (ours), data from peaks + document ranges.
- Record: `crates/playback/src/record.rs`, `crates/engine/src/io/record.rs`
  (recording-to-disk done per `docs/gaps.md` G-06 note). **TAKE** device path
  behind the host; duplex/low-latency is upstream-alpha-blocker G-01 — accept.

### B. Automatic voice cleanup — the split that defines the work
| Requirement | SoundCraft evidence | Verdict |
|---|---|---|
| Noise reduction + strength + profiling | Keyword matrix: `noise_reduction`=0 files, `denoise`=0 files (deep audit §6). No spectral-gate code exists. | **BUILD** own STFT gate in host over `rustfft` (already used in `crates/dsp/src/offline.rs:9`) sized like `crates/dsp/src/spectrum.rs:11` `magnitude_db`; profile = per-band means over a marked region (our code, ~1 module) |
| Noise gate | `dynamics.rs:203-210` GATE_PARAMS (threshold −80…0 d−40, ratio 1…100 d100, range 0…80 d80, attack/hold/release); `ExpanderGate` at `:213` | **TAKE** `expander_gate` |
| Hum 50/60 Hz | No hum code. `EQ1` has Notch type (`plugins/eq.rs:46`, design `:117`) over taken `Biquad::design` (`biquad.rs:47`) | **COMPOSE** notch chain (fundamental + harmonics) via 3× EQ1 or host Biquad cascade |
| Click removal + sensitivity + small/large | `click_removal`=0 files; `declick` = 1 hit (pan smoothing comment, `auto_pan.rs:148`) | **BUILD** own detector/interpolator (offline, whole-buffer; repair by interpolation between neighbours, fades from `offline::fade` shapes) |
| De-esser | `dynamics.rs:335-350` DEESS_PARAMS (freq 2k–16k d6000, range 0–40 dB d10, threshold −60…0 d−30, listen), dynamic-EQ algorithm `:352-354`; test `crates/dsp/tests/it/plugins.rs:298` | **TAKE** `de_esser` |
| Leveler / breath-pause | `leveler`=0 hits. Compressor exists (§E); pause handling exists as engine `strip_silence` (`crates/engine/src/cmd/strip_silence.rs:9`, 19 files mention it) | **COMPOSE**: compressor preset + gate on pauses; **BUILD** breath-gain glue if needed |
| Manual cleaning | `edit.room_tone_set` / `edit.room_tone_fill` commands (`crates/engine/src/cmd/room_tone.rs:12-35`) — set a clip/region as room tone, fill gaps with it; fades `offline.rs:21-48` (5 shapes) | **TAKE** pattern + fades; host-side segment fill is ours |
| Repair | No repair effect; primitives exist: `offline::reverse/invert/fade/normalize` (`offline.rs:79-152`), resample `:324` | **BUILD** selection repair (interpolate/repeat-room-tone) over taken fades |

### C. Voice presets — COMPOSE (unchanged plan)
10 presets from TRD §4 (gain vectors/bands there). Realisation here:
10-band cascade = own thin loop over taken `Biquad::design(…Peaking…)`
(`biquad.rs:47`, `Coeffs::magnitude_db:102` for the curve display), **not**
EQ7 (its bands are shelves/peaks at 100/250/1k/4k/8k + HPF/LPF,
`eq.rs:10-34` — wrong frequencies for our 31…16k grid). Preset switch =
swap gain vector (host-side). Detach-to-Custom on slider move, `★` user
presets: our preset JSON (UI/host), same rules as TRD §4.

### D. Equalization — TAKE
- Parametric: `eq_7band` (23 params, `eq.rs:10-34`: HPF default-off at 80 Hz /
  12 dB-oct, LF shelf 100 Hz, peaks 250/1k/4k, HF shelf 8k, LPF 18k) and
  `eq_1band` (Peak/LowShelf/HighShelf/HP/LP/Notch/BP, `eq.rs:46-54`). **TAKE.**
- Response curves: `Eq::response_db` (`eq.rs:216-220`) + `eq1_response/
  eq7_response` re-exported at `lib.rs:29`. **TAKE** for the EQ graph.
- Filter-curve (freehand) EQ: no equivalent in tree. **DEFER**; shelf/peak
  sections from taken Biquad can fit a curve later.
- Warmth/Clarity/Air: low-shelf / peak-presence / high-shelf EQ1 sections
  (COMPOSE), ranges ±24 dB per `eq.rs:16,19,22,25,28`.

### E. Dynamics and loudness — TAKE (strongest area)
- Compressor: `dynamics.rs:34-46` (threshold −60…0 d−20, ratio 1–100 d4,
  attack 0.01–300 ms d10, release 5–3000 d100, knee, makeup, SC-HPF, limiter
  toggle, lookahead 0–10 ms, mix). Limiter mode = same plugin (`:43`, ratio
  forced 1000 at `:119`). Maximizer separate: threshold/ceiling(−0.3 dB dflt)/
  release (`:479-485`), 1.5 ms lookahead brickwall. **TAKE all three.**
- Leveler = compressor preset (3:1, slow release) — COMPOSE.
- Normalize: `offline::normalize` peak (`offline.rs:79`), `utility::gain/trim`
  plugins (`utility.rs:144-203`). **TAKE.**
- Loudness: `LoudnessMeter` (`meter.rs:141`) with `momentary_lufs:357`,
  `short_term_lufs:362`, `integrated_lufs:372`, `true_peak_db:394` (BS.1770).
  Targets −14/−16 = measure → `offline::gain` → re-measure → maximizer
  ceiling guard. **TAKE meter + maximizer; gain staging is host glue.**
- Meters for UI: `PeakMeter`/`RmsMeter` (`meter.rs:12,94`) incl. clip detect
  (`clipped:76`). **TAKE types; UI draws.**

### F. Creative effects — TAKE most, BUILD the two workflows
- Reverb: `room_reverb`/`plate_reverb` (`reverb.rs:47-70` params via macro:
  mix, pre-delay ≤250 ms, decay 0.1–20 s, size, damping, diffusion, width,
  low-cut). Echo/delay: `mod_delay` (`modulation.rs:19-29`). Chorus/flanger/
  phaser/ring (`modulation.rs:151-486`), freq shifter, auto-pan. Saturation:
  `saturator` (`harmonic.rs:9-18`). Pitch: `pitch_shifter`, `time_shift`.
  **TAKE** (all `audiosuite: true`, i.e. proven offline on whole buffers).
- Time: `time_stretch/pitch_shift/varispeed/speed_ramp` offline processes
  (`audiosuite.rs:153-156`, WSOLA in `offline.rs`), fades/reverse/invert/
  gain `offline.rs:109-152`, resample `:324`. **TAKE.**
- **Whoosh-in / Echo Throw: BUILD** (0 keyword hits). Workflow over taken
  parts: word-boundary detect = own energy-onset scan over host peaks;
  whoosh bed = `signal_generator` noise (`utility.rs:357-364`) shaped by
  taken fades; echo throw = `mod_delay` + `room_reverb` + pitch-drop via
  `pitch_shifter`; styles/amount/speed/repeats/volume/tone/pitch-drop and
  Full-mix/Effect-only export per the GFXMentor extraction.

### G. Analysis — TAKE
Waveform peaks (craft-audio, §A). Spectrum: `spectrum::magnitude_db`
(`spectrum.rs:11`, rustfft, `MAX_FFT` 2^18 at `:6`) → our Spectrum view.
FFT analysis same path. VU/stereo meters: `PeakMeter/RmsMeter/LoudnessMeter`
(§E). Clipping: `PeakMeter::clipped` + maximizer ceiling. Pitch detect
(`pitch_detect.rs:14` YIN) exists but not needed v1.

### H. Presets/config — BUILD (ours), TAKE patterns
SoundCraft stores plugin state in its session (`plugin_state` cmd,
`.scraft` via external craft-scraft-format). Ours: preset JSON in the UI/host
(factory 10 + user ★, import/export JSON). Session/document format itself is
**not taken** — our document is the TRD segment model; only audio buffers
(`craft_audio::AudioBuffer` planar `Vec<Vec<f32>>`, seen at
`audiosuite.rs:166`) cross the boundary.

## 4. Files taken vs not taken (exact)

**Take (link as crates):** `crates/dsp` (whole crate: `biquad.rs`, `meter.rs`,
`offline.rs`, `spectrum.rs`, `pan.rs` not needed v1, `params.rs`, `util.rs`,
`osc.rs`, `plugins/*` incl. eq/dynamics/reverb/modulation/harmonic/pitch/
utility/strip) · `crates/time` (Range type used by engine commands; host may
redefine) · external pinned `craft-audio` (+ its `craft-media` types) for
decode/encode/peaks · `cpal` fork only if host plays live device audio
(phase 1 plays rendered cache through the same playback crate pattern,
`crates/playback`).

**Take as reference (transcribe values, don't link):** `crates/engine/src/cmd/
audiosuite.rs` (offline process dispatch + growth caps), `room_tone.rs`,
`strip_silence.rs`, `crates/engine/src/io/import.rs` guards,
`crates/dsp/tests/it/plugins.rs` (behaviour tests incl. de-esser `:298`).

**Do not take:** `crates/ui-egui` (60 777 lines), `apps/*`, `crates/midi`,
`crates/video` beyond demux calls (codec crates are external anyway),
`crates/interchange` (AAF), `clap-host/vst3-host/au-host` (defer plugin
hosting), `crates/automation` (their MCP/CLI surface; our bridge is ours),
`crates/model` (facade over absent external crate), synth/drum/sampler
instruments, surround/pan maths beyond stereo.

## 5. Pipeline (same canonical order as TRD §3, SoundCraft realisation)

Decode (craft-audio) → DC/trim (`utility::dc_offset_removal`, `offline::remove_dc`)
→ manual repair segments (room-tone fill pattern) → **noise reduce (BUILD)** →
**click removal (BUILD)** → hum notches (EQ1×N) → de-esser (TAKE) →
gate/pauses (TAKE) → voice EQ (low-cut 80 Hz → preset 10×Biquad cascade →
tilts → saturator) → leveler (compressor preset) → limiter/maximizer →
loudness (LoudnessMeter → gain → true-peak guard) → creative insert
(**BUILD** whoosh/echo-throw over TAKE delay/reverb/pitch) → preview cache →
export WAV (craft-audio encode; MP3/AAC available via craft-audio `encode`
feature — §8 PoC-proven, correction 2). **Review correction 3 (chunked
processing):** `Plugin::process(io: &mut [Vec<f32>], frames)` (`lib.rs:208`
trait) is the stage call; the host prepares each plugin once
(`prepare(sr, max_block, channels)`, `lib.rs:197`), calls
`set_offline(true)`, then processes consecutive blocks retaining state —
never re-preparing per block (critical for compressor/reverb/delay state).
Proven in the PoC at 4096-frame blocks (§8). Upstream caps noted:
`MAX_OFFLINE_SAMPLES = 1<<28` (`offline.rs:17`), DAW whole-RAM decode
(gaps G-06) — our host uses craft-audio streaming decode for long files
(step 5, §8).

## 6. Phases (TRD P0–P7, re-pointed)

P1: fetch pinned craft-libs rev; host skeleton linking `soundcraft-dsp` +
bridge; prove gain→export round-trip. P2 workspace (peaks/spectrum from
taken code). P3 cleanup (**BUILD** noise-reduce + click cores first — they
are the critical path; de-ess/gate/hum compose from day one). P4 EQ/presets.
P5 dynamics/loudness (TAKE-heavy). P6 creative workflows BUILD + record.
P7 validation (TRD §8 tests unchanged; add: de-esser test parity with
`dsp/tests/it/plugins.rs:298`).

## 7. Risks (evidence-cited)

- **Pre-alpha + thin plugin catalogue:** `docs/gaps.md` G-08 (80–120 h,
  "thin and unverified"), G-07 no fidelity harness vs reference — our §8-style
  golden tests are mandatory, not optional.
- **Whole-RAM sources** (G-06) + offline caps: chunking in host from P3.
- **External source absence:** craft-audio/-media/-scraft-format not in this
  tree (deep audit §0/§4) — P1 blocked until pinned rev fetched and re-audited.
- **Duplex audio** G-01 alpha blocker (separate in/out cpal streams): Rec path
  records through playback crate pattern; latency compensation is ours to add.
- **`unsafe` word occurrences** outside allowed crates: exactly 1 each in
  engine/playback (deep audit §5) — inspect context at P1, expected comment/string.

## 8. Review corrections applied + integration PoC evidence (2026-12-14)

Owner review of `SOUNDCRAFT_REQUIREMENTS.md` + `SOUNDCRAFT_DEEP_AUDIT.md`
accepted with five corrections; all applied above and executed where stated:

| # | Correction | Status |
|---|---|---|
| 1 | craft-audio absence ≠ unavailable — fetch pinned rev, verify | **Done:** `33da5638…` fetched to `Assests/craft-libs-src/` (ignored), HEAD verified; decode/encode/peaks/streaming present (`crates/audio/src/{lib,buffer,peaks,wav_stream}.rs`, features in its `Cargo.toml`) |
| 2 | MP3/AAC export is feature selection, not a hard limit | **Done + executed:** `mp3-encode`/`aac-encode` exist in pinned craft-audio; PoC exported MP3 with `encode` feature and re-decoded it |
| 3 | Process in blocks with retained state, not one huge buffer | **Done in PoC (§5):** plugins prepared once, 4096-frame blocks, state retained. Long-file *streaming decode* still to prove (step 5 below) |
| 4 | Static inventory ≠ executed quality proof | **Accepted:** deep audit is machine extraction (its §0 says so). First execution evidence is the PoC below; golden/listening quality tests remain the gate for the two BUILD cores |
| 5 | Verify every selected plugin's `audiosuite` flag | **Done, two ways:** source grep of all 31 INFOs + runtime assertion in PoC. All selected effects `audiosuite: true` (eq_1band, eq_7band, compressor, expander_gate, de_esser, maximizer, channel_strip, room/plate_reverb, mod_delay, chorus, flanger, phaser, ring_mod, freq_shifter, saturator, lofi, rectifier, subharmonic, pitch_shifter, gain, trim, invert, dc_offset_removal, signal_generator, dither, auto_pan). `false` only: drum_synth, sampler, subtractive_synth (instruments) and `time_shift` — use offline `time_stretch` instead |

**Architecture decision (from review §4):** the Rust Audio Lab Core is a
reusable **library** in our repo (standalone app calls it via its Tauri
backend later; Octavius Studio reuses the same library). Audio samples stay
inside Rust; only commands/metadata/small visualization results cross to
React. Take-list confirmed: `crates/dsp` primary; craft-audio after pinned
verification (done); `crates/time` only if a type is needed; `crates/engine`
reference-only; `crates/playback` deferred; `ui-egui/mix/automation` and
plugin hosts not used v1. Dependency licences are recorded per crate at
adoption (MIT OR Apache-2.0 for SoundCraft/craft-libs; craft-audio's
optional Symphonia fallback is MPL-2.0 — prefer `decode-native` where it
covers the format, and keep the Symphonia feature decision explicit).

**PoC executed:** `poc/audio-lab-poc/` (`cargo run`, first build 12m40s on
this machine; deps incl. symphonia 0.6.1 via craft-audio `decode`).
Synthetic voice fixture (48 kHz mono, 3 s: formant bursts + hiss + sibilance)
→ WAV encode/decode round-trip ✓ → chunked chain EQ7 (HPF 80 Hz, shelves
+2 dB) → de-esser (6 kHz, range 12, thr −30) → compressor (3:1, makeup 3) →
maximizer (ceiling −1 dB; measured peak 0.8913 ≈ −1.0 dBFS ✓) → loudness
−14.32 → −12.27 → gain −3.73 dB → **−16.00 LUFS** ✓ → WAV export
(frames preserved) ✓ → MP3 export + re-decode ✓. All `set_param` calls
accepted; no NaN/Inf. **Not yet proven:** real voice-file quality, peaks
extraction call, long-file streaming, mono/stereo×rate×block-size matrix,
any BUILD-core quality — those are gate steps 4–6 below, in order. Do not
build the full UI before steps 4–6 pass on a real recording.

**Implementation gate (review §6) — status:** 1 pin+fetch ✓ · 2 minimal
core executes ✓ (PoC) · 3 flags/params verified ✓ · 4 craft-audio
decode/peaks/export on a *real* file — decode/encode ✓ on fixture, peaks +
real-file test pending · 5 chunked long-file/streaming — block processing ✓,
length/streaming pending · 6 noise-reduction + click-removal BUILD +
objective/listening tests — not started (critical path) · 7 React UI —
not started · 8 remaining scope — not started.
