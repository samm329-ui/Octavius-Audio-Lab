# Octavius Audio Lab — Technical Requirements & Implementation Plan

Basis documents: `docs/PROJECT_SCOPE.md` (governing scope),
`gfxmentor-clean-extraction/EXTRACTION.md` (GFXMentor Clean as-is UI extraction:
Basic/Advanced layout, dropdown behaviour, defaults, 10 voice presets).

Audacity tree audited: `Assests/audacity-master/audacity-master/`
(version `4.1.0`, unstable/prerelease — `version.cmake:8-10`). Below, paths are
written relative to that tree root, prefixed `AUD/`. The tree has two layers:

- `AUD/au3/` — the Audacity 3 core libraries (`au3/libraries/au3-*`) and legacy
  wx effect wrappers (`au3/src/effects/`).
- `AUD/src/` — the Audacity 4 Qt/QML shell. Its effect DSP cores live in
  `AUD/src/effects/builtin_collection/<effect>/`, built on the `au3-effects`
  `StatefulEffect` interface.

**Decision from the audit:** take the AU4 `builtin_collection` effect cores +
the `au3/libraries` infrastructure they sit on. Do **not** take the legacy
`AUD/au3/src/effects/*` wx wrappers (UI dialogs, ShuttleGui, preview panels),
the Qt views/viewmodels, or any app-shell code. Our UI is React; our host
replaces Audacity's Project/WaveTrack plumbing with our own segment store.

---

## 1. System architecture

```
React/TypeScript UI (ours, all controls/visualisation/state)
        │  JSON commands + params (FxState), progress events, peaks/results
        ▼
Bridge client (ours, TypeScript)  ──stdio JSON-lines──▶  DSP host process (C++, ours)
        ▲                                                       │ rehosts taken cores
        └── events: progress %, loudness, peaks, errors        ▼
                                              Internal audio document (float32 segments)
                                              Decode ──▶ Chain render ──▶ Preview cache
                                                              │
                                                              └──▶ Export render (WAV)
```

- The browser/React layer never processes samples. It sends parameters, receives
  progress/peaks/measurements, and plays back host-rendered preview audio.
- The DSP host is a long-running native helper process. In Octavius Studio it will
  be launched/managed by the existing Tauri shell — the shell only spawns and
  talks to it; no DSP lives in Rust and none in TypeScript.
- One host, one chain, one `FxState`. Basic and Advanced are two views over the
  same state (Advanced exposes every parameter; Basic exposes the moved subset,
  exactly as GFXMentor relocates the same components).

## 2. Audacity audit — files we take, per feature

### 2.1 Infrastructure taken from `au3/libraries`

| File(s) | Role in our host |
|---|---|
| `au3/libraries/au3-effects/StatefulEffect.h/.cpp`, `StatefulPerTrackEffect.*`, `EffectBase.*`, `PerTrackEffect.*`, `EffectPlugin.*` | Effect instance lifecycle + parameter system (`EffectParameter` name/default/min/max) that every taken core uses |
| `au3/libraries/au3-effects/MixAndRender.*` | Block-processing/mixdown glue pattern for the chain runner |
| `au3/libraries/au3-math/Biquad.h/.cpp` | Biquad sections: low-cut, shelves, notch (hum), tilts |
| `au3/libraries/au3-math/EBUR128.h/.cpp` | BS.1770 integrated loudness measurement (LUFS) |
| `au3/libraries/au3-math/Resample.*`, `SampleFormat.*`, `InterpolateAudio.*`, `Gain.h`, `Dither.*` | Sample-format conversion, resampling for export, repair interpolation, gain |
| `au3/libraries/au3-math/Reverb_libSoX.h` | Reverb DSP used by the reverb core |
| `au3/libraries/au3-fft/FFT.*`, `RealFFTf.*`, `Spectrum.*`, `PowerSpectrumGetter.*` (+ `thirdparty/pffft`) | FFT for noise-reduction worker, spectrum view, EQ-curve analysis |
| `au3/libraries/au3-wave-track-fft/TrackSpectrumTransformer.*` | Spectrum data for the Spectrum view |
| `au3/libraries/au3-dynamic-range-processor/CompressorProcessor.*`, `SimpleCompressor/` | Compressor/limiter DSP core + envelope/meter providers |
| `au3/libraries/au3-time-and-pitch/StaffPadTimeAndPitch.*`, `TimeAndPitchInterface.*`, `FormantShifter.*` | Pitch/tempo quality changer (pitch-drop echo style, tempo) |
| `au3/libraries/au3-mounted` — n/a | — |
| `au3/libraries/au3-clip-processing/ClipFades.*`, `AudioSegmentSampleView.*` | Fade-in/out and crossfade joins for manual repair |
| `au3/libraries/au3-import-export/Import.*`, `ImportPlugin.*`, `Export.*`, `ExportPlugin.*`, `ImportExport.*` (non-UI parts) | Format decode/encode registry |
| `au3/libraries/au3-file-formats/FileFormats.*`, `au3/src/import/MultiFormatReader.*`, `FormatClassifier.*` | Container sniffing/decoding incl. video audio extraction |
| `au3/libraries/au3-mixer/Mix.*`, `DownmixSource.*` | Mono/stereo mixdown to the internal document (phase 2) |
| `au3/libraries/au3-audio-io/AudioIO.*`, `RingBuffer.h` | Record/playback engine (take for the Rec path; decision gate §7) |

Not taken: `au3/src/effects/*` (wx editors/panels/dialogs, `EffectPreview`,
`ShuttleGui` widgets), `src/effects/builtin/**` Qt views, `src/appshell/`,
`au3wrap/`, menus/toolbars/preferences, cloud modules. Parameter *values*
declared in `*settingspecs.*`/`*viewmodel.*` are transcribed into our preset
schema; the Qt/wx classes are not.

### 2.2 Effect cores taken (AU4 `builtin_collection`)

| Our feature | Taken files | Key parameters (from the effect headers) |
|---|---|---|
| Noise reduction + profile | `src/effects/builtin_collection/noisereduction/noisereductioneffect.h/.cpp` — `NoiseReductionEffect`, inner `Worker`, `Statistics` profile means | Sensitivity 0.01–24 (default 6), Frequency Smoothing Bands 0–12 (6), Noise Gain 0–48 dB (6), Choice Reduce/Leave-residue; window 2048, Hann/Hann default |
| Click removal | `clickremoval/clickremovaleffect.h/.cpp` | Threshold, Width (headers lines 69/72) — mapped to Sensitivity + Small/Large |
| Repair (manual clean) | `repair/repaireffect.h/.cpp` | Selection interpolation/repeat repair core |
| 10-band graphic EQ | `graphiceq/graphiceq.*`, `graphiceqbandsmodel.*`, `equalizationbandsliders.*`; `equalization_common/equalizationenvelopeutils.*`; `au3/libraries/au3-builtin-effects/Equalization{Base,Filter,Parameters,Curves,CurvesList}.*` | 10 gains −12…+12 dB at 31/63/125/250/500/1k/2k/4k/8k/16k (host-generated sliders `#geq0..9` pattern) |
| Filter Curve EQ | `filtercurveeq/filtercurveeq.*`, `filtercurvemodel.*` | Free-curve biquad fitting over `EqualizationFilter` |
| Voice EQ helpers | `basstreble/basstrebleeffect.*` (+ `au3-builtin-effects/BassTrebleBase.*`) | Bass/treble tilts → Warmth/Air mapping |
| Low-cut / notch / HP / LP | `au3/libraries/au3-builtin-effects/ScienFilterBase.*` (filter types incl. notch, HP, LP) over `au3-math/Biquad` | Low-cut at 80 Hz; hum notch 50/60 Hz + harmonics chain |
| Compressor | `dynamics/compressor/compressoreffect.*`, `compressorsettingspecs.*` over `au3-dynamic-range-processor/CompressorProcessor.*` + `au3-builtin-effects/CompressorInstance.*` | Threshold/ratio/attack/release/makeup (settingspecs) |
| Limiter | `dynamics/limiter/limitereffect.*`, `limitersettingspecs.*` | Ceiling, soft knee; also the loudness true-peak guard |
| Legacy compressor | `legacycompressor/*` | **Deferred** — only if a preset needs its curve |
| Loudness normalization | `loudness/normalizeloudnesseffect.*` (`LUFSLevel`, `RMSLevel`, `StereoInd`, `DualMono`, `NormalizeTo`) + `au3/src/effects/Loudness.cpp` measurement glue + `au3-math/EBUR128` | Targets −14 / −16 LUFS |
| Normalize / Amplify | `normalize/normalizeeffect.*` (PeakLevel, RemoveDC), `amplify/amplifyeffect.*` (Ratio, Clipping) | Input trim, DC removal, headroom gain |
| Reverb | `reverb/reverbeffect.*`, `reverbsettingspecs.*` (RoomSize, PreDelay, Reverberance, HfDamping, ToneLow/High, Wet/Dry, StereoWidth, WetOnly) over `au3-math/Reverb_libSoX.h` | Creative + Echo-Throw tail |
| Echo | `echo/echoeffect.*`, `echosettingspecs.*` (+ `au3-builtin-effects/EchoBase.*`) | Delay/feedback — Echo Throw core |
| Distortion (saturation) | `distortion/distortioneffect.*`, `distortionsettingspecs.*` (+ `DistortionBase.*`) | Waveshaping subset mapped to Saturation Drive |
| Phaser / Wahwah | `phaser/phasereffect.*`, `wahwah/wahwaheffect.*` (+ `PhaserBase.*`, `WahWahBase.*`) | Creative phase 2 |
| Change pitch / sliding stretch | `changepitch/changepitcheffect.*`, `slidingstretch/slidingstretcheffect.*` (+ `au3-time-and-pitch`) | Pitch-drop echo style; speed/tempo |
| Fades / Reverse / Invert | `fade/fadeeffect.*`, `reverse/reverseeffect.*`, `invert/inverteffect.*` | Manual-clean joins, creative |
| Truncate silence | `truncatesilence/truncatesilenceeffect.*` (+ `TruncSilenceBase.*`) | Pause/breath handling inside Leveler workflow |
| Auto duck | `autoduck/autoduckeffect.*` | Deferred (sidechain workflow) |
| Paulstretch, DTMF/tone/noise generators | `paulstretch/*`, `tonegen/*`, `noisegen/*`, `dtmfgen/*` | Deferred except noise-burst generator core for Whoosh (from `noisegen`/`Noise.h` family) |

### 2.3 Features Audacity does not contain — built by us over taken cores

| Feature | Our implementation |
|---|---|
| De-esser | Own small core: sibilance band detector (Biquad band-pass + envelope) driving gain reduction into `au3-dynamic-range-processor` |
| Leveler / breath control | Workflow preset over taken Compressor + `TruncSilence` pause-gain logic |
| Noise gate | Downward gain stage reusing the DRP envelope machinery + `TruncSilenceBase` |
| Hum workflow UI/state | 50/60 Hz choice → chain of `ScienFilterBase` notches (fundamental + harmonics) |
| Whoosh-in | Own workflow: word-boundary detection (energy/onset over peaks), inserted pause, noise-burst envelope (generator core), Amount/Style/Speed params from the GFXMentor extraction |
| Echo Throw | Own workflow over taken Echo + Reverb + pitch core: styles Dramatic/Telephone/Pitch-drop/Tape, Repeats/Volume/Tone/Pitch params, Full-mix/Effect-only export |
| Waveform peaks, meters, true-peak | Own host code (min/max column peaks; peak/RMS metering; oversampled true-peak) feeding the UI |
| Voice presets (10) | Configuration only — gain vectors + low-cut flag + suggested chain toggles (§4) |

## 3. Canonical processing pipeline

Internal document: float32, de-interleaved channels, source sample rate kept.
Processing is offline, stage-sequential, with per-stage dirty flags so a knob
change re-renders only from the earliest dirty stage.

```
DECODE ─▶ DC/trim ─▶ MANUAL REPAIR ─▶ NOISE PROFILE ─▶ NOISE REDUCE ─▶ CLICK RM
      ─▶ HUM NOTCH ─▶ DE-ESS ─▶ GATE/PAUSES ─▶ VOICE EQ (low-cut→preset gains→
      tilts→saturation) ─▶ 10-BAND (same gains object) ─▶ LEVELER (comp)
      ─▶ LIMITER ─▶ LOUDNESS (measure→gain→true-peak guard) ─▶ CREATIVE INSERT
      (whoosh / echo-throw at word) ─▶ PREVIEW CACHE ─▶ EXPORT
```

Stage requirements:

1. **Decode.** MultiFormatReader-style sniffing; WAV/MP3/M4A decode, MP4/MOV audio
   extraction. Video files remember duration — export WAV length must equal video
   length exactly (sample-accurate) for re-sync in an editor.
2. **DC/trim.** `Normalize`/RemoveDC + Amplify headroom, on by default, light.
3. **Manual repair.** Selections marked in the UI are replaced (room-tone fill with
   short fades via `ClipFades`, or Repair-core interpolation) before auto stages.
   Repaired regions are stored as document segments, not baked into the source.
4. **Noise profile/reduce.** Profile pass computes per-band means (`Statistics`);
   Reduce applies sensitivity/gain/smoothing. Our Strength 0–100 maps onto
   Sensitivity + Noise Gain (mapping table fixed in the preset schema, §5).
5. **Click removal.** Threshold/Width from Sensitivity + Small/Large; removed-click
   markers returned to the UI (red lines on the waveform).
6. **Hum.** Notch chain at 50 or 60 Hz fundamental + harmonics, behind the Hum toggle.
7. **De-ess, gate/pauses.** §2.3 cores.
8. **Voice EQ.** Low-cut (80 Hz HP) → preset 10-band gains → Warmth/Clarity/Air
   tilts (Biquad shelves mapped from −6…+6) → Saturation (distortion subset,
   Drive 0–100, recommended 20–40 for speech). Curve canvas draws before/after
   response from the same biquad coefficients.
9. **Dynamics.** Leveler = compressor preset; Limiter ceiling guards peaks.
10. **Loudness.** EBUR128 integrated measurement → gain to target (−14 YouTube/
    Reels, −16 Podcast) → re-measure → true-peak guard via limiter. Output readout
    shows final LUFS + peak dB (peak red at 0 dB).
11. **Creative insert.** Whoosh/Echo-Throw rendered at the detected word with the
    extracted parameters; export mode Full-mix or Effect-only.
12. **Before/After.** Bypass = original document; level-match compensates the
    integrated-loudness difference. Undo/redo = `FxState` snapshot stack (host-side
    history copies parameters + dirty-stage index, not audio).

## 4. Voice presets (configuration over taken EQ)

Bands 31/63/125/250/500/1k/2k/4k/8k/16k, gains in dB (from the GFXMentor
extraction; these are *reference tunings to re-voice*, stored as our own preset data):

| Preset | Gains | Low-cut |
|---|---|---|
| Flat | 0 0 0 0 0 0 0 0 0 0 | off |
| Natural | 0 0 0 −1.5 −0.5 0 0 0 0 0 | on |
| Warm | 0 2 4 1 −2 0 0 −1 −2 −3 | on |
| Clear | 0 0 −1 −3 −1.5 0 2 4 3 3 | on |
| Radio | −6 −2 3 0 −3 0 4 6 2 0 | on |
| Podcast | 0 1 3 1 −3 −1 1 3 2 1 | on |
| Deep Voice | 0 3 5 2 −2 −1 0 0 0 −1 | off |
| Bright/YouTube | 0 0 −1 −3 −1 0 0 2 4 6 | on |
| Phone Call | −15 −15 −15 −9 2 8 10 4 −12 −15 | on |
| Remove Boom | 0 −4 −6 −4 0 0 0 0 0 0 | on |

Rules: moving any 10-band slider detaches the preset to `Custom` (gain-match
detection); user presets save as `★ name`; prev/next cycles factory + user presets.

## 5. Parameter state (single source of truth)

`FxState` mirrors the extracted reference defaults; Basic and Advanced bind to
the same object:

```jsonc
{ "master": true,
  "nr":   { "on": true,  "mode": "ai|profile", "str": 85, "area": "auto|manual" },
  "click":{ "on": true,  "sens": 50, "size": "large|small" },
  "hum":  { "on": true,  "hz": 50 },
  "deess":{ "on": true }, "lev": { "on": true },
  "eq":   { "on": true, "preset": "natural", "gains": [..10..], "lowcut": true,
            "warmth": 0, "clarity": 0, "air": 0 },
  "sat":  { "on": false, "amt": 35 },
  "loud": { "on": true, "target": -14 },
  "ab": "after", "match": true }
```

All ranges/defaults for taken cores are transcribed from their `EffectParameter`
declarations (e.g. noise sensitivity 0.01–24 default 6) into
`packages/audio-presets/parameter-schema.json` during integration — the schema
is the contract between UI controls and host calls.

## 6. Host integration work (the only C++ we write)

Audacity cores are written against `WaveTrack`/`EffectOutputTracks`/project
types, so they are **not** drop-in compilable. Host work, in order:

1. **Segment adapter:** minimal WideSampleSequence-compatible source over our
   float32 segments implementing the block-read surface `StatefulEffect`
   processors use; project/history types replaced by our document + parameter
   snapshots. Where a core's inner worker is buffer-based (noise Worker, DRP,
   Biquad paths), call it directly and skip the track plumbing entirely.
2. **CMake host target:** compile only the taken libraries' non-UI files
   (exclude `*Editor`, `*Panel`, `*Dialog`, `ProgressUI`, wx widget files);
   replace `TranslatableString`/i18n entry points with plain-string shims.
3. **Chain runner:** stage scheduler with dirty flags, progress + cancellation,
   rendered-preview cache files, peaks computation for the UI.
4. **Bridge:** stdio JSON-lines protocol —
   `load{path}` `render{state}` `measure{}` `peaks{zoom}` `export{state,path,mode}`
   `cancel{}` → events `progress{stage,pct}` `done{…}` `error{…}`.
5. **Record path (gate):** try taken `au3-audio-io/AudioIO` headless; if its
   project coupling blocks that, record via a minimal PortAudio loop in the host
   instead. Playback in phase 1 uses the host-rendered preview cache through the
   same device path; the browser never plays raw document audio.

## 7. Phased implementation

| Phase | Deliverable | Exit criterion |
|---|---|---|
| P0 Audit | This document | File map + pipeline frozen |
| P1 Host skeleton | Bridge + chain runner with Amplify/Silence/Normalize cores; React shell with Play/Stop/Loop over rendered cache | Load a WAV, render, play, export via protocol |
| P2 Workspace | Decode (incl. video extraction), waveform + spectrum views, zoom/selection, meters, before/after, undo/redo | Inspect + audition any file |
| P3 Cleanup | Noise profile/reduce, click removal, hum notch, de-ess, gate, manual repair | Sample voice cleans without artefacts (§8 tests) |
| P4 Voice/EQ | Presets (§4), low-cut, tilts, saturation, 10-band + Filter Curve, custom presets | Flat preset = null render; curves match coefficients |
| P5 Dynamics/loudness | Leveler, limiter, EBUR128 targets −14/−16, true-peak guard | Sample measures −14.0 ±0.2 LUFS at export |
| P6 Creative + record | Whoosh-in, Echo Throw (4 styles), fades/reverse, mic recording, full export modes | Word effect lands sample-accurately; video-length WAV |
| P7 Validation | Golden-file tests (§8), long-file stability, performance pass | §8 checklist green |
| Stage 2 | Same UI package + host inside Octavius Studio (editor passes clip asset, host returns processed asset) | No second implementation |

## 8. Verification (objective audio tests)

- **Null test:** Flat preset + all stages bypassed ⇒ output bit-identical to input.
- **EQ response test:** swept measurement of each preset vs its gain vector (±0.5 dB per band).
- **Loudness test:** known programme material lands on −14/−16 LUFS target ±0.2 LU; true peak ≤ −1 dBTP after guard.
- **Click test:** reference file with planted clicks — detection count reported to UI matches removed count.
- **Noise test:** fixed hiss/noise fixture — SNR improvement measured, no musical-noise blowup at Strength 85.
- **Length test:** video import ⇒ exported WAV duration == video duration (samples).
- **State test:** Basic↔Advanced switching never resets `FxState`; saved settings reload identically.

## 9. Non-functional requirements

- Offline render with progress + cancel; knob changes debounce (render on release,
  live label while dragging) and re-render from the earliest dirty stage only.
- Long recordings processed in blocks/segments — memory O(segments), never whole-file
  copies per parameter change.
- Deterministic: same input + same `FxState` ⇒ identical output bytes.
- Mono and stereo documents; source sample rate preserved end-to-end.
- Non-destructive: source segments immutable; all edits are parameters + segment ops.

## 10. Risks and mitigations

- **Track coupling in cores** (`EqualizationBase.h` includes `WaveTrack.h`, etc.):
  mitigated by the §6 segment adapter / direct-worker calls, budgeted as the main
  host work — do not underestimate it.
- **Legacy wx layer confusion:** `au3/src/effects/*` looks like the feature list
  but is UI only; the audit map above (AU4 `builtin_collection` + bases) is authoritative.
- **Version drift:** audited tree is 4.1.0-unstable; pin the audited commit/tree by
  copying taken files into `vendor/audacity/` with a manifest (path → our module)
  before P1, and diff against upstream only deliberately.
- **Missing features (de-ess, whoosh):** small own cores per §2.3, kept inside the
  host so the UI/bridge protocol stays uniform.
