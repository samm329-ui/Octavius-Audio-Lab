# Octavius Audio Lab — Technical Deep Dive

Code-level reference for the system as built in this repository
(React UI in `apps/audio-lab-web`, server in `apps/audio-lab-server`,
core in `crates/audio-lab-core`, adopted crates in `crates/soundcraft-dsp`,
`crates/craft-audio`, `crates/craft-media`, `crates/craft-xml`).
Every claim cites the file that implements it. Companion docs:
`PROJECT_SCOPE.md` (product), `TECHNICAL_REQUIREMENTS.md` (plan),
`SOUNDCRAFT_REQUIREMENTS.md` (source mapping), `ADOPTION_AUDIT_REPORT.md`.

---

## 1. Architecture and data flow

```
Browser (React)                         Rust server (127.0.0.1:8787)
─────────────────                       ─────────────────────────────
File / demo fixture ──base64 JSON──▶  POST /api/process
FxState (all controls) ──────────────▶ decode (craft-audio)
                                        manual fill → noise reduce → declick
                                        → hum notch → de-esser → low-cut/tilts
                                        → 10-band cascade → saturation
                                        → compressor → loudness gain
                                        → maximizer → loudness trim loop
Processed WAV (base64) ◀──────────────  peaks (orig+processed), spectrum,
measurements/status ◀─────────────────  LUFS before/after, peak, click count
<audio> playback + WebAudio analyser (VU/PPM metering only, local in browser)
```

- Transport is hand-written std HTTP in `apps/audio-lab-server/src/main.rs`
  (no framework): `POST /api/process`, `GET /api/health`, CORS `*`.
  Audio travels as base64 JSON — simple and local-only; payload cost is
  ~+33% and whole-file (fine for voice clips, wrong for hours-long files).
- The browser never processes samples. It plays the server-rendered WAV.
- Processing is **offline whole-file rendering per parameter commit**
  (debounced 550 ms in `App.tsx` `runProcess`), chunked internally in
  8192-frame blocks with plugin state retained (`audio-lab-core/src/lib.rs`
  `process_chunked`, `cleanup.rs`).

## 2. Our repository code map

| File | Role |
|---|---|
| `apps/audio-lab-web/src/App.tsx` | All screens/state/transport/history/recording/modals/EQ-curve math |
| `apps/audio-lab-web/src/components.tsx` | Knob, LED toggle, Segmented, PresetSelect, EqSlider, VuMeter |
| `apps/audio-lab-web/src/Waveform.tsx` | Waveform + spectrum canvas rendering, seek, manual-region drag |
| `apps/audio-lab-web/src/api.ts` | HTTP client, base64 file/blob helpers |
| `apps/audio-lab-web/src/types.ts` | `FxState`, defaults, factory presets, `ProcessResult` |
| `apps/audio-lab-web/src/styles.css` | Design tokens (light/dark), neumorphic panels, gold LCD |
| `apps/audio-lab-server/src/main.rs` | HTTP server, JSON↔state mapping, stage orchestration, demo fixture, peaks/spectrum extraction |
| `crates/audio-lab-core/src/lib.rs` | Chain builder (verifies `audiosuite`), chunked processor, loudness measure/gain |
| `crates/audio-lab-core/src/cleanup.rs` | **Ours:** noise reduction, declick, hum notch, room-tone fill |
| `crates/soundcraft-dsp/` (adopted) | `biquad.rs`, `meter.rs`, `spectrum.rs`, `offline.rs`, `plugins/*`, `util.rs`, `pan/osc/params` |
| `crates/craft-audio|craft-media|craft-xml/` (adopted) | Decode/encode (WAV/AIFF/FLAC/MP3/AAC/…), demux, peaks |

## 3. Playback subsystem (how audio actually plays)

- Element: one `<audio ref>` in `App.tsx`. Sources are blob URLs:
  original = the user's file (or server-returned fixture WAV), processed =
  server WAV. `listeningProcessed = fx.master && !before` selects which URL
  is loaded (`App.tsx` source-switch effect).
- **Position preservation (fixed in this pass):** before swapping `src`,
  the effect stores `currentTime` in `pendingSeek` and whether it was
  playing in `resumePlay`; `onLoadedMetadata` seeks back and resumes.
  Before this fix, every re-render restarted playback at 0:00.
- **Before/After:** Effects button toggles `fx.master` (whole chain on/off);
  Before/After segmented (Manual panel) toggles `before`. Either way the
  *other* rendered file plays. **Level-match:** when listening to Before
  with `match` on, `volume = clamp(10^((LUFS_after − LUFS_before)/20), 0.05, 1)`
  (sign corrected in Phase 1 — see `docs/PHASE1_CORRECTNESS_REPORT.md`;
  helper `levelMatchGain` in `apps/audio-lab-web/src/levelMatch.ts`)
  (HTMLAudio volume caps at 1.0, so positive makeup gain is not applied —
  known limitation).
- **Meters:** `AudioContext.createMediaElementSource` → `AnalyserNode`
  (fftSize 1024) created once on first Play. A rAF loop computes RMS of the
  time-domain data: VU needle uses `level = clamp(rms × 2.4, 0, 1)` mapped
  −20…+3 dB over a 104° arc (`components.tsx` `VuMeter`); PPM bar uses
  `scaleX(rms × 3.2)`. These are *display* ballistics, not the BS.1770 meter
  (which runs server-side for the numbers that matter).
- Loop = native `audio.loop`. Stop = pause + `currentTime = 0`.
  Seek = click on waveform → `currentTime = frac × duration`.
- **Latency of parameter changes:** state change → 550 ms debounce →
  server renders whole file (3 s demo ≈ well under a second; minutes-long
  files proportionally more) → blob swap at preserved position. There is
  **no crossfade** between old/new renders, so a click/gap can occur at the
  swap instant on long files.

### 3.1 Can effects change "live like a DJ"?

**Today: partially — parameter tweaks re-render and take over playback at
the same position after ~0.5 s + render time.** It feels live for short
clips but is not a realtime DSP graph.

**True live path (designed, not yet built):** the taken `Plugin` trait is
already realtime-shaped — `prepare(sr, max_block, channels)` once,
`process(io, frames)` per block, internal one-pole `Smoother`s on every
parameter (`util.rs:29-103`, 20 ms typical) so knob moves ramp without
zipper noise. A live engine would: (a) stream blocks decode-side in Rust,
(b) run EQ/tilts/de-esser/compressor/saturator/maximizer per block with
state retained, (c) keep the two inherently offline stages offline —
precompute noise-reduction *gain envelope* + click list + manual regions
once, then apply them per block. That is the correct evolution; the
current server chain order already matches it stage-for-stage.

## 4. UI control-by-control (every button, what it does)

### 4.1 Header
| Control | Behaviour |
|---|---|
| `clean` wordmark | Static label |
| BASIC / ADVANCED segmented | `mode` state; Advanced additionally renders Spectrum toggle and the 3-column rack; Basic shows the 4-cell panel. Same `FxState` either way — switching never resets processing |
| Guide | Opens modal dialog (4-step instructions), Close button / click-outside dismisses |
| Support | Opens support modal |
| Dark/Light | Toggles `data-theme` on `<html>`; persisted in `localStorage` (`octavius-audio-lab.theme`) |

### 4.2 Player / transport
| Play/Pause (orange) | Toggles `<audio>`; starts analyser on first use. `Space` shortcut too |
| Stop | Pause + seek 0 |
| Loop | `audio.loop` on/off (aria-pressed state) |
| Effects ON/OFF | Toggles `fx.master`; off = original audio + grey LCD. `B` shortcut |
| Undo / Redo | Over `FxState` snapshots (see §7); disabled when stacks empty |
| Manual clean | Toggles manual mode: opens help panel, waveform becomes crosshair; drag = mark region (seconds), click a mark = delete it, Done/Esc exits. Transport keys unchanged |
| Rec | `getUserMedia` + MediaRecorder; stop → blob becomes the loaded file and processes. Denied permission → honest error status |
| Open file | File picker (audio/video); also drag-and-drop anywhere on the window |
| Zoom − / level / + / Fit | Waveform zoom ×0.5/×2 clamp 1–16; Fit = 1×. Zoom window follows the playhead (see §8) |
| Waveform/Spectrum (Advanced) | Switches canvas renderer |
| Before/After + Before level-match (Manual panel) | Source select + volume compensation (§3) |

Status line text comes from the server result:
`Ready · {dur}s · {kHz} · {ch} · {n} clicks removed · Loudness {before} → {after} LUFS`.

### 4.3 Basic panel
| Noise LED + Strength knob | `nrOn`, `nrStrength` 0–100 (default 85) → server spectral NR strength = v/100 |
| Voice preset strip | ◀/▶ cycle factory+custom presets; centre gold display is an invisible native `<select>` overlay (click = OS dropdown, like the reference). Changing preset copies its 10 gains + lowcut flag and **resets Warmth/Clarity/Air to 0** |
| Clicks / De-esser / Leveler LEDs | `clickOn`, `deessOn`, `levOn` stage toggles |
| Loudness segmented | −14 LUFS (YouTube/Reels) / −16 LUFS (Podcast); also forces `loudOn` |
| download wav | Downloads processed WAV as `{name}-Cleaned.wav`; disabled until a render exists |

### 4.4 Advanced panel
Cleanup column: Noise knob (same state), Clicks Sensitivity knob (0–100,
default 50) + Small/Large segmented, De-esser/Leveler/Hum LEDs, Loudness
segmented, Hum 50/60 Hz segmented. Voice EQ column: Equalizer LED (`eqOn`
gates low-cut/tilts/10-band/saturation server-side), preset strip (§4.3),
Low Cut toggle (80 Hz high-pass; also re-matches preset → Custom detection),
EQ curve canvas (§8), Warmth/Clarity/Air knobs (−6…+6 dB), Saturation LED +
Drive knob (only audible when LED on; server maps Drive% × 0.18 → saturator
drive dB, so the 35% default ≈ 6.3 dB). 10-band column: 10 vertical sliders
(−12…+12 dB, 0.5 steps, double-click resets one band), preset-name input +
Save (stores `c:<name>` user preset in localStorage), Delete (only visible
when a `c:` preset is active), download wav, Save my settings (persist
`FxState` to localStorage), Default (factory reset + clears saved settings).

Knob interaction (all knobs): vertical drag 150 px = full range, roller
indicator sweeps −135°…+135°, ticks every 27°, double-click = default,
arrow keys when focused, `role=slider` with aria values.

## 5. DSP mathematics per stage (server order)

Input is planar f32 `Vec<Vec<f32>>` (`io[channel][frame]`, `soundcraft-dsp`
lib docs). Server order in `apps/audio-lab-server/src/main.rs:process_request`.

### 5.1 Manual fill (`cleanup.rs:fill_regions`)
Region samples replaced by room tone looped from the first 0.5 s of the
document, with 5 ms linear crossfades at both edges:
`out = orig×(1−g) + tone×g`, `g = min(fade_in, fade_out)` ramped 0→1→0.

### 5.2 Noise reduction — ours (`cleanup.rs:noise_reduce`)
STFT: window 2048, hop 512, Hann `w(n)=0.5−0.5cos(2πn/(N−1))`, rustfft.
Profile: average magnitude per bin over the quietest 20% of frames
(auto mode). Per-bin gain: `g = clamp((mag − strength×profile×1.4) / mag, floor, 1)`
with `floor = 1 − 0.92×strength` (residual noise floor so speech doesn't
pump); then 3-bin frequency smoothing and temporal smoothing
`g ← 0.35·g_prev + 0.65·g_smooth`; overlap-add with window-envelope
normalisation. Same gain applied to all channels (image-stable).
Known artefacts: 42 ms window smears transients; musical noise possible at
high strength — strength default 85% is the reference's own default.

### 5.3 Declick — ours (`cleanup.rs:declick`)
Second derivative `d[i] = x[i] − (x[i−1]+x[i+1])/2`. Robust threshold from
the median absolute deviation: flag if `|d[i]| > MAD × (44 − 28×sens)` **and**
`|x[i]| > 3 × localRMS(256-sample block)` (the RMS gate is what rejects
speech curvature; it exists because an early version false-flagged 333
regions on the clean fixture). Flagged clusters expand ±4 samples (Small)
or ±24 (Large) and are repaired by linear interpolation between the
boundary samples. Returns region count (shown in status).

### 5.4 Hum removal — ours (`cleanup.rs:hum_notch`)
Cascade of RBJ notch biquads at 50/60 Hz × harmonics 1–5, Q = 30
(`α = sin(ω₀)/2Q` tiny → very narrow notches ~f/30 wide).

### 5.5 Biquad foundation (taken, `soundcraft-dsp/src/biquad.rs`)
RBJ cookbook, designed in f64, sanitised (f: 1 Hz…0.49·sr, Q: 0.025…100,
gain ±48 dB), normalised by a₀. Core quantities: `ω₀ = 2πf/sr`,
`α = sin(ω₀)/2Q`, `A = 10^(gain/40)`. E.g. Peak:
`b = (1+αA, −2cosω₀, 1−αA)`, `a = (1+α/A, −2cosω₀, 1−α/A)`;
Notch: `b = (1, −2cosω₀, 1)`; shelves add the `2√A·α` term.
Runtime form is transposed direct-form II:
`y = b₀x + z₁; z₁ = b₁x − a₁y + z₂; z₂ = b₂x − a₂y` (`flush()` denormal
protection, non-finite output → reset to 0). Magnitude for curves:
`|H(e^{jω})|² = (nr²+ni²)/(dr²+di²)` in dB (`biquad.rs:102-117`).
Our 10-band cascade = ten Peak sections, Q = 1.41, at
31/63/125/250/500/1k/2k/4k/8k/16k; low-cut = HighPass at 80 Hz;
Warmth = LowShelf 150 Hz, Clarity = Peak 3 kHz, Air = HighShelf 8 kHz
(Q 0.707 shelves / 1.0 peak), all via the same `Coeffs::design`.

### 5.6 De-esser (taken, `plugins/dynamics.rs:335-470`)
Dynamic EQ: high-pass sidechain at `freq` (default 6 kHz) → envelope by
ballistic smoothing `env ← target + (env−target)×coef` with
`coef = exp(−1/(ms·sr/1000))` (`util.rs:29`), attack 0.5 ms / release 60 ms.
Gain reduction `gr = clamp(env_dB − threshold, 0, range)` recomputed every
16 samples; when |Δgr| > 0.05 dB the high-shelf (at 0.8×freq, Q 0.8) is
redesigned to dip by `gr` dB — at rest the shelf is IDENTITY (transparent).
Our UI fixes freq/range/threshold at 6 kHz / 12 dB / −30 dB.

### 5.7 Compressor = Leveler (taken, `plugins/dynamics.rs:13-46,116-127`)
Stereo-linked feed-forward, log domain. Soft-knee gain computer:
slope `s = 1 − 1/R`; if `|over| ≤ knee/2`: `gr = s·(over+knee/2)²/(2·knee)`,
else `gr = s·over` for `over > 0`. Ballistic smoothing with attack/release
coefficients as above; optional sidechain HPF, lookahead delay line
(≤10 ms), makeup gain and mix — both one-pole `Smoother`s (20 ms,
`util.rs:46-104`) so parameter changes ramp instead of zipper-clicking.
Our Leveler preset: thr −20 dB, ratio 3:1, attack 10 ms, release 150 ms,
knee 6 dB, makeup +3 dB. **Note:** a separate Expander/Gate plugin exists
in the crate (`dynamics.rs:203-210`) but is **not wired** in our UI/server
chain yet — gate behaviour currently comes only from NR + manual regions.

### 5.8 Saturator (taken, `plugins/harmonic.rs:97-123`)
Normalised tanh waveshaper: `tb = tanh(bias)`,
`norm = 1/(tanh(drive+bias) − tb)`, `y = (tanh(drive·x + bias) − tb) × norm`
(normalisation keeps full-scale peaks ≈ full-scale). Bias > 0 engages a
10 Hz DC blocker; a one-pole tone low-pass `a = exp(−2πf/sr)` follows;
dry/wet mix and output gain are 20 ms smoothers. Our mapping:
`drive_dB = Drive% × 0.18` (35% → 6.3 dB, the plugin's own default drive).

### 5.9 Loudness (taken meter, `meter.rs:139-396`)
BS.1770/EBU R128 implemented from the spec constants: K-weighting =
high-shelf (f₀ = 1681.974 Hz, +3.9998 dB, Q 0.7072) + high-pass
(f₀ = 38.135 Hz, Q 0.5003), bilinear-prewarped per sample rate.
Energy is accumulated per 100 ms sub-block; momentary = last 4 (400 ms),
short-term = last 30 (3 s); integrated uses the two-stage gate
(absolute −70 LUFS, relative −10 LU) over a 1800-bin histogram
(−70…+20 LUFS). `LUFS = −0.691 + 10·log₁₀(weighted mean-square)`.
True peak: 4-phase × 12-tap windowed-sinc oversampler, coefficients
normalised per phase. Our server: measure → gain = target − measured →
maximizer → re-measure → repeat gain correction until |err| ≤ 0.05 LU
(measured landing: −14.000 / −16.000 LUFS on the fixture).

### 5.10 Maximizer/limiter (taken, `plugins/dynamics.rs:479-599`)
Brickwall: input driven by `−threshold`, output hard-capped at ceiling
(ceiling applies instantly — snapped, not smoothed, so the guarantee
holds). 1.5 ms lookahead: required gain per sample goes through a
monotonic-queue sliding-window minimum, then an equal-length moving
average (ramps gain down *before* the peak, up after), signal delayed by
the lookahead. Measured in PoC: peak 0.8913 ≈ −1.0 dBFS at ceiling −1 dB.

### 5.11 Spectrum (taken, `spectrum.rs:11-29`)
Hann-windowed FFT, magnitude `gain_to_db(norm × 2/(n×0.5))` (Hann coherent
gain 0.5), bins at `k·sr/n`. Server takes the middle 8192 samples of the
processed file and log-resamples 4097 bins → 96 display bins.

## 6. Presets — configuration and mechanics

Factory order (dropdown index): Flat 01, Natural 02, Warm 03, Clear 04,
Radio 05, Podcast 06, Deep Voice 07, Bright/YouTube 08, Phone Call 09,
Remove Boom 10 — gain vectors + lowcut flags in `types.ts`
(`FACTORY_PRESETS`, identical table to `TECHNICAL_REQUIREMENTS.md` §4).
Default state = Natural with gains `[0,0,0,−1.5,−0.5,0,0,0,0,0]`, lowcut on.
Mechanics: choosing a preset copies gains+lowcut and zeroes
Warmth/Clarity/Air (reference behaviour); moving any slider re-matches
against all presets (tolerance 0.01 dB + same lowcut) → otherwise preset
becomes `custom` (display shows CUSTOM, index `--/NN`, matching the
reference's disabled-Custom semantics); Save stores a `c:<name>` preset in
localStorage (shown as `★ name`), Delete appears only for `c:` presets.
Server receives only the final gains array + lowcut — presets are pure
configuration over §5.5, no separate DSP.

## 7. State, history, settings

Single `FxState` (`types.ts`): master, nrOn/nrStrength, clickOn/clickSens/
clickLarge, humOn/humHz, deessOn, levOn, eqOn, lowcut, preset, gains[10],
warmth/clarity/air, satOn/satAmt, loudOn/loudTarget, match, manualRegions.
Defaults = the reference defaults extracted earlier. History: after 800 ms
of edit quiet, the previous committed state is pushed (cap 50) — Undo/Redo
swap whole states and reprocess. Manual regions ride inside `FxState`, so
undo also un-marks regions. Persistence: theme + settings + custom presets
in localStorage keys `octavius-audio-lab.*`.

## 8. Graphs and meters — data provenance

- **Waveform:** server computes 480 min/max peak columns for original and
  processed audio (`peaks_of` in server). Canvas draws processed dark over
  original faint; zoom span = 1/zoom, window auto-centres on playhead;
  manual regions drawn as red diagonal stripes; playhead from
  `audio.currentTime/duration`. The blocky look on the demo is the
  synthetic fixture (sine bursts), not a rendering bug — real speech peaks
  render at the same 480-column resolution.
- **Spectrum view:** single FFT snapshot (§5.11), **not** a scrolling
  spectrogram like the reference — documented deviation, next step is a
  spectrogram column buffer fed per re-render.
- **EQ curve:** browser-side RBJ peaking magnitude sum (same formula as
  §5.5, peaks only — low-cut/tilts/saturation are not drawn into the curve;
  known simplification), drawn over the server spectrum line.
- **VU/PPM:** browser analyser (§3) — display ballistics only; server
  LUFS/peak numbers are authoritative.

## 9. Known UI/UX issues and deviations (honest list)

1. Spectrum = snapshot bars, not spectrogram (above).
2. EQ curve excludes low-cut/tilts/saturation from the drawn response.
3. Level-match can only attenuate (HTMLAudio volume ≤ 1).
4. Parameter changes during playback swap the rendered blob (position now
   preserved) with a possible audible gap on long files; no crossfade.
5. Rec mime (`audio/webm`) decode depends on browser/server codec support;
   failure surfaces as a decode error, not silent success.
6. Whole-file base64 transport: fine for clips, not for hour-long files —
   streaming upload + block processing is the planned scaling path (§3.1).
7. Gate plugin exists in the crate but has no UI/server wiring yet;
   Filter-Curve EQ deferred (TRD §2.2).
8. Brand: layout/colours replicate the reference; wordmark attribution is
   ours ("by Octavius"), per scope §2 (no copied branding).

## 10. Verification performed for this build

- API state matrix: default, −16 target, master-off (exact bypass),
  NR/click-off, preset gains — loudness exact to ±0.001 LU where targeted.
- Browser CDP probes: Ready status, preset cycle (02/10 → 03/10 → back),
  loudness switching in UI (−16.0 shown), De-esser toggle persistence,
  Play/Pause, Guide modal, Advanced switch, Spectrum switch, Dark theme.
- Visual comparison against the captured GFXMentor Basic/Advanced
  screenshots; defects found there (segmented styling, VU geometry,
  label overlaps, curve mapping) fixed and re-screenshotted.
- Production build: `tsc` clean, `vite build` clean (177 kB JS / 57 kB gz).
