# Octavius Audio Lab — Complete Audacity Audit

Source audited: `Assests/audacity-master/audacity-master/` (local copy in this
workspace). Identity: Audacity **4.1.0**, unstable/prerelease channel
(`version.cmake:8-24`). This is a complete map of the tree — every subsystem,
what it does, how it works internally, which files implement it, and where it
would feed Octavius Audio Lab. Appendix A/B are generated directly from the
tree (every `.cpp/.h/.qml/.ny` file), so nothing below relies on memory of
upstream Audacity 3.x.

Counts measured in this tree: `au3/libraries` 931 C++ files, `au3/src` 735,
`src` (AU4) 1659 C++ + 393 QML. Caveats: `muse/` is empty and `muse_deps/` is
empty (framework submodule not present in this zip); `thirdparty/` is mostly
placeholder stubs (`lv2sdk`, `pffft`, `vst3` = 1 file each; `portmixer` has 20).
There is no `.git` in the copy — it is a tarball-style snapshot.

---

## 1. Architecture at a glance

```
AUD/src/            Audacity 4 Qt/QML shell (app, projectscene, trackedit,
  │                 playback, record, spectrogram, AU4 effects, importexport)
  │  au3wrap bridge (AUD/src/au3wrap, AUD/src/au3audio)
  ▼
AUD/au3/libraries/  AU3 core libraries (au3-project, au3-wave-track, au3-effects,
  │                 au3-builtin-effects, au3-audio-io, au3-mixer, au3-fft,
  │                 au3-math, au3-import-export, plugin hosts, UI support…)
  ▼
AUD/au3/src/        AU3 application glue (legacy wx effect wrappers/editors,
                    import/export dialogs, menus, toolbars, widgets, prefs)
AUD/au3/modules/    Loadable modules (ffmpeg import/export, AUP, command-line
                    export, Nyquist, scripting pipe, track UI)
AUD/share/, AUD/au3/resources/   Nyquist plug-ins + runtime, EQ curve defaults,
                    icons, workspaces, locale
AUD/muse/, AUD/thirdparty/       Framework + bundled deps (absent/stub in this copy)
```

The same audio core (`au3`) serves two shells: the legacy wx shell
(`au3/src`, still present) and the AU4 Qt shell (`src/`). Where both exist,
the AU4 side is authoritative for effects DSP (see §5).

## 2. AU4 shell — `AUD/src/` subsystem by subsystem

Sizes are C++ file counts measured in this tree.

| Dir | Files | What it is / how it works | Octavius verdict |
|---|---|---|---|
| `app` | 16 | Application entry/main, startup, single-instance handling. Boots the Muse module system, then shows the shell. | Skip (shell only) |
| `appshell` | 75 | Top window chrome, menus, dialogs, first-launch/sign-in pages (QML + C++ models). Pure presentation. | Skip |
| `context` | 19 | Muse-style context/current-project service: who owns the open project, selection dispatch. | Concept only (host state) |
| `project` | 91 | AU4 project lifecycle: open/save/recent, project metadata, load/save orchestration over `au3wrap`. | Concept only (document lifecycle) |
| `projectscene` | 248 | The timeline scene: tracks/clips painting, playhead, zoom, selection overlays — Audacity 4's copy of the AU3 TrackPanel, rebuilt in QML/C++. Largest UI area. | Concept only (waveform view behaviour) |
| `trackedit` | 129 | Track/clip **model + commands**: clip ops (split/trim/move), track ops, undo/redo plumbing on AU4 objects backed by AU3 tracks. | Concept only (document model) |
| `playback` | 73 | Player service: play/stop/loop state, position, meters model. Drives `au3audio`. | Concept only (transport/meter behaviour) |
| `record` | 55 | Recording service: device selection, record arm/state, punch-in/out flow into `au3audio`/AudioIO capture. | Concept only (Rec flow) |
| `spectrogram` | 95 | Spectrogram view + settings (FFT size, windows, colour schemes), painting from `au3-wave-track-fft` data. | Concept only (spectrum view) |
| `effects` | 413 | AU4 effects: `builtin_collection` DSP cores (§5), `builtin` Qt view registration, `effects_base` execution glue, `extensions`, and plugin-host wrappers (VST/VST3/LV2/AudioUnit/Nyquist/VAMP) re-exporting AU3 hosts. | **Take cores** (§5/TRD) |
| `importexport` | 84 | AU4 import/export dialogs + format orchestration over `au3-import-export` and the `mod-ffmpeg` module. | Concept only (format flow) |
| `au3wrap` | 38 | AU3↔AU4 bridge: wraps AU3 project/tracks/clips as AU4 objects; every AU4 effect/playback call crosses here. | Skip (Qt-specific bridge) |
| `au3audio` | 31 | AU4 audio engine adapter: playback/record plumbing, mixer feed, device IO via AU3 `AudioIO`. | Concept only (§6 flows) |
| `audio` | 16 | Muse audio-service glue (AU4 framework audio abstraction). | Skip |
| `automation` | 9 | Muse automation service hookup. | Skip |
| `extensions` | 15 | Module extension points (external effect/module loading surface). | Skip |
| `macromanager` | 57 | Macro commands: record/replay chains of commands (scripted effect batches) with preview. | Concept only (batch render idea) |
| `preferences` | 35 | AU4 preferences pages/services over AU3 prefs. | Skip |
| `projectrecovery` | 38 | Crash recovery: autosave journals, project repairer (note: unrelated `projectrepairer` ≠ audio Repair effect). | Skip |
| `au3cloud` | 39 | Audio.com cloud upload/download project sync. | Skip |
| `musehub` | 11 | MuseHub integration surface. | Skip |
| `shared` | 14 | Shared AU4 types/utilities across modules. | Skip |
| `spectrogram` | (above) | — | — |
| `stubs` | 26 | Test stub implementations of Muse interfaces. | Skip |
| `testing` | 1 | AU4 test harness entry. | Skip |
| `uicomponents` | 26 | Reusable Qt widgets (knobs/sliders analogues in QML). | Concept only (control behaviour) |
| `usageinfo` | 5 | Telemetry/usage reporting consent + send. | Skip |

## 3. AU3 core libraries — `AUD/au3/libraries/` (84 libraries)

Grouped by function. File-level detail for every library is in Appendix B.

### 3.1 Project, track and clip model
`au3-project` (project object, attached objects), `au3-project-rate`,
`au3-project-file-io` (`.aup3` SQLite save/load), `au3-project-history` +
`au3-transactions` (undo stack: history snapshots are full project-state copies
suspended/resumed per edit via `ProjectHistory`), `au3-xml` (project XML),
`au3-sqlite-helpers`, `au3-tags` (ID3/metadata), `au3-track`,
`au3-track-selection`, `au3-sample-track`, `au3-wave-track` (**the audio
store**: `WaveClip` = sequence of blocks + envelopes + cut lines; `Sequence`
block files on disk/memory), `au3-playable-track`, `au3-label-track`,
`au3-time-track` (tempo map), `au3-note-track` (MIDI), `au3-snapping`
(time snap points), `au3-time-frequency-selection`, `au3-viewport`,
`au3-screen-geometry`.
**How it works:** a project owns tracks; a WaveTrack owns WaveClips; each clip
owns a Sequence of sampled blocks with sample-format conversion on read
(`au3-math/SampleFormat`). Edits never mutate the sequence in place — copies
are pushed to history. **Octavius:** concept only (document = our segments;
undo = parameter snapshots, TRD §3.12). Nothing taken directly except
`au3-clip-processing` (below).

### 3.2 Audio engine (IO, mixing, graph)
`au3-audio-devices` (device enumeration), `au3-audio-io` (`AudioIO`:
PortAudio driver, `PlaybackSchedule`, `RingBuffer`, capture routing — the
realtime callback pulls mixed samples and pushes recorded ones),
`au3-mixer` (`MixerSource`/`WideSampleSequence` reading tracks,
`DownmixSource`/`DownmixStage`, `EffectStage` = realtime-effect insertion,
`Envelope`), `au3-audio-graph` (node graph types), `au3-audio-unit` (AU
wrapper types), `au3-channel` (channel helpers), `au3-file-formats`,
`au3-files`.
**How playback works:** PlaybackSchedule asks the Mixer for N frames; Mixer
pulls wide sequences from each track, applies envelopes + realtime effects
(`EffectStage`), downmixes; AudioIO's callback writes to the device through a
ring buffer. Recording reverses it into WaveTrack appends.
**Octavius:** take `AudioIO`/`RingBuffer` only if the §6/TRD gate passes;
mixer concepts inform our preview render. Playback in phase 1 = host-rendered
cache, not this engine.

### 3.3 Effects framework and DSP libraries
`au3-effects` (the framework: `Effect`/`StatefulEffect`/`PerTrackEffect`
lifecycles, `EffectManager`, `EffectOutputTracks` copy-on-apply machinery,
`MixAndRender`), `au3-builtin-effects` (DSP `*Base` classes: BassTreble,
ChangePitch/Speed/Tempo, CompressorInstance, Distortion, Echo, Equalization
+ curves/parameters, FindClipping, LegacyCompressor, Phaser, PlotSpectrum,
Repeat, SBSMS, ScienFilter, Silence, SoundTouch, ToneGen, TruncSilence,
WahWah, TwoPassSimpleMono), `au3-dynamic-range-processor`
(`CompressorProcessor`, `SimpleCompressor/`, meter value providers — the
modern compressor/limiter core), `au3-fft` (`FFT`, `RealFFTf`, `Spectrum`,
`PowerSpectrumGetter`, `SpectrumAnalyst`), `au3-math` (`Biquad`, `EBUR128`,
`Resample`, `Reverb_libSoX`, `InterpolateAudio`, `Dither`, `SampleFormat`,
`Matrix`, `Gain`), `au3-time-and-pitch` (`StaffPadTimeAndPitch`,
`TimeAndPitchInterface`, `FormantShifter`, SpeedChangers incl. SBSMS),
`au3-clip-processing` (`ClipFades`, segment views, clip graph),
`au3-wave-track-fft` (`TrackSpectrumTransformer`), `au3-command-parameters`
(parameter serialization), `au3-realtime-effects` (realtime stack hosting).
**How an effect runs:** `EffectManager` instantiates the effect, makes
copy tracks (`EffectOutputTracks`), the effect's `Process()` iterates blocks
through `PerTrackEffect`/`StatefulEffect` accessors, results are committed
and a history snapshot taken. Parameters are declared as
`EffectParameter{name, default, min, max}` bound to setting fields.
**Octavius:** **take** — this is the reuse core (TRD §2.1–2.2).

### 3.4 Plugin hosts
`au3-vst`, `au3-vst3`, `au3-lv2`, `au3-ladspa`, `au3-audio-unit` (host parts),
plus Nyquist (`au3-nyquist-effects/NyquistBase`) and VAMP host code under
`au3/src/effects/vamp`. Each host loads third-party binaries in-process and
wraps them as AU3 effects.
**Octavius:** skip for Audio Lab v1 (our effects are the taken builtin cores);
host pattern noted for a possible later plugin slot.

### 3.5 Import/export
`au3-import-export` (`Import`/`Export` plugin registries, progress listeners —
non-UI parts), `au3-export-ui`, `au3-file-formats` (format capability
registry), and the loadable modules in §4 (`mod-ffmpeg` etc.).
**How it works:** import plugins claim a file by extension/sniff, decode into
WaveTracks; export mixes down (`au3-mixer`) then an export plugin writes the
format (libsndfile native formats; FFmpeg via module).
**Octavius:** take the registry/decode core pieces per TRD §2.1.

### 3.6 UI support (wx era)
`au3-basic-ui` (message boxes/progress abstractions), `au3-shuttlegui`
(dialog layout), `au3-wx-init`, `au3-wx-wrappers`, `au3-theme` +
`au3-theme-resources`, `au3-graphics`, `au3-menus`, `au3-preferences` +
`au3-preference-pages`, `au3-numeric-formats` (time/sample format strings).
**Octavius:** skip all — replaced by React.

### 3.7 Platform/services
`au3-components` (component/plugin registration), `au3-registries`,
`au3-module-manager` (loadable modules), `au3-concurrency` (threading/task
helpers), `au3-crypto`, `au3-network-manager`, `au3-cloud-audiocom`,
`au3-musehub`, `au3-ipc` (single-instance IPC), `au3-url-schemes`,
`au3-breakpad-configurer`/`au3-crashpad-configurer`, `au3-sentry-reporting`,
`au3-strings`/`au3-string-utils` (TranslatableString — the i18n type the
effects framework uses), `au3-utility`, `au3-uuid`, `au3-exceptions`,
`au3-audacity-application-logic`.
**Octavius:** take only what the effects framework needs to compile
(strings shims may be replaced with plain strings in the host — TRD §6).

## 4. AU3 application layer and loadable modules

### 4.1 `AUD/au3/src/` (735 C++ files)
- `effects/` — legacy wx wrappers for every builtin effect (class per effect,
  e.g. `EffectClickRemoval : ClickRemovalBase, StatefulEffectUIServices`),
  *editors/panels/dialogs* (Compressor/Limiter/Equalization/EQ-curve UI,
  meters panels, `EffectPreview`, `EffectEditor`, preset dialog), the
  registry (`RegisterBuiltinEffects.cpp`), and plugin-host subdirs
  `audiounits/ ladspa/ lv2/ nyquist/ vamp/ VST/ VST3/`.
  **Verdict:** skip the files; the `*Base` DSP classes they wrap are in §5.
- `import/` — `MultiFormatReader`, `FormatClassifier`, `ImportRaw` +
  raw-audio guessing, `SpecPowerMeter`. Take reader/classifier concepts.
- `export/` — export dialogs/options panels. Skip.
- `menus/`, `toolbars/` (transport, meter, tools, selection toolbars),
  `tracks/` (track UI), `widgets/` (wx custom controls), `prefs/`
  (preference pages), `commands/` (scriptable batch commands:
  get-info/select/import/export/effect commands — the macro/scripting surface),
  `update/` (update checker). Skip, except reading `commands/` as the
  reference list of user-level operations.

### 4.2 `AUD/au3/modules/` (loadable modules)
- `import-export/mod-ffmpeg/` — FFmpeg import/export with a **runtime-resolved**
  FFmpeg API (`lib-ffmpeg-support/`: per-version generated single headers
  2.3.6→9.0.0, `FFmpegAPIResolver`, `FifoBuffer`) — no link-time FFmpeg needed.
  This is how MP4/MOV audio extraction works. **Take concept/files** for video decode.
- `import-export/mod-aup/` — legacy `.aup` project import. Skip.
- `import-export/mod-cl/` — command-line export. Skip.
- `etc/mod-null/` — null module stub. Skip.
- `nyquist/`, `scripting/` (mod-script-pipe: FIFO command pipe — external
  control of a running Audacity), `track-ui/` — see Appendix B file lists.
  Nyquist/scripting: defer.

## 5. Effects — complete catalogue

Three layers exist. (a) **AU4 cores** in `src/effects/builtin_collection/`
— the DSP implementations paired with AU4 views. (b) **`au3-builtin-effects`
`*Base` classes** — DSP bases shared by AU3 wrappers and some AU4 effects.
(c) **Legacy** `au3/src/effects/` wx wrappers + editors around (b).
Appendix A lists every file in all three layers plus the Nyquist plug-ins.
Highlights of how the layers compose:

- **Noise Reduction:** AU4 core `noisereduction/noisereductioneffect.*`
  (settings in the header itself: Sensitivity, Frequency Smoothing Bands,
  Noise Gain, Reduce/Residue; inner `Worker` + `Statistics` profile).
  Legacy wrapper `au3/src/effects/NoiseReduction.*` is wx UI over it.
- **Dynamics:** AU4 `dynamics/compressor|limiter` over
  `au3-dynamic-range-processor/CompressorProcessor` +
  `au3-builtin-effects/CompressorInstance`; `legacycompressor` kept for compat.
- **EQ family:** `graphiceq` (10-band sliders model), `filtercurveeq`
  (curve), `equalization_common` (envelope utils) over
  `Equalization{Base,Filter,Parameters,Curves}`; `basstreble` tilts;
  `ScienFilterBase` = classic scientific filters (LP/HP/BP/notch/peaking).
- **Generators:** `tonegen` (tone/chirp), `noisegen`, `silencegen`,
  `dtmfgen` — deferred except noise bursts for Whoosh.
- **Time/pitch:** `changepitch`, `slidingstretch`, `paulstretch` over
  `au3-time-and-pitch` (StaffPad/SBSMS/SoundTouch bases).
- **Not present anywhere in this tree:** a de-esser, a noise gate effect
  (gate exists only as the Nyquist plug-in `share/nyquist-plug-ins/noisegate.ny`),
  loudness *measurement* UI (measurement lives in the Loudness effect +
  `EBUR128`), Whoosh/Echo-Throw (no such effect — §2.3 of the TRD builds them).

## 6. End-to-end flows (how the pieces move)

1. **Startup:** `src/app` main → Muse modules init (`src/appshell`) → AU3
   libraries initialise via `au3wrap` → builtin effects registered
   (`RegisterBuiltinEffects` / AU4 `builtincollectionloader`) → modules loaded
   (`au3-module-manager`: ffmpeg, nyquist, script pipe…).
2. **Open project/file:** `src/project` → `au3wrap` loads AU3 project
   (SQLite `.aup3` via `au3-project-file-io`, or import via
   `au3-import-export`/`MultiFormatReader`/`mod-ffmpeg`) → WaveTracks/Sequences
   materialise → `trackedit` models + `projectscene` paint.
3. **Playback:** AU4 `playback` state → `au3audio`/`au3-audio-io` schedule →
   `au3-mixer` pulls `WideSampleSequence` per track, applies envelopes and
   realtime `EffectStage`s, downmixes → `AudioIO` ring buffer → device.
4. **Recording:** `src/record` → `AudioIO` capture routing → ring buffer →
   appended to a WaveClip sequence (punch-in/out replaces ranges).
5. **Apply effect:** AU4 `effects_base` or legacy `EffectManager` instantiates
   the taken core → `EffectOutputTracks` copies target tracks → core
   `Process()` transforms blocks → commit + `ProjectHistory` snapshot (undo).
6. **Export:** mixdown (`au3-mixer`) → export plugin (native libsndfile
   formats, or `mod-ffmpeg` for compressed/video containers) → file + tags.
7. **Spectrum view:** `au3-wave-track-fft` computes per-clip FFT
   (`au3-fft/SpectrumAnalyst`) → `src/spectrogram` paints; Plot Spectrum
   analysis (`PlotSpectrumBase`) is the numeric counterpart.

## 7. Resources, data files, build

- `au3/resources/EQDefaultCurves.xml` — factory EQ curves (reference data for
  our Filter Curve presets); `EffectsMenuDefaults.xml` — menu grouping;
  `icons/`, `workspaces/`, `locale/` (translations), `testflowscripts/`.
- `share/nyquist-plug-ins/*.ny` — standalone Nyquist effect scripts
  (adjustable-fade, clipfix, crossfades, delay, highpass, lowpass, notch,
  noisegate, legacy-limiter, pluck, …; full list in Appendix A) +
  `share/nyquist-runtime/` (XLISP runtime). Deferred: needs the Nyquist engine.
- `help/` — manual sources. `brand/` — logos. `docs/` — dev docs.
- Build: CMake (`CMakeLists.txt`, `CMakePresets.json`, `SetupConfigure.cmake`),
  `buildscripts/` CI, `muse/` framework (empty in this copy), `thirdparty/`
  mostly submodule stubs except `portmixer` (20 files, mixer backend glue).
  AU3 library CMake targets are the integration surface for our host build
  (TRD §6) — GUI files must be excluded per-library.

## 8. Octavius mapping summary

| Audacity area | Verdict |
|---|---|
| `src/effects/builtin_collection` cores + `au3-builtin-effects` bases | **Take** (TRD §2.2) |
| `au3-effects`, `au3-math`, `au3-fft`, `au3-dynamic-range-processor`, `au3-time-and-pitch`, `au3-clip-processing`, `au3-wave-track-fft` | **Take** (TRD §2.1) |
| `au3-import-export` core, `au3-file-formats`, `mod-ffmpeg`, `au3/src/import` reader | **Take** (decode/export) |
| `au3-audio-io` AudioIO/RingBuffer | Take behind gate (TRD §6.5) |
| `au3-project*`, `au3-wave-track`, `au3-track*`, history/transactions | Concept only (own document model) |
| `au3-mixer`, `au3-audio-graph/devices` | Concept only (preview mixdown) |
| Plugin hosts (VST/VST3/LV2/LADSPA/AU/VAMP), Nyquist engine + plug-ins | Defer/skip v1 |
| AU4 shell (`src/**` minus effect cores), AU3 wx UI (`au3/src/**` UI, `au3-shuttlegui`, theme…) | Skip |
| Cloud, musehub, telemetry, crash reporting, update, scripting pipe, macros UI | Skip |
| `EQDefaultCurves.xml`, Nyquist `.ny` ideas, `commands/` operation list | Reference data |

---

## Appendix A — Effects catalogue (generated from this tree)

### A.1 AU4 builtin effect cores — `src/effects/builtin_collection/`

One folder per effect. `*effect.cpp/h` = DSP core; `*settingspecs.*` = parameter definitions; `*viewmodel.*` = Qt view glue (not taken).

- **amplify**: `amplify/amplifyeffect.cpp`, `amplify/amplifyeffect.h`, `amplify/AmplifyView.qml`, `amplify/amplifyviewmodel.cpp`, `amplify/amplifyviewmodel.h`
- **autoduck**: `autoduck/autoduckeffect.cpp`, `autoduck/autoduckeffect.h`, `autoduck/AutoDuckGraph.qml`, `autoduck/AutoDuckView.qml`, `autoduck/autoduckviewmodel.cpp`, `autoduck/autoduckviewmodel.h`
- **basstreble**: `basstreble/basstrebleeffect.cpp`, `basstreble/basstrebleeffect.h`, `basstreble/BassTrebleView.qml`, `basstreble/basstrebleviewmodel.cpp`, `basstreble/basstrebleviewmodel.h`
- **builtineffectscollectionmodule.cpp**: `builtineffectscollectionmodule.cpp`
- **builtineffectscollectionmodule.h**: `builtineffectscollectionmodule.h`
- **changepitch**: `changepitch/changepitcheffect.cpp`, `changepitch/changepitcheffect.h`, `changepitch/ChangePitchView.qml`, `changepitch/changepitchviewmodel.cpp`, `changepitch/changepitchviewmodel.h`
- **clickremoval**: `clickremoval/clickremovaleffect.cpp`, `clickremoval/clickremovaleffect.h`, `clickremoval/ClickRemovalView.qml`, `clickremoval/clickremovalviewmodel.cpp`, `clickremoval/clickremovalviewmodel.h`
- **common**: `common/builtineffectsettingmodel.cpp`, `common/builtineffectsettingmodel.h`, `common/generatoreffect.cpp`, `common/generatoreffect.h`, `common/generatoreffectmodel.cpp`, `common/generatoreffectmodel.h`, `common/measureunits.h`, `common/params.h`, `common/settingaccess.h`, `common/settingspecmodel.h`, `common/valuewarper/valuewarper.cpp`, `common/valuewarper/valuewarper.h`, `common/valuewarper/valuewarpertypes.h`, `common/valuewarper/warpingtransformer.cpp`, `common/valuewarper/warpingtransformer.h`
- **distortion**: `distortion/distortioneffect.cpp`, `distortion/distortioneffect.h`, `distortion/distortionsettingspecs.cpp`, `distortion/distortionsettingspecs.h`, `distortion/DistortionView.qml`, `distortion/distortionviewmodel.cpp`, `distortion/distortionviewmodel.h`
- **dtmfgen**: `dtmfgen/dtmfgenerator.cpp`, `dtmfgen/dtmfgenerator.h`, `dtmfgen/DtmfView.qml`, `dtmfgen/dtmfviewmodel.cpp`, `dtmfgen/dtmfviewmodel.h`
- **dynamics**: `dynamics/compressor/CompressionCurve.qml`, `dynamics/compressor/CompressionCurvePainter.qml`, `dynamics/compressor/compressoreffect.cpp`, `dynamics/compressor/compressoreffect.h`, `dynamics/compressor/compressorsettingspecs.cpp`, `dynamics/compressor/compressorsettingspecs.h`, `dynamics/compressor/CompressorView.qml`, `dynamics/compressor/compressorviewmodel.cpp`, `dynamics/compressor/compressorviewmodel.h`, `dynamics/dynamicseffectsmacros.h`, `dynamics/limiter/limitereffect.cpp`, `dynamics/limiter/limitereffect.h`, `dynamics/limiter/limitersettingspecs.cpp`, `dynamics/limiter/limitersettingspecs.h`, `dynamics/limiter/LimiterView.qml`, `dynamics/limiter/limiterviewmodel.cpp`, `dynamics/limiter/limiterviewmodel.h`, `dynamics/timeline/abstractdynamicseffectinstancemodel.cpp`, `dynamics/timeline/abstractdynamicseffectinstancemodel.h`, `dynamics/timeline/ClipIndicator.qml`, `dynamics/timeline/DynamicsPanel.qml`, `dynamics/timeline/dynamicsplaystatemodel.cpp`, `dynamics/timeline/dynamicsplaystatemodel.h`, `dynamics/timeline/dynamicstimeline.cpp`, `dynamics/timeline/dynamicstimeline.h`, `dynamics/timeline/dynamicstimelinetypes.h`, `dynamics/timeline/meters/abstractdbmetermodel.cpp`, `dynamics/timeline/meters/abstractdbmetermodel.h`, `dynamics/timeline/meters/compressiondbmetermodel.cpp`, `dynamics/timeline/meters/compressiondbmetermodel.h`, `dynamics/timeline/meters/DynamicsMeter.qml`, `dynamics/timeline/meters/outputdbmetermodel.cpp`, `dynamics/timeline/meters/outputdbmetermodel.h`, `dynamics/timeline/painters/abstractsequencepainter.cpp`, `dynamics/timeline/painters/abstractsequencepainter.h`, `dynamics/timeline/painters/areasequencepainter.cpp`, `dynamics/timeline/painters/areasequencepainter.h`, `dynamics/timeline/painters/linesequencepainter.cpp`, `dynamics/timeline/painters/linesequencepainter.h`, `dynamics/timeline/stopwatch.cpp`, `dynamics/timeline/stopwatch.h`, `dynamics/timeline/timelinesourcemodel.cpp`, `dynamics/timeline/timelinesourcemodel.h`
- **echo**: `echo/echoeffect.cpp`, `echo/echoeffect.h`, `echo/echosettingspecs.cpp`, `echo/echosettingspecs.h`, `echo/EchoView.qml`
- **equalization_common**: `equalization_common/equalizationenvelopeutils.cpp`, `equalization_common/equalizationenvelopeutils.h`
- **fade**: `fade/fadeeffect.cpp`, `fade/fadeeffect.h`
- **filtercurveeq**: `filtercurveeq/filtercurveeq.cpp`, `filtercurveeq/filtercurveeq.h`, `filtercurveeq/FilterCurveEqTooltip.qml`, `filtercurveeq/FilterCurveEqView.qml`, `filtercurveeq/filtercurveeqviewmodel.cpp`, `filtercurveeq/filtercurveeqviewmodel.h`, `filtercurveeq/filtercurvemodel.cpp`, `filtercurveeq/filtercurvemodel.h`
- **graphiceq**: `graphiceq/equalizationbandsliders.cpp`, `graphiceq/equalizationbandsliders.h`, `graphiceq/graphiceq.cpp`, `graphiceq/graphiceq.h`, `graphiceq/graphiceqbandsmodel.cpp`, `graphiceq/graphiceqbandsmodel.h`, `graphiceq/GraphicEqBoard.qml`, `graphiceq/GraphicEqFader.qml`, `graphiceq/GraphicEqFaderHandle.qml`, `graphiceq/GraphicEqGridLines.qml`, `graphiceq/GraphicEqView.qml`, `graphiceq/graphiceqviewmodel.cpp`, `graphiceq/graphiceqviewmodel.h`
- **internal**: `internal/builtincollectionloader.cpp`, `internal/builtincollectionloader.h`, `internal/builtinviewlauncher.cpp`, `internal/builtinviewlauncher.h`
- **invert**: `invert/inverteffect.cpp`, `invert/inverteffect.h`
- **legacycompressor**: `legacycompressor/legacycompressoreffect.cpp`, `legacycompressor/legacycompressoreffect.h`, `legacycompressor/legacycompressorsettingspecs.cpp`, `legacycompressor/legacycompressorsettingspecs.h`, `legacycompressor/LegacyCompressorView.qml`, `legacycompressor/legacycompressorviewmodel.cpp`, `legacycompressor/legacycompressorviewmodel.h`
- **loudness**: `loudness/normalizeloudnesseffect.cpp`, `loudness/normalizeloudnesseffect.h`, `loudness/NormalizeLoudnessView.qml`, `loudness/normalizeloudnessviewmodel.cpp`, `loudness/normalizeloudnessviewmodel.h`
- **noisegen**: `noisegen/noisegenerator.cpp`, `noisegen/noisegenerator.h`, `noisegen/NoiseView.qml`, `noisegen/noiseviewmodel.cpp`, `noisegen/noiseviewmodel.h`
- **noisereduction**: `noisereduction/noisereductioneffect.cpp`, `noisereduction/noisereductioneffect.h`, `noisereduction/NoiseReductionSlider.qml`, `noisereduction/NoiseReductionView.qml`, `noisereduction/noisereductionviewmodel.cpp`, `noisereduction/noisereductionviewmodel.h`
- **normalize**: `normalize/normalizeeffect.cpp`, `normalize/normalizeeffect.h`, `normalize/NormalizeView.qml`, `normalize/normalizeviewmodel.cpp`, `normalize/normalizeviewmodel.h`
- **paulstretch**: `paulstretch/paulstretcheffect.cpp`, `paulstretch/paulstretcheffect.h`, `paulstretch/PaulstretchView.qml`, `paulstretch/paulstretchviewmodel.cpp`, `paulstretch/paulstretchviewmodel.h`
- **phaser**: `phaser/phasereffect.cpp`, `phaser/phasereffect.h`, `phaser/phasersettingspecs.cpp`, `phaser/phasersettingspecs.h`, `phaser/PhaserView.qml`
- **qml**: `qml/Audacity/BuiltinEffectsCollection/BigParameterKnob.qml`, `qml/Audacity/BuiltinEffectsCollection/DynamicsEffectBase.qml`, `qml/Audacity/BuiltinEffectsCollection/ParameterKnob.qml`, `qml/Audacity/BuiltinEffectsCollection/SettingKnob.qml`, `qml/Audacity/BuiltinEffectsCollection/SliderWithTextInput.qml`
- **removedcoffset**: `removedcoffset/removedcoffseteffect.cpp`, `removedcoffset/removedcoffseteffect.h`
- **repair**: `repair/repaireffect.cpp`, `repair/repaireffect.h`
- **reverb**: `reverb/reverbeffect.cpp`, `reverb/reverbeffect.h`, `reverb/reverbsettingspecs.cpp`, `reverb/reverbsettingspecs.h`, `reverb/ReverbView.qml`
- **reverse**: `reverse/reverseeffect.cpp`, `reverse/reverseeffect.h`
- **silencegen**: `silencegen/silencegenerator.cpp`, `silencegen/silencegenerator.h`, `silencegen/SilenceView.qml`, `silencegen/silenceviewmodel.h`
- **slidingstretch**: `slidingstretch/SlidingStretchCard.qml`, `slidingstretch/slidingstretcheffect.cpp`, `slidingstretch/slidingstretcheffect.h`, `slidingstretch/SlidingStretchPitchControls.qml`, `slidingstretch/slidingstretchsettingspecs.cpp`, `slidingstretch/slidingstretchsettingspecs.h`, `slidingstretch/SlidingStretchTempoControls.qml`, `slidingstretch/SlidingStretchView.qml`, `slidingstretch/slidingstretchviewmodel.cpp`, `slidingstretch/slidingstretchviewmodel.h`
- **tests**: `tests/DynamicRangeProcessorHistory_tests.cpp`, `tests/environment.cpp`, `tests/settingaccess_tests.cpp`
- **tonegen**: `tonegen/chirpeffect.cpp`, `tonegen/chirpeffect.h`, `tonegen/ChirpView.qml`, `tonegen/toneeffect.cpp`, `tonegen/toneeffect.h`, `tonegen/ToneView.qml`, `tonegen/toneviewmodel.cpp`, `tonegen/toneviewmodel.h`
- **truncatesilence**: `truncatesilence/truncatesilenceeffect.cpp`, `truncatesilence/truncatesilenceeffect.h`, `truncatesilence/TruncateSilenceView.qml`, `truncatesilence/truncatesilenceviewmodel.cpp`, `truncatesilence/truncatesilenceviewmodel.h`
- **wahwah**: `wahwah/wahwaheffect.cpp`, `wahwah/wahwaheffect.h`, `wahwah/wahwahsettingspecs.cpp`, `wahwah/wahwahsettingspecs.h`, `wahwah/WahWahView.qml`

### A.2 AU3 builtin DSP bases — `au3/libraries/au3-builtin-effects/`

- `au3/libraries/au3-builtin-effects/BassTrebleBase.cpp`
- `au3/libraries/au3-builtin-effects/BassTrebleBase.h`
- `au3/libraries/au3-builtin-effects/ChangePitchBase.cpp`
- `au3/libraries/au3-builtin-effects/ChangePitchBase.h`
- `au3/libraries/au3-builtin-effects/ChangeSpeedBase.cpp`
- `au3/libraries/au3-builtin-effects/ChangeSpeedBase.h`
- `au3/libraries/au3-builtin-effects/ChangeTempoBase.cpp`
- `au3/libraries/au3-builtin-effects/ChangeTempoBase.h`
- `au3/libraries/au3-builtin-effects/CompressorInstance.cpp`
- `au3/libraries/au3-builtin-effects/CompressorInstance.h`
- `au3/libraries/au3-builtin-effects/ContrastBase.cpp`
- `au3/libraries/au3-builtin-effects/ContrastBase.h`
- `au3/libraries/au3-builtin-effects/DistortionBase.cpp`
- `au3/libraries/au3-builtin-effects/DistortionBase.h`
- `au3/libraries/au3-builtin-effects/EchoBase.cpp`
- `au3/libraries/au3-builtin-effects/EchoBase.h`
- `au3/libraries/au3-builtin-effects/EqualizationBase.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationBase.h`
- `au3/libraries/au3-builtin-effects/EqualizationCurves.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationCurves.h`
- `au3/libraries/au3-builtin-effects/EqualizationCurvesList.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationCurvesList.h`
- `au3/libraries/au3-builtin-effects/EqualizationFilter.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationFilter.h`
- `au3/libraries/au3-builtin-effects/EqualizationParameters.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationParameters.h`
- `au3/libraries/au3-builtin-effects/FindClippingBase.cpp`
- `au3/libraries/au3-builtin-effects/FindClippingBase.h`
- `au3/libraries/au3-builtin-effects/Generator.cpp`
- `au3/libraries/au3-builtin-effects/Generator.h`
- `au3/libraries/au3-builtin-effects/LegacyCompressorBase.cpp`
- `au3/libraries/au3-builtin-effects/LegacyCompressorBase.h`
- `au3/libraries/au3-builtin-effects/PhaserBase.cpp`
- `au3/libraries/au3-builtin-effects/PhaserBase.h`
- `au3/libraries/au3-builtin-effects/PlotSpectrumBase.cpp`
- `au3/libraries/au3-builtin-effects/PlotSpectrumBase.h`
- `au3/libraries/au3-builtin-effects/RepeatBase.cpp`
- `au3/libraries/au3-builtin-effects/RepeatBase.h`
- `au3/libraries/au3-builtin-effects/SBSMSBase.cpp`
- `au3/libraries/au3-builtin-effects/SBSMSBase.h`
- `au3/libraries/au3-builtin-effects/ScienFilterBase.cpp`
- `au3/libraries/au3-builtin-effects/ScienFilterBase.h`
- `au3/libraries/au3-builtin-effects/SilenceBase.cpp`
- `au3/libraries/au3-builtin-effects/SilenceBase.h`
- `au3/libraries/au3-builtin-effects/SoundTouchBase.cpp`
- `au3/libraries/au3-builtin-effects/SoundTouchBase.h`
- `au3/libraries/au3-builtin-effects/ToneGenBase.cpp`
- `au3/libraries/au3-builtin-effects/ToneGenBase.h`
- `au3/libraries/au3-builtin-effects/TruncSilenceBase.cpp`
- `au3/libraries/au3-builtin-effects/TruncSilenceBase.h`
- `au3/libraries/au3-builtin-effects/TwoPassSimpleMono.cpp`
- `au3/libraries/au3-builtin-effects/TwoPassSimpleMono.h`
- `au3/libraries/au3-builtin-effects/WahWahBase.cpp`
- `au3/libraries/au3-builtin-effects/WahWahBase.h`

### A.3 Legacy AU3 effect wrappers/editors — `au3/src/effects/` (wx UI layer, not taken)

- **(root)**: `Amplify.cpp`, `Amplify.h`, `BasicEffectUIServices.cpp`, `BasicEffectUIServices.h`, `BassTreble.cpp`, `BassTreble.h`, `ChangePitch.cpp`, `ChangePitch.h`, `ChangeSpeed.cpp`, `ChangeSpeed.h`, `ChangeTempo.cpp`, `ChangeTempo.h`, `ClickRemoval.cpp`, `ClickRemoval.h`, `ClipIndicatorPanel.cpp`, `ClipIndicatorPanel.h`, `CompressionMeterPanel.cpp`, `CompressionMeterPanel.h`, `CompressorEditor.cpp`, `CompressorEditor.h`, `Contrast.cpp`, `Contrast.h`, `Distortion.cpp`, `Distortion.h`, `DtmfGen.cpp`, `DtmfGen.h`, `DynamicRangeProcessorEditor.cpp`, `DynamicRangeProcessorEditor.h`, `DynamicRangeProcessorEffectUtils.cpp`, `DynamicRangeProcessorEffectUtils.h`, `DynamicRangeProcessorHistoryPanel.cpp`, `DynamicRangeProcessorHistoryPanel.h`, `DynamicRangeProcessorPanelCommon.cpp`, `DynamicRangeProcessorPanelCommon.h`, `DynamicRangeProcessorTransferFunctionPanel.cpp`, `DynamicRangeProcessorTransferFunctionPanel.h`, `Echo.cpp`, `Echo.h`, `EffectEditor.cpp`, `EffectEditor.h`, `EffectPresetDialog.cpp`, `EffectPresetDialog.h`, `EffectPreview.cpp`, `EffectPreview.h`, `EffectUI.cpp`, `EffectUI.h`, `EffectUIServices.cpp`, `EffectUIServices.h`, `Equalization.cpp`, `Equalization.h`, `EqualizationCurvesDialog.cpp`, `EqualizationCurvesDialog.h`, `EqualizationPanel.cpp`, `EqualizationPanel.h`, `EqualizationUI.cpp`, `EqualizationUI.h`, `FindClipping.cpp`, `FindClipping.h`, `LegacyCompressor.cpp`, `LegacyCompressor.h`, `Limiter.cpp`, `Limiter.h`, `LimiterEditor.cpp`, `LimiterEditor.h`, `Loudness.cpp`, `Loudness.h`, `Noise.cpp`, `Noise.h`, `NoiseReduction.cpp`, `NoiseReduction.h`, `Normalize.cpp`, `Normalize.h`, `Phaser.cpp`, `Phaser.h`, `RealtimeEffectStateUI.cpp`, `RealtimeEffectStateUI.h`, `RegisterBuiltinEffects.cpp`, `RegisterBuiltinEffects.h`, `Repeat.cpp`, `Repeat.h`, `Reverb.cpp`, `Reverb.h`, `ScienFilter.cpp`, `ScienFilter.h`, `ScoreAlignDialog.cpp`, `ScoreAlignDialog.h`, `Silence.cpp`, `Silence.h`, `StatefulEffectUIServices.cpp`, `StatefulEffectUIServices.h`, `StatelessPerTrackEffect.cpp`, `StatelessPerTrackEffect.h`, `ToneGen.cpp`, `ToneGen.h`, `TruncSilence.cpp`, `TruncSilence.h`, `Wahwah.cpp`, `Wahwah.h`
- **VST**: `VST/VSTControl.h`, `VST/VSTControlGTK.cpp`, `VST/VSTControlGTK.h`, `VST/VSTControlMSW.cpp`, `VST/VSTControlMSW.h`, `VST/VSTControlOSX.h`, `VST/VSTEditor.cpp`, `VST/VSTEditor.h`, `VST/VSTEffect.cpp`, `VST/VSTEffect.h`, `VST/VSTEffectOptionsDialog.cpp`, `VST/VSTEffectOptionsDialog.h`
- **VST3**: `VST3/internal/PlugFrame.cpp`, `VST3/internal/PlugFrame.h`, `VST3/internal/x11/PlugFrame.cpp`, `VST3/internal/x11/PlugFrame.h`, `VST3/internal/x11/RunLoop.cpp`, `VST3/internal/x11/RunLoop.h`, `VST3/internal/x11/SocketWindow.cpp`, `VST3/internal/x11/SocketWindow.h`, `VST3/VST3Editor.cpp`, `VST3/VST3Editor.h`, `VST3/VST3Effect.cpp`, `VST3/VST3Effect.h`, `VST3/VST3OptionsDialog.cpp`, `VST3/VST3OptionsDialog.h`, `VST3/VST3ParametersWindow.cpp`, `VST3/VST3ParametersWindow.h`
- **audiounits**: `audiounits/AUControl.h`, `audiounits/AudioUnitEditor.cpp`, `audiounits/AudioUnitEditor.h`, `audiounits/AudioUnitEffect.cpp`, `audiounits/AudioUnitEffect.h`, `audiounits/AudioUnitEffectOptionsDialog.cpp`, `audiounits/AudioUnitEffectOptionsDialog.h`
- **ladspa**: `ladspa/LadspaEditor.cpp`, `ladspa/LadspaEditor.h`, `ladspa/LadspaEffect.cpp`, `ladspa/LadspaEffect.h`, `ladspa/LadspaEffectOptionsDialog.cpp`, `ladspa/LadspaEffectOptionsDialog.h`
- **lv2**: `lv2/LV2Editor.cpp`, `lv2/LV2Editor.h`, `lv2/LV2Effect.cpp`, `lv2/LV2Effect.h`, `lv2/LV2EffectMeter.cpp`, `lv2/LV2EffectMeter.h`, `lv2/LV2PreferencesDialog.cpp`, `lv2/LV2PreferencesDialog.h`, `lv2/NativeWindow.h`
- **nyquist**: `nyquist/Nyquist.cpp`, `nyquist/Nyquist.h`
- **vamp**: `vamp/LoadVamp.cpp`, `vamp/LoadVamp.h`, `vamp/VampEffect.cpp`, `vamp/VampEffect.h`

### A.4 Nyquist plug-in scripts — `AUD/share/nyquist-plug-ins/`

- `ShelfFilter.ny`
- `SpectralEditMulti.ny`
- `SpectralEditParametricEQ.ny`
- `SpectralEditShelves.ny`
- `StudioFadeOut.ny`
- `adjustable-fade.ny`
- `beat.ny`
- `clipfix.ny`
- `crossfadeclips.ny`
- `crossfadetracks.ny`
- `delay.ny`
- `equalabel.ny`
- `highpass.ny`
- `label-sounds.ny`
- `legacy-limiter.ny`
- `lowpass.ny`
- `noisegate.ny`
- `notch.ny`
- `nyquist-plug-in-installer.ny`
- `pluck.ny`
- `rhythmtrack.ny`
- `rissetdrum.ny`
- `rms.ny`
- `sample-data-export.ny`
- `sample-data-import.ny`
- `spectral-delete.ny`
- `tremolo.ny`
- `vocoder.ny`


## Appendix B — Complete source inventory (generated from this tree)

#### B.1 `au3/libraries/` — every AU3 core library, file by file

### au3/libraries (grouped)

931 source files (`.cpp/.h/.qml/.ny`) under `au3/libraries/`.

<details><summary><b>au3/libraries/au3-audacity-application-logic</b> — 3 files</summary>

- `au3/libraries/au3-audacity-application-logic/AudacityApplicationLogic.cpp`
- `au3/libraries/au3-audacity-application-logic/AudacityApplicationLogic.h`
- `au3/libraries/au3-audacity-application-logic/AudacityApplicationLogicTypes.h`

</details>

<details><summary><b>au3/libraries/au3-audio-devices</b> — 11 files</summary>

- `au3/libraries/au3-audio-devices/AudioIOBase.cpp`
- `au3/libraries/au3-audio-devices/AudioIOBase.h`
- `au3/libraries/au3-audio-devices/DeviceChange.cpp`
- `au3/libraries/au3-audio-devices/DeviceChange.h`
- `au3/libraries/au3-audio-devices/DeviceManager.cpp`
- `au3/libraries/au3-audio-devices/DeviceManager.h`
- `au3/libraries/au3-audio-devices/IMeterSender.h`
- `au3/libraries/au3-audio-devices/InterleavedSpeedChanger.cpp`
- `au3/libraries/au3-audio-devices/InterleavedSpeedChanger.h`
- `au3/libraries/au3-audio-devices/VarispeedDevice.cpp`
- `au3/libraries/au3-audio-devices/VarispeedDevice.h`

</details>

<details><summary><b>au3/libraries/au3-audio-graph</b> — 10 files</summary>

- `au3/libraries/au3-audio-graph/AudioGraphBuffers.cpp`
- `au3/libraries/au3-audio-graph/AudioGraphBuffers.h`
- `au3/libraries/au3-audio-graph/AudioGraphChannel.cpp`
- `au3/libraries/au3-audio-graph/AudioGraphChannel.h`
- `au3/libraries/au3-audio-graph/AudioGraphSink.cpp`
- `au3/libraries/au3-audio-graph/AudioGraphSink.h`
- `au3/libraries/au3-audio-graph/AudioGraphSource.cpp`
- `au3/libraries/au3-audio-graph/AudioGraphSource.h`
- `au3/libraries/au3-audio-graph/AudioGraphTask.cpp`
- `au3/libraries/au3-audio-graph/AudioGraphTask.h`

</details>

<details><summary><b>au3/libraries/au3-audio-io</b> — 15 files</summary>

- `au3/libraries/au3-audio-io/AudioIO.cpp`
- `au3/libraries/au3-audio-io/AudioIO.h`
- `au3/libraries/au3-audio-io/AudioIOExt.cpp`
- `au3/libraries/au3-audio-io/AudioIOExt.h`
- `au3/libraries/au3-audio-io/AudioIOListener.cpp`
- `au3/libraries/au3-audio-io/AudioIOListener.h`
- `au3/libraries/au3-audio-io/CaptureRouting.cpp`
- `au3/libraries/au3-audio-io/CaptureRouting.h`
- `au3/libraries/au3-audio-io/PlaybackQueueDepth.h`
- `au3/libraries/au3-audio-io/PlaybackSchedule.cpp`
- `au3/libraries/au3-audio-io/PlaybackSchedule.h`
- `au3/libraries/au3-audio-io/ProjectAudioIO.cpp`
- `au3/libraries/au3-audio-io/ProjectAudioIO.h`
- `au3/libraries/au3-audio-io/RingBuffer.cpp`
- `au3/libraries/au3-audio-io/RingBuffer.h`

</details>

<details><summary><b>au3/libraries/au3-audio-unit</b> — 10 files</summary>

- `au3/libraries/au3-audio-unit/AudioUnitEffectBase.cpp`
- `au3/libraries/au3-audio-unit/AudioUnitEffectBase.h`
- `au3/libraries/au3-audio-unit/AudioUnitEffectsModule.cpp`
- `au3/libraries/au3-audio-unit/AudioUnitEffectsModule.h`
- `au3/libraries/au3-audio-unit/AudioUnitInstance.cpp`
- `au3/libraries/au3-audio-unit/AudioUnitInstance.h`
- `au3/libraries/au3-audio-unit/AudioUnitUtils.cpp`
- `au3/libraries/au3-audio-unit/AudioUnitUtils.h`
- `au3/libraries/au3-audio-unit/AudioUnitWrapper.cpp`
- `au3/libraries/au3-audio-unit/AudioUnitWrapper.h`

</details>

<details><summary><b>au3/libraries/au3-basic-ui</b> — 3 files</summary>

- `au3/libraries/au3-basic-ui/BasicUI.cpp`
- `au3/libraries/au3-basic-ui/BasicUI.h`
- `au3/libraries/au3-basic-ui/BasicUIPoint.h`

</details>

<details><summary><b>au3/libraries/au3-breakpad-configurer</b> — 6 files</summary>

- `au3/libraries/au3-breakpad-configurer/BreakpadConfigurer.cpp`
- `au3/libraries/au3-breakpad-configurer/BreakpadConfigurer.h`
- `au3/libraries/au3-breakpad-configurer/internal/unix/CrashReportContext.cpp`
- `au3/libraries/au3-breakpad-configurer/internal/unix/CrashReportContext.h`
- `au3/libraries/au3-breakpad-configurer/internal/win32/CrashReportContext.cpp`
- `au3/libraries/au3-breakpad-configurer/internal/win32/CrashReportContext.h`

</details>

<details><summary><b>au3/libraries/au3-builtin-effects</b> — 54 files</summary>

- `au3/libraries/au3-builtin-effects/BassTrebleBase.cpp`
- `au3/libraries/au3-builtin-effects/BassTrebleBase.h`
- `au3/libraries/au3-builtin-effects/ChangePitchBase.cpp`
- `au3/libraries/au3-builtin-effects/ChangePitchBase.h`
- `au3/libraries/au3-builtin-effects/ChangeSpeedBase.cpp`
- `au3/libraries/au3-builtin-effects/ChangeSpeedBase.h`
- `au3/libraries/au3-builtin-effects/ChangeTempoBase.cpp`
- `au3/libraries/au3-builtin-effects/ChangeTempoBase.h`
- `au3/libraries/au3-builtin-effects/CompressorInstance.cpp`
- `au3/libraries/au3-builtin-effects/CompressorInstance.h`
- `au3/libraries/au3-builtin-effects/ContrastBase.cpp`
- `au3/libraries/au3-builtin-effects/ContrastBase.h`
- `au3/libraries/au3-builtin-effects/DistortionBase.cpp`
- `au3/libraries/au3-builtin-effects/DistortionBase.h`
- `au3/libraries/au3-builtin-effects/EchoBase.cpp`
- `au3/libraries/au3-builtin-effects/EchoBase.h`
- `au3/libraries/au3-builtin-effects/EqualizationBase.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationBase.h`
- `au3/libraries/au3-builtin-effects/EqualizationCurves.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationCurves.h`
- `au3/libraries/au3-builtin-effects/EqualizationCurvesList.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationCurvesList.h`
- `au3/libraries/au3-builtin-effects/EqualizationFilter.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationFilter.h`
- `au3/libraries/au3-builtin-effects/EqualizationParameters.cpp`
- `au3/libraries/au3-builtin-effects/EqualizationParameters.h`
- `au3/libraries/au3-builtin-effects/FindClippingBase.cpp`
- `au3/libraries/au3-builtin-effects/FindClippingBase.h`
- `au3/libraries/au3-builtin-effects/Generator.cpp`
- `au3/libraries/au3-builtin-effects/Generator.h`
- `au3/libraries/au3-builtin-effects/LegacyCompressorBase.cpp`
- `au3/libraries/au3-builtin-effects/LegacyCompressorBase.h`
- `au3/libraries/au3-builtin-effects/PhaserBase.cpp`
- `au3/libraries/au3-builtin-effects/PhaserBase.h`
- `au3/libraries/au3-builtin-effects/PlotSpectrumBase.cpp`
- `au3/libraries/au3-builtin-effects/PlotSpectrumBase.h`
- `au3/libraries/au3-builtin-effects/RepeatBase.cpp`
- `au3/libraries/au3-builtin-effects/RepeatBase.h`
- `au3/libraries/au3-builtin-effects/SBSMSBase.cpp`
- `au3/libraries/au3-builtin-effects/SBSMSBase.h`
- `au3/libraries/au3-builtin-effects/ScienFilterBase.cpp`
- `au3/libraries/au3-builtin-effects/ScienFilterBase.h`
- `au3/libraries/au3-builtin-effects/SilenceBase.cpp`
- `au3/libraries/au3-builtin-effects/SilenceBase.h`
- `au3/libraries/au3-builtin-effects/SoundTouchBase.cpp`
- `au3/libraries/au3-builtin-effects/SoundTouchBase.h`
- `au3/libraries/au3-builtin-effects/ToneGenBase.cpp`
- `au3/libraries/au3-builtin-effects/ToneGenBase.h`
- `au3/libraries/au3-builtin-effects/TruncSilenceBase.cpp`
- `au3/libraries/au3-builtin-effects/TruncSilenceBase.h`
- `au3/libraries/au3-builtin-effects/TwoPassSimpleMono.cpp`
- `au3/libraries/au3-builtin-effects/TwoPassSimpleMono.h`
- `au3/libraries/au3-builtin-effects/WahWahBase.cpp`
- `au3/libraries/au3-builtin-effects/WahWahBase.h`

</details>

<details><summary><b>au3/libraries/au3-channel</b> — 2 files</summary>

- `au3/libraries/au3-channel/Channel.cpp`
- `au3/libraries/au3-channel/Channel.h`

</details>

<details><summary><b>au3/libraries/au3-clip-processing</b> — 44 files</summary>

- `au3/libraries/au3-clip-processing/AudioSegmentSampleView.cpp`
- `au3/libraries/au3-clip-processing/AudioSegmentSampleView.h`
- `au3/libraries/au3-clip-processing/clip-graph/ClipBufferingNode.cpp`
- `au3/libraries/au3-clip-processing/clip-graph/ClipBufferingNode.h`
- `au3/libraries/au3-clip-processing/clip-graph/ClipFadesNode.cpp`
- `au3/libraries/au3-clip-processing/clip-graph/ClipFadesNode.h`
- `au3/libraries/au3-clip-processing/clip-graph/ClipProcessingGraphFactory.cpp`
- `au3/libraries/au3-clip-processing/clip-graph/ClipProcessingGraphFactory.h`
- `au3/libraries/au3-clip-processing/clip-graph/ClipStretchingNode.cpp`
- `au3/libraries/au3-clip-processing/clip-graph/ClipStretchingNode.h`
- `au3/libraries/au3-clip-processing/clip-graph/IClipProcessingNode.h`
- `au3/libraries/au3-clip-processing/ClipFades.cpp`
- `au3/libraries/au3-clip-processing/ClipFades.h`
- `au3/libraries/au3-clip-processing/ClipInterface.cpp`
- `au3/libraries/au3-clip-processing/ClipInterface.h`
- `au3/libraries/au3-clip-processing/ClipTimeAndPitchSource.cpp`
- `au3/libraries/au3-clip-processing/ClipTimeAndPitchSource.h`
- `au3/libraries/au3-clip-processing/PlayableSequenceFactory.cpp`
- `au3/libraries/au3-clip-processing/PlayableSequenceFactory.h`
- `au3/libraries/au3-clip-processing/PlayableSequenceImpl.cpp`
- `au3/libraries/au3-clip-processing/PlayableSequenceImpl.h`
- `au3/libraries/au3-clip-processing/PlaybackDirection.h`
- `au3/libraries/au3-clip-processing/sequence-graph/ClipTimelineNode.cpp`
- `au3/libraries/au3-clip-processing/sequence-graph/ClipTimelineNode.h`
- `au3/libraries/au3-clip-processing/sequence-graph/CrossFadingSmoother.cpp`
- `au3/libraries/au3-clip-processing/sequence-graph/CrossFadingSmoother.h`
- `au3/libraries/au3-clip-processing/sequence-graph/ISequenceProcessingNode.h`
- `au3/libraries/au3-clip-processing/TempoChange.cpp`
- `au3/libraries/au3-clip-processing/TempoChange.h`
- `au3/libraries/au3-clip-processing/tests/AudioContainerHelper.h`
- `au3/libraries/au3-clip-processing/tests/AudioSegmentSampleViewTest.cpp`
- `au3/libraries/au3-clip-processing/tests/ClipTimeAndPitchSourceTest.cpp`
- `au3/libraries/au3-clip-processing/tests/FloatVectorClip.cpp`
- `au3/libraries/au3-clip-processing/tests/FloatVectorClip.h`
- `au3/libraries/au3-clip-processing/tests/MockPlayableSequence.h`
- `au3/libraries/au3-clip-processing/tests/MockSampleBlock.cpp`
- `au3/libraries/au3-clip-processing/tests/MockSampleBlock.h`
- `au3/libraries/au3-clip-processing/tests/MockSampleBlockFactory.cpp`
- `au3/libraries/au3-clip-processing/tests/MockSampleBlockFactory.h`
- `au3/libraries/au3-clip-processing/tests/PlayableSequenceIntegrationTest.cpp`
- `au3/libraries/au3-clip-processing/tests/TestWaveClipMaker.cpp`
- `au3/libraries/au3-clip-processing/tests/TestWaveClipMaker.h`
- `au3/libraries/au3-clip-processing/tests/TestWaveTrackMaker.cpp`
- `au3/libraries/au3-clip-processing/tests/TestWaveTrackMaker.h`

</details>

<details><summary><b>au3/libraries/au3-cloud-audiocom</b> — 41 files</summary>

- `au3/libraries/au3-cloud-audiocom/CloudLibrarySettings.cpp`
- `au3/libraries/au3-cloud-audiocom/CloudLibrarySettings.h`
- `au3/libraries/au3-cloud-audiocom/CloudSyncService.cpp`
- `au3/libraries/au3-cloud-audiocom/CloudSyncService.h`
- `au3/libraries/au3-cloud-audiocom/NetworkUtils.cpp`
- `au3/libraries/au3-cloud-audiocom/NetworkUtils.h`
- `au3/libraries/au3-cloud-audiocom/OAuthService.cpp`
- `au3/libraries/au3-cloud-audiocom/OAuthService.h`
- `au3/libraries/au3-cloud-audiocom/ServiceConfig.cpp`
- `au3/libraries/au3-cloud-audiocom/ServiceConfig.h`
- `au3/libraries/au3-cloud-audiocom/sync/BlockHasher.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/BlockHasher.h`
- `au3/libraries/au3-cloud-audiocom/sync/CloudProjectsDatabase.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/CloudProjectsDatabase.h`
- `au3/libraries/au3-cloud-audiocom/sync/CloudSyncDTO.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/CloudSyncDTO.h`
- `au3/libraries/au3-cloud-audiocom/sync/CloudSyncError.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/CloudSyncError.h`
- `au3/libraries/au3-cloud-audiocom/sync/CloudSyncHousekeeper.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/DataUploader.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/DataUploader.h`
- `au3/libraries/au3-cloud-audiocom/sync/MissingBlocksUploader.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/MissingBlocksUploader.h`
- `au3/libraries/au3-cloud-audiocom/sync/MixdownUploader.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/MixdownUploader.h`
- `au3/libraries/au3-cloud-audiocom/sync/ProjectCloudExtension.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/ProjectCloudExtension.h`
- `au3/libraries/au3-cloud-audiocom/sync/RemoteProjectSnapshot.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/RemoteProjectSnapshot.h`
- `au3/libraries/au3-cloud-audiocom/sync/SnapshotReconcile.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/SnapshotReconcile.h`
- `au3/libraries/au3-cloud-audiocom/sync/SnapshotUploadQueue.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/SnapshotUploadQueue.h`
- `au3/libraries/au3-cloud-audiocom/sync/WavPackCompressor.cpp`
- `au3/libraries/au3-cloud-audiocom/sync/WavPackCompressor.h`
- `au3/libraries/au3-cloud-audiocom/TaskExecutionService.cpp`
- `au3/libraries/au3-cloud-audiocom/TaskExecutionService.h`
- `au3/libraries/au3-cloud-audiocom/UploadService.cpp`
- `au3/libraries/au3-cloud-audiocom/UploadService.h`
- `au3/libraries/au3-cloud-audiocom/UserService.cpp`
- `au3/libraries/au3-cloud-audiocom/UserService.h`

</details>

<details><summary><b>au3/libraries/au3-command-parameters</b> — 6 files</summary>

- `au3/libraries/au3-command-parameters/ShuttleAutomation.cpp`
- `au3/libraries/au3-command-parameters/ShuttleAutomation.h`
- `au3/libraries/au3-command-parameters/ShuttlePrefs.cpp`
- `au3/libraries/au3-command-parameters/ShuttlePrefs.h`
- `au3/libraries/au3-command-parameters/WrappedType.cpp`
- `au3/libraries/au3-command-parameters/WrappedType.h`

</details>

<details><summary><b>au3/libraries/au3-components</b> — 11 files</summary>

- `au3/libraries/au3-components/ComponentInterface.cpp`
- `au3/libraries/au3-components/ComponentInterface.h`
- `au3/libraries/au3-components/ComponentInterfaceSymbol.h`
- `au3/libraries/au3-components/EffectAutomationParameters.cpp`
- `au3/libraries/au3-components/EffectAutomationParameters.h`
- `au3/libraries/au3-components/EffectInterface.cpp`
- `au3/libraries/au3-components/EffectInterface.h`
- `au3/libraries/au3-components/PluginProvider.cpp`
- `au3/libraries/au3-components/PluginProvider.h`
- `au3/libraries/au3-components/SettingsVisitor.cpp`
- `au3/libraries/au3-components/SettingsVisitor.h`

</details>

<details><summary><b>au3/libraries/au3-concurrency</b> — 3 files</summary>

- `au3/libraries/au3-concurrency/concurrency/CancellationContext.cpp`
- `au3/libraries/au3-concurrency/concurrency/CancellationContext.h`
- `au3/libraries/au3-concurrency/concurrency/ICancellable.h`

</details>

<details><summary><b>au3/libraries/au3-crashpad-configurer</b> — 3 files</summary>

- `au3/libraries/au3-crashpad-configurer/CrashpadConfigurer.cpp`
- `au3/libraries/au3-crashpad-configurer/CrashpadConfigurer.h`
- `au3/libraries/au3-crashpad-configurer/internal/Util.h`

</details>

<details><summary><b>au3/libraries/au3-crypto</b> — 3 files</summary>

- `au3/libraries/au3-crypto/crypto/SHA256.cpp`
- `au3/libraries/au3-crypto/crypto/SHA256.h`
- `au3/libraries/au3-crypto/tests/CryptoTests.cpp`

</details>

<details><summary><b>au3/libraries/au3-dynamic-range-processor</b> — 23 files</summary>

- `au3/libraries/au3-dynamic-range-processor/CompressorProcessor.cpp`
- `au3/libraries/au3-dynamic-range-processor/CompressorProcessor.h`
- `au3/libraries/au3-dynamic-range-processor/DownwardMeterValueProvider.cpp`
- `au3/libraries/au3-dynamic-range-processor/DownwardMeterValueProvider.h`
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorClock.cpp`
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorClock.h`
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorDummyOutputs.h`
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorHistory.cpp`
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorHistory.h`
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorTypes.h`
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorUtils.cpp`
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorUtils.h`
- `au3/libraries/au3-dynamic-range-processor/MeterValueProvider.cpp`
- `au3/libraries/au3-dynamic-range-processor/MeterValueProvider.h`
- `au3/libraries/au3-dynamic-range-processor/SimpleCompressor/GainReductionComputer.cpp`
- `au3/libraries/au3-dynamic-range-processor/SimpleCompressor/GainReductionComputer.h`
- `au3/libraries/au3-dynamic-range-processor/SimpleCompressor/LookAheadGainReduction.cpp`
- `au3/libraries/au3-dynamic-range-processor/SimpleCompressor/LookAheadGainReduction.h`
- `au3/libraries/au3-dynamic-range-processor/tests/CompressorProcessorTests.cpp`
- `au3/libraries/au3-dynamic-range-processor/tests/DynamicRangeProcessorHistoryTests.cpp`
- `au3/libraries/au3-dynamic-range-processor/tests/DynamicRangeProcessorUtilsTests.cpp`
- `au3/libraries/au3-dynamic-range-processor/UpwardMeterValueProvider.cpp`
- `au3/libraries/au3-dynamic-range-processor/UpwardMeterValueProvider.h`

</details>

<details><summary><b>au3/libraries/au3-effects</b> — 22 files</summary>

- `au3/libraries/au3-effects/Effect.cpp`
- `au3/libraries/au3-effects/Effect.h`
- `au3/libraries/au3-effects/EffectBase.cpp`
- `au3/libraries/au3-effects/EffectBase.h`
- `au3/libraries/au3-effects/EffectManager.cpp`
- `au3/libraries/au3-effects/EffectManager.h`
- `au3/libraries/au3-effects/EffectOutputTracks.cpp`
- `au3/libraries/au3-effects/EffectOutputTracks.h`
- `au3/libraries/au3-effects/EffectPlugin.cpp`
- `au3/libraries/au3-effects/EffectPlugin.h`
- `au3/libraries/au3-effects/LoadEffects.cpp`
- `au3/libraries/au3-effects/LoadEffects.h`
- `au3/libraries/au3-effects/MixAndRender.cpp`
- `au3/libraries/au3-effects/MixAndRender.h`
- `au3/libraries/au3-effects/PerTrackEffect.cpp`
- `au3/libraries/au3-effects/PerTrackEffect.h`
- `au3/libraries/au3-effects/StatefulEffect.cpp`
- `au3/libraries/au3-effects/StatefulEffect.h`
- `au3/libraries/au3-effects/StatefulEffectBase.cpp`
- `au3/libraries/au3-effects/StatefulEffectBase.h`
- `au3/libraries/au3-effects/StatefulPerTrackEffect.cpp`
- `au3/libraries/au3-effects/StatefulPerTrackEffect.h`

</details>

<details><summary><b>au3/libraries/au3-exceptions</b> — 6 files</summary>

- `au3/libraries/au3-exceptions/AudacityException.cpp`
- `au3/libraries/au3-exceptions/AudacityException.h`
- `au3/libraries/au3-exceptions/InconsistencyException.cpp`
- `au3/libraries/au3-exceptions/InconsistencyException.h`
- `au3/libraries/au3-exceptions/UserException.cpp`
- `au3/libraries/au3-exceptions/UserException.h`

</details>

<details><summary><b>au3/libraries/au3-export-ui</b> — 2 files</summary>

- `au3/libraries/au3-export-ui/ExportOptionsUIServices.cpp`
- `au3/libraries/au3-export-ui/ExportOptionsUIServices.h`

</details>

<details><summary><b>au3/libraries/au3-fft</b> — 12 files</summary>

- `au3/libraries/au3-fft/FFT.cpp`
- `au3/libraries/au3-fft/FFT.h`
- `au3/libraries/au3-fft/PowerSpectrumGetter.cpp`
- `au3/libraries/au3-fft/PowerSpectrumGetter.h`
- `au3/libraries/au3-fft/RealFFTf.cpp`
- `au3/libraries/au3-fft/RealFFTf.h`
- `au3/libraries/au3-fft/Spectrum.cpp`
- `au3/libraries/au3-fft/Spectrum.h`
- `au3/libraries/au3-fft/SpectrumAnalyst.cpp`
- `au3/libraries/au3-fft/SpectrumAnalyst.h`
- `au3/libraries/au3-fft/SpectrumTransformer.cpp`
- `au3/libraries/au3-fft/SpectrumTransformer.h`

</details>

<details><summary><b>au3/libraries/au3-file-formats</b> — 5 files</summary>

- `au3/libraries/au3-file-formats/AcidizerTags.h`
- `au3/libraries/au3-file-formats/FileFormats.cpp`
- `au3/libraries/au3-file-formats/FileFormats.h`
- `au3/libraries/au3-file-formats/GetAcidizerTags.cpp`
- `au3/libraries/au3-file-formats/GetAcidizerTags.h`

</details>

<details><summary><b>au3/libraries/au3-files</b> — 15 files</summary>

- `au3/libraries/au3-files/AudacityLogger.cpp`
- `au3/libraries/au3-files/AudacityLogger.h`
- `au3/libraries/au3-files/FileException.cpp`
- `au3/libraries/au3-files/FileException.h`
- `au3/libraries/au3-files/FileIO.cpp`
- `au3/libraries/au3-files/FileIO.h`
- `au3/libraries/au3-files/FileNames.cpp`
- `au3/libraries/au3-files/FileNames.h`
- `au3/libraries/au3-files/PathList.cpp`
- `au3/libraries/au3-files/PathList.h`
- `au3/libraries/au3-files/PlatformCompatibility.cpp`
- `au3/libraries/au3-files/PlatformCompatibility.h`
- `au3/libraries/au3-files/TempDirectory.cpp`
- `au3/libraries/au3-files/TempDirectory.h`
- `au3/libraries/au3-files/wxFileNameWrapper.h`

</details>

<details><summary><b>au3/libraries/au3-graphics</b> — 6 files</summary>

- `au3/libraries/au3-graphics/FrameStatistics.cpp`
- `au3/libraries/au3-graphics/FrameStatistics.h`
- `au3/libraries/au3-graphics/graphics/Color.h`
- `au3/libraries/au3-graphics/graphics/Point.h`
- `au3/libraries/au3-graphics/graphics/Rect.h`
- `au3/libraries/au3-graphics/graphics/Size.h`

</details>

<details><summary><b>au3/libraries/au3-import-export</b> — 32 files</summary>

- `au3/libraries/au3-import-export/Export.cpp`
- `au3/libraries/au3-import-export/Export.h`
- `au3/libraries/au3-import-export/ExportOptionsEditor.cpp`
- `au3/libraries/au3-import-export/ExportOptionsEditor.h`
- `au3/libraries/au3-import-export/ExportPlugin.cpp`
- `au3/libraries/au3-import-export/ExportPlugin.h`
- `au3/libraries/au3-import-export/ExportPluginHelpers.cpp`
- `au3/libraries/au3-import-export/ExportPluginHelpers.h`
- `au3/libraries/au3-import-export/ExportPluginRegistry.cpp`
- `au3/libraries/au3-import-export/ExportPluginRegistry.h`
- `au3/libraries/au3-import-export/ExportProgressUI.cpp`
- `au3/libraries/au3-import-export/ExportProgressUI.h`
- `au3/libraries/au3-import-export/ExportTypes.h`
- `au3/libraries/au3-import-export/ExportUtils.cpp`
- `au3/libraries/au3-import-export/ExportUtils.h`
- `au3/libraries/au3-import-export/Import.cpp`
- `au3/libraries/au3-import-export/Import.h`
- `au3/libraries/au3-import-export/ImportExport.cpp`
- `au3/libraries/au3-import-export/ImportExport.h`
- `au3/libraries/au3-import-export/ImportForwards.h`
- `au3/libraries/au3-import-export/ImportPlugin.cpp`
- `au3/libraries/au3-import-export/ImportPlugin.h`
- `au3/libraries/au3-import-export/ImportProgressListener.cpp`
- `au3/libraries/au3-import-export/ImportProgressListener.h`
- `au3/libraries/au3-import-export/ImportUtils.cpp`
- `au3/libraries/au3-import-export/ImportUtils.h`
- `au3/libraries/au3-import-export/PlainExportOptionsEditor.cpp`
- `au3/libraries/au3-import-export/PlainExportOptionsEditor.h`
- `au3/libraries/au3-import-export/riff-test-util/RiffTestUtil.cpp`
- `au3/libraries/au3-import-export/tests/GetAcidizerTagsTests.cpp`
- `au3/libraries/au3-import-export/tests/LibsndfileTagger.cpp`
- `au3/libraries/au3-import-export/tests/LibsndfileTagger.h`

</details>

<details><summary><b>au3/libraries/au3-ipc</b> — 10 files</summary>

- `au3/libraries/au3-ipc/internal/BufferedIPCChannel.cpp`
- `au3/libraries/au3-ipc/internal/BufferedIPCChannel.h`
- `au3/libraries/au3-ipc/internal/ipc-types.h`
- `au3/libraries/au3-ipc/internal/socket_guard.h`
- `au3/libraries/au3-ipc/IPCChannel.cpp`
- `au3/libraries/au3-ipc/IPCChannel.h`
- `au3/libraries/au3-ipc/IPCClient.cpp`
- `au3/libraries/au3-ipc/IPCClient.h`
- `au3/libraries/au3-ipc/IPCServer.cpp`
- `au3/libraries/au3-ipc/IPCServer.h`

</details>

<details><summary><b>au3/libraries/au3-label-track</b> — 4 files</summary>

- `au3/libraries/au3-label-track/AnalysisTracks.cpp`
- `au3/libraries/au3-label-track/AnalysisTracks.h`
- `au3/libraries/au3-label-track/LabelTrack.cpp`
- `au3/libraries/au3-label-track/LabelTrack.h`

</details>

<details><summary><b>au3/libraries/au3-ladspa</b> — 7 files</summary>

- `au3/libraries/au3-ladspa/ladspa.h`
- `au3/libraries/au3-ladspa/LadspaEffectBase.cpp`
- `au3/libraries/au3-ladspa/LadspaEffectBase.h`
- `au3/libraries/au3-ladspa/LadspaEffectsModule.cpp`
- `au3/libraries/au3-ladspa/LadspaEffectsModule.h`
- `au3/libraries/au3-ladspa/LadspaInstance.cpp`
- `au3/libraries/au3-ladspa/LadspaInstance.h`

</details>

<details><summary><b>au3/libraries/au3-lv2</b> — 24 files</summary>

- `au3/libraries/au3-lv2/LoadLV2.cpp`
- `au3/libraries/au3-lv2/LoadLV2.h`
- `au3/libraries/au3-lv2/lv2_external_ui.h`
- `au3/libraries/au3-lv2/LV2EffectBase.cpp`
- `au3/libraries/au3-lv2/LV2EffectBase.h`
- `au3/libraries/au3-lv2/LV2FeaturesList.cpp`
- `au3/libraries/au3-lv2/LV2FeaturesList.h`
- `au3/libraries/au3-lv2/LV2Instance.cpp`
- `au3/libraries/au3-lv2/LV2Instance.h`
- `au3/libraries/au3-lv2/LV2InstanceFeaturesList.cpp`
- `au3/libraries/au3-lv2/LV2InstanceFeaturesList.h`
- `au3/libraries/au3-lv2/LV2PluginId.cpp`
- `au3/libraries/au3-lv2/LV2PluginId.h`
- `au3/libraries/au3-lv2/LV2Ports.cpp`
- `au3/libraries/au3-lv2/LV2Ports.h`
- `au3/libraries/au3-lv2/LV2Preferences.cpp`
- `au3/libraries/au3-lv2/LV2Preferences.h`
- `au3/libraries/au3-lv2/LV2Symbols.cpp`
- `au3/libraries/au3-lv2/LV2Symbols.h`
- `au3/libraries/au3-lv2/LV2UIFeaturesList.cpp`
- `au3/libraries/au3-lv2/LV2UIFeaturesList.h`
- `au3/libraries/au3-lv2/LV2Utils.h`
- `au3/libraries/au3-lv2/LV2Wrapper.cpp`
- `au3/libraries/au3-lv2/LV2Wrapper.h`

</details>

<details><summary><b>au3/libraries/au3-math</b> — 24 files</summary>

- `au3/libraries/au3-math/Biquad.cpp`
- `au3/libraries/au3-math/Biquad.h`
- `au3/libraries/au3-math/Dither.cpp`
- `au3/libraries/au3-math/Dither.h`
- `au3/libraries/au3-math/EBUR128.cpp`
- `au3/libraries/au3-math/EBUR128.h`
- `au3/libraries/au3-math/float_cast.h`
- `au3/libraries/au3-math/Gain.h`
- `au3/libraries/au3-math/InterpolateAudio.cpp`
- `au3/libraries/au3-math/InterpolateAudio.h`
- `au3/libraries/au3-math/LinearFit.h`
- `au3/libraries/au3-math/Matrix.cpp`
- `au3/libraries/au3-math/Matrix.h`
- `au3/libraries/au3-math/PitchName.cpp`
- `au3/libraries/au3-math/PitchName.h`
- `au3/libraries/au3-math/Resample.cpp`
- `au3/libraries/au3-math/Resample.h`
- `au3/libraries/au3-math/Reverb_libSoX.h`
- `au3/libraries/au3-math/RoundUpUnsafe.h`
- `au3/libraries/au3-math/SampleCount.cpp`
- `au3/libraries/au3-math/SampleCount.h`
- `au3/libraries/au3-math/SampleFormat.cpp`
- `au3/libraries/au3-math/SampleFormat.h`
- `au3/libraries/au3-math/tests/MathTests.cpp`

</details>

<details><summary><b>au3/libraries/au3-menus</b> — 13 files</summary>

- `au3/libraries/au3-menus/CommandContext.cpp`
- `au3/libraries/au3-menus/CommandContext.h`
- `au3/libraries/au3-menus/CommandFlag.cpp`
- `au3/libraries/au3-menus/CommandFlag.h`
- `au3/libraries/au3-menus/CommandFunctors.h`
- `au3/libraries/au3-menus/CommandManager.cpp`
- `au3/libraries/au3-menus/CommandManager.h`
- `au3/libraries/au3-menus/CommandTargets.cpp`
- `au3/libraries/au3-menus/CommandTargets.h`
- `au3/libraries/au3-menus/Keyboard.cpp`
- `au3/libraries/au3-menus/Keyboard.h`
- `au3/libraries/au3-menus/MenuRegistry.cpp`
- `au3/libraries/au3-menus/MenuRegistry.h`

</details>

<details><summary><b>au3/libraries/au3-mixer</b> — 20 files</summary>

- `au3/libraries/au3-mixer/AudioIOSequences.cpp`
- `au3/libraries/au3-mixer/AudioIOSequences.h`
- `au3/libraries/au3-mixer/DownmixSource.cpp`
- `au3/libraries/au3-mixer/DownmixSource.h`
- `au3/libraries/au3-mixer/DownmixStage.cpp`
- `au3/libraries/au3-mixer/DownmixStage.h`
- `au3/libraries/au3-mixer/EffectStage.cpp`
- `au3/libraries/au3-mixer/EffectStage.h`
- `au3/libraries/au3-mixer/Envelope.cpp`
- `au3/libraries/au3-mixer/Envelope.h`
- `au3/libraries/au3-mixer/Mix.cpp`
- `au3/libraries/au3-mixer/Mix.h`
- `au3/libraries/au3-mixer/MixerOptions.cpp`
- `au3/libraries/au3-mixer/MixerOptions.h`
- `au3/libraries/au3-mixer/MixerSource.cpp`
- `au3/libraries/au3-mixer/MixerSource.h`
- `au3/libraries/au3-mixer/WideSampleSequence.cpp`
- `au3/libraries/au3-mixer/WideSampleSequence.h`
- `au3/libraries/au3-mixer/WideSampleSource.cpp`
- `au3/libraries/au3-mixer/WideSampleSource.h`

</details>

<details><summary><b>au3/libraries/au3-module-manager</b> — 20 files</summary>

- `au3/libraries/au3-module-manager/AsyncPluginValidator.cpp`
- `au3/libraries/au3-module-manager/AsyncPluginValidator.h`
- `au3/libraries/au3-module-manager/ConfigInterface.cpp`
- `au3/libraries/au3-module-manager/ConfigInterface.h`
- `au3/libraries/au3-module-manager/IEffectIdResolver.h`
- `au3/libraries/au3-module-manager/IPluginRegistry.h`
- `au3/libraries/au3-module-manager/ModuleManager.cpp`
- `au3/libraries/au3-module-manager/ModuleManager.h`
- `au3/libraries/au3-module-manager/ModuleSettings.cpp`
- `au3/libraries/au3-module-manager/ModuleSettings.h`
- `au3/libraries/au3-module-manager/PluginDescriptor.cpp`
- `au3/libraries/au3-module-manager/PluginDescriptor.h`
- `au3/libraries/au3-module-manager/PluginHost.cpp`
- `au3/libraries/au3-module-manager/PluginHost.h`
- `au3/libraries/au3-module-manager/PluginInterface.cpp`
- `au3/libraries/au3-module-manager/PluginInterface.h`
- `au3/libraries/au3-module-manager/PluginIPCUtils.cpp`
- `au3/libraries/au3-module-manager/PluginIPCUtils.h`
- `au3/libraries/au3-module-manager/PluginManager.cpp`
- `au3/libraries/au3-module-manager/PluginManager.h`

</details>

<details><summary><b>au3/libraries/au3-musehub</b> — 6 files</summary>

- `au3/libraries/au3-musehub/MuseHubService.cpp`
- `au3/libraries/au3-musehub/MuseHubService.h`
- `au3/libraries/au3-musehub/MuseHubUrlHandler.cpp`
- `au3/libraries/au3-musehub/MuseHubUrlHandler.h`
- `au3/libraries/au3-musehub/platform/stub/MuseHubRegistration.cpp`
- `au3/libraries/au3-musehub/platform/windows/MuseHubRegistration.cpp`

</details>

<details><summary><b>au3/libraries/au3-network-manager</b> — 28 files</summary>

- `au3/libraries/au3-network-manager/CookiesList.cpp`
- `au3/libraries/au3-network-manager/CookiesList.h`
- `au3/libraries/au3-network-manager/curl/CurlHandleManager.cpp`
- `au3/libraries/au3-network-manager/curl/CurlHandleManager.h`
- `au3/libraries/au3-network-manager/curl/CurlResponse.cpp`
- `au3/libraries/au3-network-manager/curl/CurlResponse.h`
- `au3/libraries/au3-network-manager/curl/CurlResponseFactory.cpp`
- `au3/libraries/au3-network-manager/curl/CurlResponseFactory.h`
- `au3/libraries/au3-network-manager/curl/CurlStringList.cpp`
- `au3/libraries/au3-network-manager/curl/CurlStringList.h`
- `au3/libraries/au3-network-manager/HeadersList.cpp`
- `au3/libraries/au3-network-manager/HeadersList.h`
- `au3/libraries/au3-network-manager/IResponse.h`
- `au3/libraries/au3-network-manager/IResponseFactory.h`
- `au3/libraries/au3-network-manager/MultipartData.cpp`
- `au3/libraries/au3-network-manager/MultipartData.h`
- `au3/libraries/au3-network-manager/NetworkManager.cpp`
- `au3/libraries/au3-network-manager/NetworkManager.h`
- `au3/libraries/au3-network-manager/NetworkManagerApi.h`
- `au3/libraries/au3-network-manager/qt/Response.cpp`
- `au3/libraries/au3-network-manager/qt/Response.h`
- `au3/libraries/au3-network-manager/qt/ResponseFactory.cpp`
- `au3/libraries/au3-network-manager/qt/ResponseFactory.h`
- `au3/libraries/au3-network-manager/Request.cpp`
- `au3/libraries/au3-network-manager/Request.h`
- `au3/libraries/au3-network-manager/RequestPayload.cpp`
- `au3/libraries/au3-network-manager/RequestPayload.h`
- `au3/libraries/au3-network-manager/ThreadPool/ThreadPool.h`

</details>

<details><summary><b>au3/libraries/au3-note-track</b> — 5 files</summary>

- `au3/libraries/au3-note-track/MIDIPlay.cpp`
- `au3/libraries/au3-note-track/MIDIPlay.h`
- `au3/libraries/au3-note-track/NoteTrack.cpp`
- `au3/libraries/au3-note-track/NoteTrack.h`
- `au3/libraries/au3-note-track/WrapAllegro.h`

</details>

<details><summary><b>au3/libraries/au3-numeric-formats</b> — 23 files</summary>

- `au3/libraries/au3-numeric-formats/Beats.cpp`
- `au3/libraries/au3-numeric-formats/Beats.h`
- `au3/libraries/au3-numeric-formats/formatters/BeatsNumericConverterFormatter.cpp`
- `au3/libraries/au3-numeric-formats/formatters/BeatsNumericConverterFormatter.h`
- `au3/libraries/au3-numeric-formats/formatters/ParsedNumericConverterFormatter.cpp`
- `au3/libraries/au3-numeric-formats/formatters/ParsedNumericConverterFormatter.h`
- `au3/libraries/au3-numeric-formats/NumericConverter.cpp`
- `au3/libraries/au3-numeric-formats/NumericConverter.h`
- `au3/libraries/au3-numeric-formats/NumericConverterFormats.cpp`
- `au3/libraries/au3-numeric-formats/NumericConverterFormats.h`
- `au3/libraries/au3-numeric-formats/NumericConverterFormatter.cpp`
- `au3/libraries/au3-numeric-formats/NumericConverterFormatter.h`
- `au3/libraries/au3-numeric-formats/NumericConverterFormatterContext.cpp`
- `au3/libraries/au3-numeric-formats/NumericConverterFormatterContext.h`
- `au3/libraries/au3-numeric-formats/NumericConverterRegistry.cpp`
- `au3/libraries/au3-numeric-formats/NumericConverterRegistry.h`
- `au3/libraries/au3-numeric-formats/NumericConverterType.cpp`
- `au3/libraries/au3-numeric-formats/NumericConverterType.h`
- `au3/libraries/au3-numeric-formats/ProjectNumericFormats.cpp`
- `au3/libraries/au3-numeric-formats/ProjectNumericFormats.h`
- `au3/libraries/au3-numeric-formats/ProjectTimeSignature.cpp`
- `au3/libraries/au3-numeric-formats/ProjectTimeSignature.h`
- `au3/libraries/au3-numeric-formats/tests/NumericConverterTests.cpp`

</details>

<details><summary><b>au3/libraries/au3-nyquist-effects</b> — 4 files</summary>

- `au3/libraries/au3-nyquist-effects/LoadNyquist.cpp`
- `au3/libraries/au3-nyquist-effects/LoadNyquist.h`
- `au3/libraries/au3-nyquist-effects/NyquistBase.cpp`
- `au3/libraries/au3-nyquist-effects/NyquistBase.h`

</details>

<details><summary><b>au3/libraries/au3-playable-track</b> — 2 files</summary>

- `au3/libraries/au3-playable-track/PlayableTrack.cpp`
- `au3/libraries/au3-playable-track/PlayableTrack.h`

</details>

<details><summary><b>au3/libraries/au3-preference-pages</b> — 4 files</summary>

- `au3/libraries/au3-preference-pages/LibraryPrefs.cpp`
- `au3/libraries/au3-preference-pages/LibraryPrefs.h`
- `au3/libraries/au3-preference-pages/PrefsPanel.cpp`
- `au3/libraries/au3-preference-pages/PrefsPanel.h`

</details>

<details><summary><b>au3/libraries/au3-preferences</b> — 7 files</summary>

- `au3/libraries/au3-preferences/BasicSettings.cpp`
- `au3/libraries/au3-preferences/BasicSettings.h`
- `au3/libraries/au3-preferences/Prefs.cpp`
- `au3/libraries/au3-preferences/Prefs.h`
- `au3/libraries/au3-preferences/tests/SettingsTestsCommon.cpp`
- `au3/libraries/au3-preferences/tests/SettingsTestsCommon.h`
- `au3/libraries/au3-preferences/tests/SettingsWXTests.cpp`

</details>

<details><summary><b>au3/libraries/au3-project</b> — 6 files</summary>

- `au3/libraries/au3-project/Project.cpp`
- `au3/libraries/au3-project/Project.h`
- `au3/libraries/au3-project/ProjectFormatVersion.cpp`
- `au3/libraries/au3-project/ProjectFormatVersion.h`
- `au3/libraries/au3-project/ProjectStatus.cpp`
- `au3/libraries/au3-project/ProjectStatus.h`

</details>

<details><summary><b>au3/libraries/au3-project-file-io</b> — 11 files</summary>

- `au3/libraries/au3-project-file-io/ActiveProjects.cpp`
- `au3/libraries/au3-project-file-io/ActiveProjects.h`
- `au3/libraries/au3-project-file-io/DBConnection.cpp`
- `au3/libraries/au3-project-file-io/DBConnection.h`
- `au3/libraries/au3-project-file-io/ProjectFileIO.cpp`
- `au3/libraries/au3-project-file-io/ProjectFileIO.h`
- `au3/libraries/au3-project-file-io/ProjectFileIOExtension.cpp`
- `au3/libraries/au3-project-file-io/ProjectFileIOExtension.h`
- `au3/libraries/au3-project-file-io/ProjectSerializer.cpp`
- `au3/libraries/au3-project-file-io/ProjectSerializer.h`
- `au3/libraries/au3-project-file-io/SqliteSampleBlock.cpp`

</details>

<details><summary><b>au3/libraries/au3-project-history</b> — 4 files</summary>

- `au3/libraries/au3-project-history/ProjectHistory.cpp`
- `au3/libraries/au3-project-history/ProjectHistory.h`
- `au3/libraries/au3-project-history/UndoManager.cpp`
- `au3/libraries/au3-project-history/UndoManager.h`

</details>

<details><summary><b>au3/libraries/au3-project-rate</b> — 6 files</summary>

- `au3/libraries/au3-project-rate/Decibels.cpp`
- `au3/libraries/au3-project-rate/Decibels.h`
- `au3/libraries/au3-project-rate/ProjectRate.cpp`
- `au3/libraries/au3-project-rate/ProjectRate.h`
- `au3/libraries/au3-project-rate/QualitySettings.cpp`
- `au3/libraries/au3-project-rate/QualitySettings.h`

</details>

<details><summary><b>au3/libraries/au3-realtime-effects</b> — 8 files</summary>

- `au3/libraries/au3-realtime-effects/RealtimeEffectList.cpp`
- `au3/libraries/au3-realtime-effects/RealtimeEffectList.h`
- `au3/libraries/au3-realtime-effects/RealtimeEffectManager.cpp`
- `au3/libraries/au3-realtime-effects/RealtimeEffectManager.h`
- `au3/libraries/au3-realtime-effects/RealtimeEffectState.cpp`
- `au3/libraries/au3-realtime-effects/RealtimeEffectState.h`
- `au3/libraries/au3-realtime-effects/SavedMasterEffectList.cpp`
- `au3/libraries/au3-realtime-effects/SavedMasterEffectList.h`

</details>

<details><summary><b>au3/libraries/au3-registries</b> — 7 files</summary>

- `au3/libraries/au3-registries/AttachedVirtualFunction.h`
- `au3/libraries/au3-registries/ClientData.cpp`
- `au3/libraries/au3-registries/ClientData.h`
- `au3/libraries/au3-registries/ClientDataHelpers.h`
- `au3/libraries/au3-registries/Registrar.h`
- `au3/libraries/au3-registries/Registry.cpp`
- `au3/libraries/au3-registries/Registry.h`

</details>

<details><summary><b>au3/libraries/au3-sample-track</b> — 2 files</summary>

- `au3/libraries/au3-sample-track/SampleTrack.cpp`
- `au3/libraries/au3-sample-track/SampleTrack.h`

</details>

<details><summary><b>au3/libraries/au3-screen-geometry</b> — 2 files</summary>

- `au3/libraries/au3-screen-geometry/ZoomInfo.cpp`
- `au3/libraries/au3-screen-geometry/ZoomInfo.h`

</details>

<details><summary><b>au3/libraries/au3-sentry-reporting</b> — 7 files</summary>

- `au3/libraries/au3-sentry-reporting/AnonymizedMessage.cpp`
- `au3/libraries/au3-sentry-reporting/AnonymizedMessage.h`
- `au3/libraries/au3-sentry-reporting/SentryHelper.h`
- `au3/libraries/au3-sentry-reporting/SentryReport.cpp`
- `au3/libraries/au3-sentry-reporting/SentryReport.h`
- `au3/libraries/au3-sentry-reporting/SentryRequestBuilder.cpp`
- `au3/libraries/au3-sentry-reporting/SentryRequestBuilder.h`

</details>

<details><summary><b>au3/libraries/au3-shuttlegui</b> — 4 files</summary>

- `au3/libraries/au3-shuttlegui/ReadOnlyText.h`
- `au3/libraries/au3-shuttlegui/ShuttleGui.cpp`
- `au3/libraries/au3-shuttlegui/ShuttleGui.h`
- `au3/libraries/au3-shuttlegui/wxTextCtrlWrapper.h`

</details>

<details><summary><b>au3/libraries/au3-snapping</b> — 10 files</summary>

- `au3/libraries/au3-snapping/details/BeatsSnapFunctions.cpp`
- `au3/libraries/au3-snapping/details/FrameSnapFunctions.cpp`
- `au3/libraries/au3-snapping/details/TimeSnapFunctions.cpp`
- `au3/libraries/au3-snapping/ProjectSnap.cpp`
- `au3/libraries/au3-snapping/ProjectSnap.h`
- `au3/libraries/au3-snapping/Snap.cpp`
- `au3/libraries/au3-snapping/Snap.h`
- `au3/libraries/au3-snapping/SnapUtils.cpp`
- `au3/libraries/au3-snapping/SnapUtils.h`
- `au3/libraries/au3-snapping/tests/SnappingTest.cpp`

</details>

<details><summary><b>au3/libraries/au3-sqlite-helpers</b> — 19 files</summary>

- `au3/libraries/au3-sqlite-helpers/sqlite/Blob.cpp`
- `au3/libraries/au3-sqlite-helpers/sqlite/Blob.h`
- `au3/libraries/au3-sqlite-helpers/sqlite/Connection.cpp`
- `au3/libraries/au3-sqlite-helpers/sqlite/Connection.h`
- `au3/libraries/au3-sqlite-helpers/sqlite/Error.cpp`
- `au3/libraries/au3-sqlite-helpers/sqlite/Error.h`
- `au3/libraries/au3-sqlite-helpers/sqlite/Function.cpp`
- `au3/libraries/au3-sqlite-helpers/sqlite/Function.h`
- `au3/libraries/au3-sqlite-helpers/sqlite/Result.cpp`
- `au3/libraries/au3-sqlite-helpers/sqlite/Result.h`
- `au3/libraries/au3-sqlite-helpers/sqlite/SafeConnection.cpp`
- `au3/libraries/au3-sqlite-helpers/sqlite/SafeConnection.h`
- `au3/libraries/au3-sqlite-helpers/sqlite/SQLiteUtils.cpp`
- `au3/libraries/au3-sqlite-helpers/sqlite/SQLiteUtils.h`
- `au3/libraries/au3-sqlite-helpers/sqlite/Statement.cpp`
- `au3/libraries/au3-sqlite-helpers/sqlite/Statement.h`
- `au3/libraries/au3-sqlite-helpers/sqlite/Transaction.cpp`
- `au3/libraries/au3-sqlite-helpers/sqlite/Transaction.h`
- `au3/libraries/au3-sqlite-helpers/tests/SQliteHelpersTests.cpp`

</details>

<details><summary><b>au3/libraries/au3-string-utils</b> — 21 files</summary>

- `au3/libraries/au3-string-utils/3party/fast_float.h`
- `au3/libraries/au3-string-utils/CodeConversions.cpp`
- `au3/libraries/au3-string-utils/CodeConversions.h`
- `au3/libraries/au3-string-utils/DateTimeConversions.cpp`
- `au3/libraries/au3-string-utils/DateTimeConversions.h`
- `au3/libraries/au3-string-utils/FromChars.cpp`
- `au3/libraries/au3-string-utils/FromChars.h`
- `au3/libraries/au3-string-utils/HexHelpers.h`
- `au3/libraries/au3-string-utils/StringUtils.cpp`
- `au3/libraries/au3-string-utils/StringUtils.h`
- `au3/libraries/au3-string-utils/tests/FromCharsTests.cpp`
- `au3/libraries/au3-string-utils/tests/StringUtilsTests.cpp`
- `au3/libraries/au3-string-utils/tests/UriParserTests.cpp`
- `au3/libraries/au3-string-utils/ToChars.cpp`
- `au3/libraries/au3-string-utils/ToChars.h`
- `au3/libraries/au3-string-utils/UriParser.cpp`
- `au3/libraries/au3-string-utils/UriParser.h`
- `au3/libraries/au3-string-utils/UrlDecode.cpp`
- `au3/libraries/au3-string-utils/UrlDecode.h`
- `au3/libraries/au3-string-utils/UrlEncode.cpp`
- `au3/libraries/au3-string-utils/UrlEncode.h`

</details>

<details><summary><b>au3/libraries/au3-strings</b> — 13 files</summary>

- `au3/libraries/au3-strings/Base64.cpp`
- `au3/libraries/au3-strings/Base64.h`
- `au3/libraries/au3-strings/FutureStrings.h`
- `au3/libraries/au3-strings/Identifier.cpp`
- `au3/libraries/au3-strings/Identifier.h`
- `au3/libraries/au3-strings/Internat.cpp`
- `au3/libraries/au3-strings/Internat.h`
- `au3/libraries/au3-strings/Languages.cpp`
- `au3/libraries/au3-strings/Languages.h`
- `au3/libraries/au3-strings/TranslatableString.h`
- `au3/libraries/au3-strings/wxArrayStringEx.cpp`
- `au3/libraries/au3-strings/wxArrayStringEx.h`
- `au3/libraries/au3-strings/WxMuseStringCompat.h`

</details>

<details><summary><b>au3/libraries/au3-tags</b> — 2 files</summary>

- `au3/libraries/au3-tags/Tags.cpp`
- `au3/libraries/au3-tags/Tags.h`

</details>

<details><summary><b>au3/libraries/au3-theme</b> — 4 files</summary>

- `au3/libraries/au3-theme/ImageManipulation.cpp`
- `au3/libraries/au3-theme/ImageManipulation.h`
- `au3/libraries/au3-theme/ThemeAsCeeCode.h`
- `au3/libraries/au3-theme/ThemeImageDefsAsCee.h`

</details>

<details><summary><b>au3/libraries/au3-theme-resources</b> — 6 files</summary>

- `au3/libraries/au3-theme-resources/ClassicThemeAsCeeCode.cpp`
- `au3/libraries/au3-theme-resources/DarkThemeAsCeeCode.cpp`
- `au3/libraries/au3-theme-resources/HighContrastThemeAsCeeCode.cpp`
- `au3/libraries/au3-theme-resources/LightThemeAsCeeCode.cpp`
- `au3/libraries/au3-theme-resources/LoadThemeResources.cpp`
- `au3/libraries/au3-theme-resources/LoadThemeResources.h`

</details>

<details><summary><b>au3/libraries/au3-time-and-pitch</b> — 41 files</summary>

- `au3/libraries/au3-time-and-pitch/AudioContainer.cpp`
- `au3/libraries/au3-time-and-pitch/AudioContainer.h`
- `au3/libraries/au3-time-and-pitch/DummyFormantShifterLogger.cpp`
- `au3/libraries/au3-time-and-pitch/DummyFormantShifterLogger.h`
- `au3/libraries/au3-time-and-pitch/FormantShifter.cpp`
- `au3/libraries/au3-time-and-pitch/FormantShifter.h`
- `au3/libraries/au3-time-and-pitch/FormantShifterLogger.cpp`
- `au3/libraries/au3-time-and-pitch/FormantShifterLogger.h`
- `au3/libraries/au3-time-and-pitch/FormantShifterLoggerInterface.h`
- `au3/libraries/au3-time-and-pitch/ISpeedChanger.h`
- `au3/libraries/au3-time-and-pitch/SpeedChangerFactory.h`
- `au3/libraries/au3-time-and-pitch/SpeedChangers/PassthroughSpeedChanger.cpp`
- `au3/libraries/au3-time-and-pitch/SpeedChangers/PassthroughSpeedChanger.h`
- `au3/libraries/au3-time-and-pitch/SpeedChangers/ResamplingSpeedChanger.cpp`
- `au3/libraries/au3-time-and-pitch/SpeedChangers/ResamplingSpeedChanger.h`
- `au3/libraries/au3-time-and-pitch/SpeedChangers/SpeedChangerFactory.cpp`
- `au3/libraries/au3-time-and-pitch/SpeedChangers/SpeedChangerSwitch.cpp`
- `au3/libraries/au3-time-and-pitch/SpeedChangers/SpeedChangerSwitch.h`
- `au3/libraries/au3-time-and-pitch/SpeedChangers/TimeStretchingSpeedChanger.cpp`
- `au3/libraries/au3-time-and-pitch/SpeedChangers/TimeStretchingSpeedChanger.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/CircularSampleBuffer.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/FourierTransform_pffft.cpp`
- `au3/libraries/au3-time-and-pitch/StaffPad/FourierTransform_pffft.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/SamplesFloat.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdComplexConversions_sse2.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes_neon.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes_scalar.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes_sse2.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/TimeAndPitch.cpp`
- `au3/libraries/au3-time-and-pitch/StaffPad/TimeAndPitch.h`
- `au3/libraries/au3-time-and-pitch/StaffPad/VectorOps.h`
- `au3/libraries/au3-time-and-pitch/StaffPadTimeAndPitch.cpp`
- `au3/libraries/au3-time-and-pitch/StaffPadTimeAndPitch.h`
- `au3/libraries/au3-time-and-pitch/tests/StaffPadTimeAndPitchTest.cpp`
- `au3/libraries/au3-time-and-pitch/tests/TimeAndPitchFakeSource.h`
- `au3/libraries/au3-time-and-pitch/tests/TimeAndPitchRealSource.h`
- `au3/libraries/au3-time-and-pitch/TimeAndPitchExperimentalSettings.cpp`
- `au3/libraries/au3-time-and-pitch/TimeAndPitchExperimentalSettings.h`
- `au3/libraries/au3-time-and-pitch/TimeAndPitchInterface.cpp`
- `au3/libraries/au3-time-and-pitch/TimeAndPitchInterface.h`

</details>

<details><summary><b>au3/libraries/au3-time-frequency-selection</b> — 6 files</summary>

- `au3/libraries/au3-time-frequency-selection/ProjectSelectionManager.cpp`
- `au3/libraries/au3-time-frequency-selection/ProjectSelectionManager.h`
- `au3/libraries/au3-time-frequency-selection/SelectedRegion.cpp`
- `au3/libraries/au3-time-frequency-selection/SelectedRegion.h`
- `au3/libraries/au3-time-frequency-selection/ViewInfo.cpp`
- `au3/libraries/au3-time-frequency-selection/ViewInfo.h`

</details>

<details><summary><b>au3/libraries/au3-time-track</b> — 2 files</summary>

- `au3/libraries/au3-time-track/TimeTrack.cpp`
- `au3/libraries/au3-time-track/TimeTrack.h`

</details>

<details><summary><b>au3/libraries/au3-track</b> — 12 files</summary>

- `au3/libraries/au3-track/ChannelAttachments.cpp`
- `au3/libraries/au3-track/ChannelAttachments.h`
- `au3/libraries/au3-track/PendingTracks.cpp`
- `au3/libraries/au3-track/PendingTracks.h`
- `au3/libraries/au3-track/TimeWarper.cpp`
- `au3/libraries/au3-track/TimeWarper.h`
- `au3/libraries/au3-track/Track.cpp`
- `au3/libraries/au3-track/Track.h`
- `au3/libraries/au3-track/TrackAttachment.cpp`
- `au3/libraries/au3-track/TrackAttachment.h`
- `au3/libraries/au3-track/UndoTracks.cpp`
- `au3/libraries/au3-track/UndoTracks.h`

</details>

<details><summary><b>au3/libraries/au3-track-selection</b> — 2 files</summary>

- `au3/libraries/au3-track-selection/TrackFocus.cpp`
- `au3/libraries/au3-track-selection/TrackFocus.h`

</details>

<details><summary><b>au3/libraries/au3-transactions</b> — 2 files</summary>

- `au3/libraries/au3-transactions/TransactionScope.cpp`
- `au3/libraries/au3-transactions/TransactionScope.h`

</details>

<details><summary><b>au3/libraries/au3-url-schemes</b> — 4 files</summary>

- `au3/libraries/au3-url-schemes/SchemeRegistrar.cpp`
- `au3/libraries/au3-url-schemes/URLSchemesRegistry.cpp`
- `au3/libraries/au3-url-schemes/URLSchemesRegistry.h`
- `au3/libraries/au3-url-schemes/win/SchemeRegistrar.cpp`

</details>

<details><summary><b>au3/libraries/au3-utility</b> — 48 files</summary>

- `au3/libraries/au3-utility/AppEvents.cpp`
- `au3/libraries/au3-utility/AppEvents.h`
- `au3/libraries/au3-utility/BufferedStreamReader.cpp`
- `au3/libraries/au3-utility/BufferedStreamReader.h`
- `au3/libraries/au3-utility/Callable.cpp`
- `au3/libraries/au3-utility/Callable.h`
- `au3/libraries/au3-utility/CFResources.cpp`
- `au3/libraries/au3-utility/CFResources.h`
- `au3/libraries/au3-utility/CommandLineArgs.cpp`
- `au3/libraries/au3-utility/CommandLineArgs.h`
- `au3/libraries/au3-utility/Composite.cpp`
- `au3/libraries/au3-utility/Composite.h`
- `au3/libraries/au3-utility/CRTPBase.h`
- `au3/libraries/au3-utility/GlobalVariable.h`
- `au3/libraries/au3-utility/IteratorX.cpp`
- `au3/libraries/au3-utility/IteratorX.h`
- `au3/libraries/au3-utility/LockFreeQueue.h`
- `au3/libraries/au3-utility/MapToPositiveHalfIndex.h`
- `au3/libraries/au3-utility/MathApprox.h`
- `au3/libraries/au3-utility/MemoryStream.cpp`
- `au3/libraries/au3-utility/MemoryStream.h`
- `au3/libraries/au3-utility/MemoryX.cpp`
- `au3/libraries/au3-utility/MemoryX.h`
- `au3/libraries/au3-utility/MessageBuffer.h`
- `au3/libraries/au3-utility/ModuleConstants.cpp`
- `au3/libraries/au3-utility/ModuleConstants.h`
- `au3/libraries/au3-utility/Observer.cpp`
- `au3/libraries/au3-utility/Observer.h`
- `au3/libraries/au3-utility/PackedArray.h`
- `au3/libraries/au3-utility/spinlock.h`
- `au3/libraries/au3-utility/tests/CallableTest.cpp`
- `au3/libraries/au3-utility/tests/CompositeTest.cpp`
- `au3/libraries/au3-utility/tests/MathApproxTest.cpp`
- `au3/libraries/au3-utility/tests/TupleTest.cpp`
- `au3/libraries/au3-utility/tests/TypeEnumeratorTest.cpp`
- `au3/libraries/au3-utility/tests/VariantTest.cpp`
- `au3/libraries/au3-utility/Tuple.cpp`
- `au3/libraries/au3-utility/Tuple.h`
- `au3/libraries/au3-utility/TypedAny.h`
- `au3/libraries/au3-utility/TypeEnumerator.cpp`
- `au3/libraries/au3-utility/TypeEnumerator.h`
- `au3/libraries/au3-utility/TypeList.cpp`
- `au3/libraries/au3-utility/TypeList.h`
- `au3/libraries/au3-utility/TypeListVisitor.h`
- `au3/libraries/au3-utility/TypeSwitch.cpp`
- `au3/libraries/au3-utility/TypeSwitch.h`
- `au3/libraries/au3-utility/Variant.cpp`
- `au3/libraries/au3-utility/Variant.h`

</details>

<details><summary><b>au3/libraries/au3-uuid</b> — 2 files</summary>

- `au3/libraries/au3-uuid/Uuid.cpp`
- `au3/libraries/au3-uuid/Uuid.h`

</details>

<details><summary><b>au3/libraries/au3-viewport</b> — 2 files</summary>

- `au3/libraries/au3-viewport/Viewport.cpp`
- `au3/libraries/au3-viewport/Viewport.h`

</details>

<details><summary><b>au3/libraries/au3-vst</b> — 9 files</summary>

- `au3/libraries/au3-vst/aeffectx.h`
- `au3/libraries/au3-vst/VSTEffectBase.cpp`
- `au3/libraries/au3-vst/VSTEffectBase.h`
- `au3/libraries/au3-vst/VSTEffectsModule.cpp`
- `au3/libraries/au3-vst/VSTEffectsModule.h`
- `au3/libraries/au3-vst/VSTInstance.cpp`
- `au3/libraries/au3-vst/VSTInstance.h`
- `au3/libraries/au3-vst/VSTWrapper.cpp`
- `au3/libraries/au3-vst/VSTWrapper.h`

</details>

<details><summary><b>au3/libraries/au3-vst3</b> — 20 files</summary>

- `au3/libraries/au3-vst3/AudacityVst3HostApplication.cpp`
- `au3/libraries/au3-vst3/AudacityVst3HostApplication.h`
- `au3/libraries/au3-vst3/internal/ConnectionProxy.cpp`
- `au3/libraries/au3-vst3/internal/ConnectionProxy.h`
- `au3/libraries/au3-vst3/memorystream.cpp`
- `au3/libraries/au3-vst3/memorystream.h`
- `au3/libraries/au3-vst3/module_linux.cpp`
- `au3/libraries/au3-vst3/module_win32.cpp`
- `au3/libraries/au3-vst3/VST3EffectBase.cpp`
- `au3/libraries/au3-vst3/VST3EffectBase.h`
- `au3/libraries/au3-vst3/VST3EffectsModule.cpp`
- `au3/libraries/au3-vst3/VST3EffectsModule.h`
- `au3/libraries/au3-vst3/VST3Instance.cpp`
- `au3/libraries/au3-vst3/VST3Instance.h`
- `au3/libraries/au3-vst3/VST3ParameterExtraction.cpp`
- `au3/libraries/au3-vst3/VST3ParameterExtraction.h`
- `au3/libraries/au3-vst3/VST3Utils.cpp`
- `au3/libraries/au3-vst3/VST3Utils.h`
- `au3/libraries/au3-vst3/VST3Wrapper.cpp`
- `au3/libraries/au3-vst3/VST3Wrapper.h`

</details>

<details><summary><b>au3/libraries/au3-wave-track</b> — 20 files</summary>

- `au3/libraries/au3-wave-track/SampleBlock.cpp`
- `au3/libraries/au3-wave-track/SampleBlock.h`
- `au3/libraries/au3-wave-track/Sequence.cpp`
- `au3/libraries/au3-wave-track/Sequence.h`
- `au3/libraries/au3-wave-track/TimeStretching.cpp`
- `au3/libraries/au3-wave-track/TimeStretching.h`
- `au3/libraries/au3-wave-track/WaveChannelUtilities.cpp`
- `au3/libraries/au3-wave-track/WaveChannelUtilities.h`
- `au3/libraries/au3-wave-track/WaveChannelViewConstants.cpp`
- `au3/libraries/au3-wave-track/WaveChannelViewConstants.h`
- `au3/libraries/au3-wave-track/WaveClip.cpp`
- `au3/libraries/au3-wave-track/WaveClip.h`
- `au3/libraries/au3-wave-track/WaveClipUtilities.cpp`
- `au3/libraries/au3-wave-track/WaveClipUtilities.h`
- `au3/libraries/au3-wave-track/WaveTrack.cpp`
- `au3/libraries/au3-wave-track/WaveTrack.h`
- `au3/libraries/au3-wave-track/WaveTrackSink.cpp`
- `au3/libraries/au3-wave-track/WaveTrackSink.h`
- `au3/libraries/au3-wave-track/WaveTrackUtilities.cpp`
- `au3/libraries/au3-wave-track/WaveTrackUtilities.h`

</details>

<details><summary><b>au3/libraries/au3-wave-track-fft</b> — 2 files</summary>

- `au3/libraries/au3-wave-track-fft/TrackSpectrumTransformer.cpp`
- `au3/libraries/au3-wave-track-fft/TrackSpectrumTransformer.h`

</details>

<details><summary><b>au3/libraries/au3-wave-track-paint</b> — 13 files</summary>

- `au3/libraries/au3-wave-track-paint/GraphicsDataCache.cpp`
- `au3/libraries/au3-wave-track-paint/GraphicsDataCache.h`
- `au3/libraries/au3-wave-track-paint/PixelSampleMapper.cpp`
- `au3/libraries/au3-wave-track-paint/PixelSampleMapper.h`
- `au3/libraries/au3-wave-track-paint/tests/GraphicsDataCacheTests.cpp`
- `au3/libraries/au3-wave-track-paint/waveform/WaveBitmapCache.cpp`
- `au3/libraries/au3-wave-track-paint/waveform/WaveBitmapCache.h`
- `au3/libraries/au3-wave-track-paint/waveform/WaveData.cpp`
- `au3/libraries/au3-wave-track-paint/waveform/WaveData.h`
- `au3/libraries/au3-wave-track-paint/waveform/WaveDataCache.cpp`
- `au3/libraries/au3-wave-track-paint/waveform/WaveDataCache.h`
- `au3/libraries/au3-wave-track-paint/waveform/WavePaintParameters.cpp`
- `au3/libraries/au3-wave-track-paint/waveform/WavePaintParameters.h`

</details>

<details><summary><b>au3/libraries/au3-wave-track-settings</b> — 2 files</summary>

- `au3/libraries/au3-wave-track-settings/WaveformSettings.cpp`
- `au3/libraries/au3-wave-track-settings/WaveformSettings.h`

</details>

<details><summary><b>au3/libraries/au3-wx-init</b> — 34 files</summary>

- `au3/libraries/au3-wx-init/AccessibleLinksFormatter.cpp`
- `au3/libraries/au3-wx-init/AccessibleLinksFormatter.h`
- `au3/libraries/au3-wx-init/AudacityMessageBox.cpp`
- `au3/libraries/au3-wx-init/AudacityMessageBox.h`
- `au3/libraries/au3-wx-init/ErrorDialog.cpp`
- `au3/libraries/au3-wx-init/ErrorDialog.h`
- `au3/libraries/au3-wx-init/ErrorReportDialog.cpp`
- `au3/libraries/au3-wx-init/ErrorReportDialog.h`
- `au3/libraries/au3-wx-init/HelpSystem.cpp`
- `au3/libraries/au3-wx-init/HelpSystem.h`
- `au3/libraries/au3-wx-init/HelpText.cpp`
- `au3/libraries/au3-wx-init/HelpText.h`
- `au3/libraries/au3-wx-init/HtmlWindow.cpp`
- `au3/libraries/au3-wx-init/HtmlWindow.h`
- `au3/libraries/au3-wx-init/Journal.cpp`
- `au3/libraries/au3-wx-init/Journal.h`
- `au3/libraries/au3-wx-init/JournalOutput.cpp`
- `au3/libraries/au3-wx-init/JournalOutput.h`
- `au3/libraries/au3-wx-init/JournalRegistry.cpp`
- `au3/libraries/au3-wx-init/JournalRegistry.h`
- `au3/libraries/au3-wx-init/LogWindow.cpp`
- `au3/libraries/au3-wx-init/LogWindow.h`
- `au3/libraries/au3-wx-init/MultiDialog.cpp`
- `au3/libraries/au3-wx-init/MultiDialog.h`
- `au3/libraries/au3-wx-init/ProgressDialog.cpp`
- `au3/libraries/au3-wx-init/ProgressDialog.h`
- `au3/libraries/au3-wx-init/SelectFile.cpp`
- `au3/libraries/au3-wx-init/SelectFile.h`
- `au3/libraries/au3-wx-init/SettingsWX.cpp`
- `au3/libraries/au3-wx-init/SettingsWX.h`
- `au3/libraries/au3-wx-init/wxWidgetsBasicUI.cpp`
- `au3/libraries/au3-wx-init/wxWidgetsBasicUI.h`
- `au3/libraries/au3-wx-init/wxWidgetsWindowPlacement.cpp`
- `au3/libraries/au3-wx-init/wxWidgetsWindowPlacement.h`

</details>

<details><summary><b>au3/libraries/au3-wx-wrappers</b> — 19 files</summary>

- `au3/libraries/au3-wx-wrappers/AccessibilityUtils.cpp`
- `au3/libraries/au3-wx-wrappers/AccessibilityUtils.h`
- `au3/libraries/au3-wx-wrappers/AudacityDontAskAgainMessageDialog.cpp`
- `au3/libraries/au3-wx-wrappers/AudacityDontAskAgainMessageDialog.h`
- `au3/libraries/au3-wx-wrappers/AudacityTextEntryDialog.cpp`
- `au3/libraries/au3-wx-wrappers/AudacityTextEntryDialog.h`
- `au3/libraries/au3-wx-wrappers/FileDialog/FileDialog.cpp`
- `au3/libraries/au3-wx-wrappers/FileDialog/FileDialog.h`
- `au3/libraries/au3-wx-wrappers/FileDialog/gtk/FileDialogPrivate.cpp`
- `au3/libraries/au3-wx-wrappers/FileDialog/gtk/FileDialogPrivate.h`
- `au3/libraries/au3-wx-wrappers/FileDialog/mac/FileDialogPrivate.h`
- `au3/libraries/au3-wx-wrappers/FileDialog/win/FileDialogPrivate.cpp`
- `au3/libraries/au3-wx-wrappers/FileDialog/win/FileDialogPrivate.h`
- `au3/libraries/au3-wx-wrappers/SpinControl.cpp`
- `au3/libraries/au3-wx-wrappers/SpinControl.h`
- `au3/libraries/au3-wx-wrappers/WindowAccessible.cpp`
- `au3/libraries/au3-wx-wrappers/WindowAccessible.h`
- `au3/libraries/au3-wx-wrappers/wxPanelWrapper.cpp`
- `au3/libraries/au3-wx-wrappers/wxPanelWrapper.h`

</details>

<details><summary><b>au3/libraries/au3-xml</b> — 10 files</summary>

- `au3/libraries/au3-xml/XMLAttributeValueView.cpp`
- `au3/libraries/au3-xml/XMLAttributeValueView.h`
- `au3/libraries/au3-xml/XMLFileReader.cpp`
- `au3/libraries/au3-xml/XMLFileReader.h`
- `au3/libraries/au3-xml/XMLMethodRegistry.cpp`
- `au3/libraries/au3-xml/XMLMethodRegistry.h`
- `au3/libraries/au3-xml/XMLTagHandler.cpp`
- `au3/libraries/au3-xml/XMLTagHandler.h`
- `au3/libraries/au3-xml/XMLWriter.cpp`
- `au3/libraries/au3-xml/XMLWriter.h`

</details>


#### B.2 `au3/src/` — AU3 application layer

### au3/src (grouped)

735 source files (`.cpp/.h/.qml/.ny`) under `au3/src/`.

<details><summary><b>au3/src/(root)</b> — 174 files</summary>

- `au3/src/AboutDialog.cpp`
- `au3/src/AboutDialog.h`
- `au3/src/AboutDialogGPLv2Text.cpp`
- `au3/src/AboutDialogGPLv3Text.cpp`
- `au3/src/ActiveProject.cpp`
- `au3/src/ActiveProject.h`
- `au3/src/AdornedRulerPanel.cpp`
- `au3/src/AdornedRulerPanel.h`
- `au3/src/AudacityApp.cpp`
- `au3/src/AudacityApp.h`
- `au3/src/AudacityFileConfig.cpp`
- `au3/src/AudacityFileConfig.h`
- `au3/src/AudacityHeaders.cpp`
- `au3/src/AudacityHeaders.h`
- `au3/src/AudioPasteDialog.cpp`
- `au3/src/AudioPasteDialog.h`
- `au3/src/AutoRecoveryDialog.cpp`
- `au3/src/AutoRecoveryDialog.h`
- `au3/src/BatchCommandDialog.cpp`
- `au3/src/BatchCommandDialog.h`
- `au3/src/BatchCommands.cpp`
- `au3/src/BatchCommands.h`
- `au3/src/BatchProcessDialog.cpp`
- `au3/src/BatchProcessDialog.h`
- `au3/src/Benchmark.cpp`
- `au3/src/Benchmark.h`
- `au3/src/CellularPanel.cpp`
- `au3/src/CellularPanel.h`
- `au3/src/Clipboard.cpp`
- `au3/src/Clipboard.h`
- `au3/src/CommonCommandFlags.cpp`
- `au3/src/CommonCommandFlags.h`
- `au3/src/CrashReport.cpp`
- `au3/src/CrashReport.h`
- `au3/src/CrossFade.cpp`
- `au3/src/CrossFade.h`
- `au3/src/Dependencies.cpp`
- `au3/src/Dependencies.h`
- `au3/src/Diags.cpp`
- `au3/src/Diags.h`
- `au3/src/DoEffect.cpp`
- `au3/src/DoEffect.h`
- `au3/src/DropoutDetector.cpp`
- `au3/src/DropTarget.cpp`
- `au3/src/EffectAndCommandPluginManager.cpp`
- `au3/src/EffectAndCommandPluginManager.h`
- `au3/src/EnvelopeEditor.cpp`
- `au3/src/EnvelopeEditor.h`
- `au3/src/ExportLabelTrack.cpp`
- `au3/src/FrameStatisticsDialog.cpp`
- `au3/src/FrameStatisticsDialog.h`
- `au3/src/FreqWindow.cpp`
- `au3/src/FreqWindow.h`
- `au3/src/HelpUtilities.cpp`
- `au3/src/HelpUtilities.h`
- `au3/src/HistoryWindow.cpp`
- `au3/src/HistoryWindow.h`
- `au3/src/HitTestResult.h`
- `au3/src/IncompatiblePluginsDialog.cpp`
- `au3/src/IncompatiblePluginsDialog.h`
- `au3/src/JournalEvents.cpp`
- `au3/src/JournalEvents.h`
- `au3/src/JournalWindowPaths.cpp`
- `au3/src/JournalWindowPaths.h`
- `au3/src/KeyboardCapture.cpp`
- `au3/src/KeyboardCapture.h`
- `au3/src/LabelDialog.cpp`
- `au3/src/LabelDialog.h`
- `au3/src/LangChoice.cpp`
- `au3/src/LangChoice.h`
- `au3/src/Legacy.cpp`
- `au3/src/Legacy.h`
- `au3/src/ListNavigationEnabled.cpp`
- `au3/src/ListNavigationEnabled.h`
- `au3/src/ListNavigationPanel.cpp`
- `au3/src/ListNavigationPanel.h`
- `au3/src/MenuCreator.cpp`
- `au3/src/MenuCreator.h`
- `au3/src/MixerBoard.cpp`
- `au3/src/MixerBoard.h`
- `au3/src/MouseWheelHandler.cpp`
- `au3/src/MovableControl.cpp`
- `au3/src/MovableControl.h`
- `au3/src/NoteTrackEditing.cpp`
- `au3/src/PluginDataModel.cpp`
- `au3/src/PluginDataModel.h`
- `au3/src/PluginDataViewCtrl.cpp`
- `au3/src/PluginDataViewCtrl.h`
- `au3/src/PluginRegistrationDialog.cpp`
- `au3/src/PluginRegistrationDialog.h`
- `au3/src/PluginStartupRegistration.cpp`
- `au3/src/PluginStartupRegistration.h`
- `au3/src/Profiler.cpp`
- `au3/src/Profiler.h`
- `au3/src/ProjectAudioManager.cpp`
- `au3/src/ProjectAudioManager.h`
- `au3/src/ProjectFileManager.cpp`
- `au3/src/ProjectFileManager.h`
- `au3/src/ProjectFSCK.cpp`
- `au3/src/ProjectFSCK.h`
- `au3/src/ProjectManager.cpp`
- `au3/src/ProjectManager.h`
- `au3/src/ProjectSettings.cpp`
- `au3/src/ProjectSettings.h`
- `au3/src/ProjectTempoListener.cpp`
- `au3/src/ProjectTimeRuler.cpp`
- `au3/src/ProjectTimeRuler.h`
- `au3/src/ProjectWindow.cpp`
- `au3/src/ProjectWindow.h`
- `au3/src/ProjectWindowBase.cpp`
- `au3/src/ProjectWindowBase.h`
- `au3/src/ProjectWindows.cpp`
- `au3/src/ProjectWindows.h`
- `au3/src/RealtimeEffectPanel.cpp`
- `au3/src/RealtimeEffectPanel.h`
- `au3/src/RefreshCode.h`
- `au3/src/ScrubState.cpp`
- `au3/src/ScrubState.h`
- `au3/src/SelectUtilities.cpp`
- `au3/src/SelectUtilities.h`
- `au3/src/ShuttleGetDefinition.cpp`
- `au3/src/ShuttleGetDefinition.h`
- `au3/src/SoundActivatedRecord.cpp`
- `au3/src/SoundActivatedRecord.h`
- `au3/src/SpectralDataDialog.cpp`
- `au3/src/SpectralDataManager.cpp`
- `au3/src/SpectralDataManager.h`
- `au3/src/SseMathFuncs.cpp`
- `au3/src/SseMathFuncs.h`
- `au3/src/TagsEditor.cpp`
- `au3/src/TagsEditor.h`
- `au3/src/ThemedWrappers.h`
- `au3/src/TimeDialog.cpp`
- `au3/src/TimeDialog.h`
- `au3/src/TimeDisplayMode.cpp`
- `au3/src/TimeDisplayMode.h`
- `au3/src/TimerRecordDialog.cpp`
- `au3/src/TimerRecordDialog.h`
- `au3/src/TimerRecordExportDialog.cpp`
- `au3/src/TimerRecordExportDialog.h`
- `au3/src/TimeTrackEditing.cpp`
- `au3/src/TrackArt.cpp`
- `au3/src/TrackArt.h`
- `au3/src/TrackArtist.cpp`
- `au3/src/TrackArtist.h`
- `au3/src/TrackInfo.cpp`
- `au3/src/TrackInfo.h`
- `au3/src/TrackPanel.cpp`
- `au3/src/TrackPanel.h`
- `au3/src/TrackPanelAx.cpp`
- `au3/src/TrackPanelAx.h`
- `au3/src/TrackPanelCell.cpp`
- `au3/src/TrackPanelCell.h`
- `au3/src/TrackPanelConstants.h`
- `au3/src/TrackPanelDrawable.cpp`
- `au3/src/TrackPanelDrawable.h`
- `au3/src/TrackPanelDrawingContext.h`
- `au3/src/TrackPanelMouseEvent.h`
- `au3/src/TrackPanelResizeHandle.cpp`
- `au3/src/TrackPanelResizeHandle.h`
- `au3/src/TrackPanelResizerCell.cpp`
- `au3/src/TrackPanelResizerCell.h`
- `au3/src/TrackUtilities.cpp`
- `au3/src/TrackUtilities.h`
- `au3/src/TransportUtilities.cpp`
- `au3/src/TransportUtilities.h`
- `au3/src/UIHandle.cpp`
- `au3/src/UIHandle.h`
- `au3/src/VoiceKey.cpp`
- `au3/src/VoiceKey.h`
- `au3/src/WaveTrackLocation.cpp`
- `au3/src/WaveTrackLocation.h`
- `au3/src/WhatsNewDialog.cpp`
- `au3/src/WhatsNewDialog.h`

</details>

<details><summary><b>au3/src/commands</b> — 64 files</summary>

- `au3/src/commands/AppCommandEvent.cpp`
- `au3/src/commands/AppCommandEvent.h`
- `au3/src/commands/AudacityCommand.cpp`
- `au3/src/commands/AudacityCommand.h`
- `au3/src/commands/BatchEvalCommand.cpp`
- `au3/src/commands/BatchEvalCommand.h`
- `au3/src/commands/Command.cpp`
- `au3/src/commands/Command.h`
- `au3/src/commands/CommandBuilder.cpp`
- `au3/src/commands/CommandBuilder.h`
- `au3/src/commands/CommandDirectory.cpp`
- `au3/src/commands/CommandDirectory.h`
- `au3/src/commands/CommandDispatch.cpp`
- `au3/src/commands/CommandDispatch.h`
- `au3/src/commands/CommandHandler.cpp`
- `au3/src/commands/CommandHandler.h`
- `au3/src/commands/CommandManagerWindowClasses.cpp`
- `au3/src/commands/CommandManagerWindowClasses.h`
- `au3/src/commands/CommandMisc.h`
- `au3/src/commands/CommandSignature.cpp`
- `au3/src/commands/CommandSignature.h`
- `au3/src/commands/CommandType.cpp`
- `au3/src/commands/CommandType.h`
- `au3/src/commands/CompareAudioCommand.cpp`
- `au3/src/commands/CompareAudioCommand.h`
- `au3/src/commands/Demo.cpp`
- `au3/src/commands/Demo.h`
- `au3/src/commands/DragCommand.cpp`
- `au3/src/commands/DragCommand.h`
- `au3/src/commands/GetInfoCommand.cpp`
- `au3/src/commands/GetInfoCommand.h`
- `au3/src/commands/GetTrackInfoCommand.cpp`
- `au3/src/commands/GetTrackInfoCommand.h`
- `au3/src/commands/HelpCommand.cpp`
- `au3/src/commands/HelpCommand.h`
- `au3/src/commands/ImportExportCommands.cpp`
- `au3/src/commands/ImportExportCommands.h`
- `au3/src/commands/LoadCommands.cpp`
- `au3/src/commands/LoadCommands.h`
- `au3/src/commands/MessageCommand.cpp`
- `au3/src/commands/MessageCommand.h`
- `au3/src/commands/OpenSaveCommands.cpp`
- `au3/src/commands/OpenSaveCommands.h`
- `au3/src/commands/PreferenceCommands.cpp`
- `au3/src/commands/PreferenceCommands.h`
- `au3/src/commands/ResponseQueue.cpp`
- `au3/src/commands/ResponseQueue.h`
- `au3/src/commands/ScriptCommandRelay.cpp`
- `au3/src/commands/ScriptCommandRelay.h`
- `au3/src/commands/SelectCommand.cpp`
- `au3/src/commands/SelectCommand.h`
- `au3/src/commands/SetClipCommand.cpp`
- `au3/src/commands/SetClipCommand.h`
- `au3/src/commands/SetEnvelopeCommand.cpp`
- `au3/src/commands/SetEnvelopeCommand.h`
- `au3/src/commands/SetLabelCommand.cpp`
- `au3/src/commands/SetLabelCommand.h`
- `au3/src/commands/SetProjectCommand.cpp`
- `au3/src/commands/SetProjectCommand.h`
- `au3/src/commands/SetTrackInfoCommand.cpp`
- `au3/src/commands/SetTrackInfoCommand.h`
- `au3/src/commands/Validators.h`
- `au3/src/commands/wxCommandTargets.cpp`
- `au3/src/commands/wxCommandTargets.h`

</details>

<details><summary><b>au3/src/effects</b> — 154 files</summary>

- `au3/src/effects/Amplify.cpp`
- `au3/src/effects/Amplify.h`
- `au3/src/effects/audiounits/AUControl.h`
- `au3/src/effects/audiounits/AudioUnitEditor.cpp`
- `au3/src/effects/audiounits/AudioUnitEditor.h`
- `au3/src/effects/audiounits/AudioUnitEffect.cpp`
- `au3/src/effects/audiounits/AudioUnitEffect.h`
- `au3/src/effects/audiounits/AudioUnitEffectOptionsDialog.cpp`
- `au3/src/effects/audiounits/AudioUnitEffectOptionsDialog.h`
- `au3/src/effects/BasicEffectUIServices.cpp`
- `au3/src/effects/BasicEffectUIServices.h`
- `au3/src/effects/BassTreble.cpp`
- `au3/src/effects/BassTreble.h`
- `au3/src/effects/ChangePitch.cpp`
- `au3/src/effects/ChangePitch.h`
- `au3/src/effects/ChangeSpeed.cpp`
- `au3/src/effects/ChangeSpeed.h`
- `au3/src/effects/ChangeTempo.cpp`
- `au3/src/effects/ChangeTempo.h`
- `au3/src/effects/ClickRemoval.cpp`
- `au3/src/effects/ClickRemoval.h`
- `au3/src/effects/ClipIndicatorPanel.cpp`
- `au3/src/effects/ClipIndicatorPanel.h`
- `au3/src/effects/CompressionMeterPanel.cpp`
- `au3/src/effects/CompressionMeterPanel.h`
- `au3/src/effects/CompressorEditor.cpp`
- `au3/src/effects/CompressorEditor.h`
- `au3/src/effects/Contrast.cpp`
- `au3/src/effects/Contrast.h`
- `au3/src/effects/Distortion.cpp`
- `au3/src/effects/Distortion.h`
- `au3/src/effects/DtmfGen.cpp`
- `au3/src/effects/DtmfGen.h`
- `au3/src/effects/DynamicRangeProcessorEditor.cpp`
- `au3/src/effects/DynamicRangeProcessorEditor.h`
- `au3/src/effects/DynamicRangeProcessorEffectUtils.cpp`
- `au3/src/effects/DynamicRangeProcessorEffectUtils.h`
- `au3/src/effects/DynamicRangeProcessorHistoryPanel.cpp`
- `au3/src/effects/DynamicRangeProcessorHistoryPanel.h`
- `au3/src/effects/DynamicRangeProcessorPanelCommon.cpp`
- `au3/src/effects/DynamicRangeProcessorPanelCommon.h`
- `au3/src/effects/DynamicRangeProcessorTransferFunctionPanel.cpp`
- `au3/src/effects/DynamicRangeProcessorTransferFunctionPanel.h`
- `au3/src/effects/Echo.cpp`
- `au3/src/effects/Echo.h`
- `au3/src/effects/EffectEditor.cpp`
- `au3/src/effects/EffectEditor.h`
- `au3/src/effects/EffectPresetDialog.cpp`
- `au3/src/effects/EffectPresetDialog.h`
- `au3/src/effects/EffectPreview.cpp`
- `au3/src/effects/EffectPreview.h`
- `au3/src/effects/EffectUI.cpp`
- `au3/src/effects/EffectUI.h`
- `au3/src/effects/EffectUIServices.cpp`
- `au3/src/effects/EffectUIServices.h`
- `au3/src/effects/Equalization.cpp`
- `au3/src/effects/Equalization.h`
- `au3/src/effects/EqualizationCurvesDialog.cpp`
- `au3/src/effects/EqualizationCurvesDialog.h`
- `au3/src/effects/EqualizationPanel.cpp`
- `au3/src/effects/EqualizationPanel.h`
- `au3/src/effects/EqualizationUI.cpp`
- `au3/src/effects/EqualizationUI.h`
- `au3/src/effects/FindClipping.cpp`
- `au3/src/effects/FindClipping.h`
- `au3/src/effects/ladspa/LadspaEditor.cpp`
- `au3/src/effects/ladspa/LadspaEditor.h`
- `au3/src/effects/ladspa/LadspaEffect.cpp`
- `au3/src/effects/ladspa/LadspaEffect.h`
- `au3/src/effects/ladspa/LadspaEffectOptionsDialog.cpp`
- `au3/src/effects/ladspa/LadspaEffectOptionsDialog.h`
- `au3/src/effects/LegacyCompressor.cpp`
- `au3/src/effects/LegacyCompressor.h`
- `au3/src/effects/Limiter.cpp`
- `au3/src/effects/Limiter.h`
- `au3/src/effects/LimiterEditor.cpp`
- `au3/src/effects/LimiterEditor.h`
- `au3/src/effects/Loudness.cpp`
- `au3/src/effects/Loudness.h`
- `au3/src/effects/lv2/LV2Editor.cpp`
- `au3/src/effects/lv2/LV2Editor.h`
- `au3/src/effects/lv2/LV2Effect.cpp`
- `au3/src/effects/lv2/LV2Effect.h`
- `au3/src/effects/lv2/LV2EffectMeter.cpp`
- `au3/src/effects/lv2/LV2EffectMeter.h`
- `au3/src/effects/lv2/LV2PreferencesDialog.cpp`
- `au3/src/effects/lv2/LV2PreferencesDialog.h`
- `au3/src/effects/lv2/NativeWindow.h`
- `au3/src/effects/Noise.cpp`
- `au3/src/effects/Noise.h`
- `au3/src/effects/NoiseReduction.cpp`
- `au3/src/effects/NoiseReduction.h`
- `au3/src/effects/Normalize.cpp`
- `au3/src/effects/Normalize.h`
- `au3/src/effects/nyquist/Nyquist.cpp`
- `au3/src/effects/nyquist/Nyquist.h`
- `au3/src/effects/Phaser.cpp`
- `au3/src/effects/Phaser.h`
- `au3/src/effects/RealtimeEffectStateUI.cpp`
- `au3/src/effects/RealtimeEffectStateUI.h`
- `au3/src/effects/RegisterBuiltinEffects.cpp`
- `au3/src/effects/RegisterBuiltinEffects.h`
- `au3/src/effects/Repeat.cpp`
- `au3/src/effects/Repeat.h`
- `au3/src/effects/Reverb.cpp`
- `au3/src/effects/Reverb.h`
- `au3/src/effects/ScienFilter.cpp`
- `au3/src/effects/ScienFilter.h`
- `au3/src/effects/ScoreAlignDialog.cpp`
- `au3/src/effects/ScoreAlignDialog.h`
- `au3/src/effects/Silence.cpp`
- `au3/src/effects/Silence.h`
- `au3/src/effects/StatefulEffectUIServices.cpp`
- `au3/src/effects/StatefulEffectUIServices.h`
- `au3/src/effects/StatelessPerTrackEffect.cpp`
- `au3/src/effects/StatelessPerTrackEffect.h`
- `au3/src/effects/ToneGen.cpp`
- `au3/src/effects/ToneGen.h`
- `au3/src/effects/TruncSilence.cpp`
- `au3/src/effects/TruncSilence.h`
- `au3/src/effects/vamp/LoadVamp.cpp`
- `au3/src/effects/vamp/LoadVamp.h`
- `au3/src/effects/vamp/VampEffect.cpp`
- `au3/src/effects/vamp/VampEffect.h`
- `au3/src/effects/VST/VSTControl.h`
- `au3/src/effects/VST/VSTControlGTK.cpp`
- `au3/src/effects/VST/VSTControlGTK.h`
- `au3/src/effects/VST/VSTControlMSW.cpp`
- `au3/src/effects/VST/VSTControlMSW.h`
- `au3/src/effects/VST/VSTControlOSX.h`
- `au3/src/effects/VST/VSTEditor.cpp`
- `au3/src/effects/VST/VSTEditor.h`
- `au3/src/effects/VST/VSTEffect.cpp`
- `au3/src/effects/VST/VSTEffect.h`
- `au3/src/effects/VST/VSTEffectOptionsDialog.cpp`
- `au3/src/effects/VST/VSTEffectOptionsDialog.h`
- `au3/src/effects/VST3/internal/PlugFrame.cpp`
- `au3/src/effects/VST3/internal/PlugFrame.h`
- `au3/src/effects/VST3/internal/x11/PlugFrame.cpp`
- `au3/src/effects/VST3/internal/x11/PlugFrame.h`
- `au3/src/effects/VST3/internal/x11/RunLoop.cpp`
- `au3/src/effects/VST3/internal/x11/RunLoop.h`
- `au3/src/effects/VST3/internal/x11/SocketWindow.cpp`
- `au3/src/effects/VST3/internal/x11/SocketWindow.h`
- `au3/src/effects/VST3/VST3Editor.cpp`
- `au3/src/effects/VST3/VST3Editor.h`
- `au3/src/effects/VST3/VST3Effect.cpp`
- `au3/src/effects/VST3/VST3Effect.h`
- `au3/src/effects/VST3/VST3OptionsDialog.cpp`
- `au3/src/effects/VST3/VST3OptionsDialog.h`
- `au3/src/effects/VST3/VST3ParametersWindow.cpp`
- `au3/src/effects/VST3/VST3ParametersWindow.h`
- `au3/src/effects/Wahwah.cpp`
- `au3/src/effects/Wahwah.h`

</details>

<details><summary><b>au3/src/export</b> — 10 files</summary>

- `au3/src/export/ExportAudioDialog.cpp`
- `au3/src/export/ExportAudioDialog.h`
- `au3/src/export/ExportFilePanel.cpp`
- `au3/src/export/ExportFilePanel.h`
- `au3/src/export/ExportMixerDialog.cpp`
- `au3/src/export/ExportMixerDialog.h`
- `au3/src/export/ExportMixerPanel.cpp`
- `au3/src/export/ExportMixerPanel.h`
- `au3/src/export/ExportOptionsHandler.cpp`
- `au3/src/export/ExportOptionsHandler.h`

</details>

<details><summary><b>au3/src/import</b> — 12 files</summary>

- `au3/src/import/FormatClassifier.cpp`
- `au3/src/import/FormatClassifier.h`
- `au3/src/import/ImportRaw.cpp`
- `au3/src/import/ImportRaw.h`
- `au3/src/import/ImportStreamDialog.cpp`
- `au3/src/import/ImportStreamDialog.h`
- `au3/src/import/MultiFormatReader.cpp`
- `au3/src/import/MultiFormatReader.h`
- `au3/src/import/RawAudioGuess.cpp`
- `au3/src/import/RawAudioGuess.h`
- `au3/src/import/SpecPowerMeter.cpp`
- `au3/src/import/SpecPowerMeter.h`

</details>

<details><summary><b>au3/src/menus</b> — 16 files</summary>

- `au3/src/menus/ClipMenus.cpp`
- `au3/src/menus/EditMenus.cpp`
- `au3/src/menus/ExtraMenus.cpp`
- `au3/src/menus/FileMenus.cpp`
- `au3/src/menus/HelpMenus.cpp`
- `au3/src/menus/LabelMenus.cpp`
- `au3/src/menus/MenuHelper.cpp`
- `au3/src/menus/MenuHelper.h`
- `au3/src/menus/NavigationMenus.cpp`
- `au3/src/menus/PluginMenus.cpp`
- `au3/src/menus/SelectMenus.cpp`
- `au3/src/menus/TimelineMenus.cpp`
- `au3/src/menus/ToolbarMenus.cpp`
- `au3/src/menus/TrackMenus.cpp`
- `au3/src/menus/TransportMenus.cpp`
- `au3/src/menus/ViewMenus.cpp`

</details>

<details><summary><b>au3/src/prefs</b> — 42 files</summary>

- `au3/src/prefs/ApplicationPrefs.cpp`
- `au3/src/prefs/ApplicationPrefs.h`
- `au3/src/prefs/BatchPrefs.cpp`
- `au3/src/prefs/BatchPrefs.h`
- `au3/src/prefs/DevicePrefs.cpp`
- `au3/src/prefs/DevicePrefs.h`
- `au3/src/prefs/DirectoriesPrefs.cpp`
- `au3/src/prefs/DirectoriesPrefs.h`
- `au3/src/prefs/EffectsPrefs.cpp`
- `au3/src/prefs/EffectsPrefs.h`
- `au3/src/prefs/ExtImportPrefs.cpp`
- `au3/src/prefs/ExtImportPrefs.h`
- `au3/src/prefs/GUIPrefs.cpp`
- `au3/src/prefs/GUIPrefs.h`
- `au3/src/prefs/GUISettings.cpp`
- `au3/src/prefs/GUISettings.h`
- `au3/src/prefs/ImportExportPrefs.cpp`
- `au3/src/prefs/ImportExportPrefs.h`
- `au3/src/prefs/KeyConfigPrefs.cpp`
- `au3/src/prefs/KeyConfigPrefs.h`
- `au3/src/prefs/MidiIOPrefs.cpp`
- `au3/src/prefs/MidiIOPrefs.h`
- `au3/src/prefs/ModulePrefs.cpp`
- `au3/src/prefs/ModulePrefs.h`
- `au3/src/prefs/PlaybackPrefs.cpp`
- `au3/src/prefs/PlaybackPrefs.h`
- `au3/src/prefs/PrefsDialog.cpp`
- `au3/src/prefs/PrefsDialog.h`
- `au3/src/prefs/QualityPrefs.cpp`
- `au3/src/prefs/QualityPrefs.h`
- `au3/src/prefs/RecordingPrefs.cpp`
- `au3/src/prefs/RecordingPrefs.h`
- `au3/src/prefs/SpectrumPrefs.cpp`
- `au3/src/prefs/SpectrumPrefs.h`
- `au3/src/prefs/TracksBehaviorsPrefs.cpp`
- `au3/src/prefs/TracksBehaviorsPrefs.h`
- `au3/src/prefs/TracksPrefs.cpp`
- `au3/src/prefs/TracksPrefs.h`
- `au3/src/prefs/WaveformPrefs.cpp`
- `au3/src/prefs/WaveformPrefs.h`
- `au3/src/prefs/WaveformScale.cpp`
- `au3/src/prefs/WaveformScale.h`

</details>

<details><summary><b>au3/src/toolbars</b> — 34 files</summary>

- `au3/src/toolbars/AudioSetupToolBar.cpp`
- `au3/src/toolbars/AudioSetupToolBar.h`
- `au3/src/toolbars/ControlToolBar.cpp`
- `au3/src/toolbars/ControlToolBar.h`
- `au3/src/toolbars/CutCopyPasteToolBar.cpp`
- `au3/src/toolbars/CutCopyPasteToolBar.h`
- `au3/src/toolbars/DeviceToolBar.cpp`
- `au3/src/toolbars/DeviceToolBar.h`
- `au3/src/toolbars/EditToolBar.cpp`
- `au3/src/toolbars/EditToolBar.h`
- `au3/src/toolbars/MeterToolBar.cpp`
- `au3/src/toolbars/MeterToolBar.h`
- `au3/src/toolbars/SelectionBar.cpp`
- `au3/src/toolbars/SelectionBar.h`
- `au3/src/toolbars/SelectionBarListener.h`
- `au3/src/toolbars/SnappingToolBar.cpp`
- `au3/src/toolbars/SnappingToolBar.h`
- `au3/src/toolbars/SpectralSelectionBar.cpp`
- `au3/src/toolbars/SpectralSelectionBar.h`
- `au3/src/toolbars/SpectralSelectionBarListener.h`
- `au3/src/toolbars/TimeSignatureToolBar.cpp`
- `au3/src/toolbars/TimeSignatureToolBar.h`
- `au3/src/toolbars/TimeToolBar.cpp`
- `au3/src/toolbars/TimeToolBar.h`
- `au3/src/toolbars/ToolBar.cpp`
- `au3/src/toolbars/ToolBar.h`
- `au3/src/toolbars/ToolBarButtons.cpp`
- `au3/src/toolbars/ToolBarButtons.h`
- `au3/src/toolbars/ToolDock.cpp`
- `au3/src/toolbars/ToolDock.h`
- `au3/src/toolbars/ToolManager.cpp`
- `au3/src/toolbars/ToolManager.h`
- `au3/src/toolbars/ToolsToolBar.cpp`
- `au3/src/toolbars/ToolsToolBar.h`

</details>

<details><summary><b>au3/src/tracks</b> — 140 files</summary>

- `au3/src/tracks/labeltrack/ui/LabelDefaultClickHandle.cpp`
- `au3/src/tracks/labeltrack/ui/LabelDefaultClickHandle.h`
- `au3/src/tracks/labeltrack/ui/LabelGlyphHandle.cpp`
- `au3/src/tracks/labeltrack/ui/LabelGlyphHandle.h`
- `au3/src/tracks/labeltrack/ui/LabelTextHandle.cpp`
- `au3/src/tracks/labeltrack/ui/LabelTextHandle.h`
- `au3/src/tracks/labeltrack/ui/LabelTrackControls.cpp`
- `au3/src/tracks/labeltrack/ui/LabelTrackControls.h`
- `au3/src/tracks/labeltrack/ui/LabelTrackShifter.cpp`
- `au3/src/tracks/labeltrack/ui/LabelTrackView.cpp`
- `au3/src/tracks/labeltrack/ui/LabelTrackView.h`
- `au3/src/tracks/labeltrack/ui/LabelTrackVRulerControls.cpp`
- `au3/src/tracks/labeltrack/ui/LabelTrackVRulerControls.h`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackAffordanceControls.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackAffordanceControls.h`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackButtonHandle.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackButtonHandle.h`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackControls.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackControls.h`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackDisplayData.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackDisplayData.h`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackMenuItems.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackShifter.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackSliderHandles.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackSliderHandles.h`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackView.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackView.h`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackVRulerControls.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackVRulerControls.h`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackVZoomHandle.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackVZoomHandle.h`
- `au3/src/tracks/playabletrack/notetrack/ui/StretchHandle.cpp`
- `au3/src/tracks/playabletrack/notetrack/ui/StretchHandle.h`
- `au3/src/tracks/playabletrack/ui/PlayableTrackButtonHandles.cpp`
- `au3/src/tracks/playabletrack/ui/PlayableTrackButtonHandles.h`
- `au3/src/tracks/playabletrack/ui/PlayableTrackControls.cpp`
- `au3/src/tracks/playabletrack/ui/PlayableTrackControls.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/ClipButtonId.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/ClipOverflowButtonHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/ClipOverflowButtonHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/ClipPitchAndSpeedButtonHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/ClipPitchAndSpeedButtonHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/CutlineHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/CutlineHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/HighlitClipButtonHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/HighlitClipButtonHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/LowlitClipButton.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/LowlitClipButton.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/PitchAndSpeedDialog.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/PitchAndSpeedDialog.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/SampleHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/SampleHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/ShuttleGuiScopedSizer.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/SpectrumView.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/SpectrumView.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/SpectrumVRulerControls.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/SpectrumVRulerControls.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/SpectrumVZoomHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/SpectrumVZoomHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveChannelView.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveChannelView.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveChannelVRulerControls.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveChannelVRulerControls.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveChannelVZoomHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveChannelVZoomHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveClipAdjustBorderHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveClipAdjustBorderHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveformAppearance.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveformAppearance.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveformView.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveformView.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveformVRulerControls.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveformVRulerControls.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveformVZoomHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveformVZoomHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackAffordanceControls.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackAffordanceControls.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackAffordanceHandle.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackAffordanceHandle.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackControls.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackControls.h`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackMenuItems.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackShifter.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackSliderHandles.cpp`
- `au3/src/tracks/playabletrack/wavetrack/ui/WaveTrackSliderHandles.h`
- `au3/src/tracks/timetrack/ui/TimeTrackControls.cpp`
- `au3/src/tracks/timetrack/ui/TimeTrackControls.h`
- `au3/src/tracks/timetrack/ui/TimeTrackMenuItems.cpp`
- `au3/src/tracks/timetrack/ui/TimeTrackView.cpp`
- `au3/src/tracks/timetrack/ui/TimeTrackView.h`
- `au3/src/tracks/timetrack/ui/TimeTrackVRulerControls.cpp`
- `au3/src/tracks/timetrack/ui/TimeTrackVRulerControls.h`
- `au3/src/tracks/timetrack/ui/TimeTrackVZoomHandle.cpp`
- `au3/src/tracks/timetrack/ui/TimeTrackVZoomHandle.h`
- `au3/src/tracks/ui/AffordanceHandle.cpp`
- `au3/src/tracks/ui/AffordanceHandle.h`
- `au3/src/tracks/ui/BackgroundCell.cpp`
- `au3/src/tracks/ui/BackgroundCell.h`
- `au3/src/tracks/ui/BrushHandle.cpp`
- `au3/src/tracks/ui/BrushHandle.h`
- `au3/src/tracks/ui/ButtonHandle.cpp`
- `au3/src/tracks/ui/ButtonHandle.h`
- `au3/src/tracks/ui/ChannelView.cpp`
- `au3/src/tracks/ui/ChannelView.h`
- `au3/src/tracks/ui/ChannelVRulerControls.cpp`
- `au3/src/tracks/ui/ChannelVRulerControls.h`
- `au3/src/tracks/ui/CommonChannelView.cpp`
- `au3/src/tracks/ui/CommonChannelView.h`
- `au3/src/tracks/ui/CommonTrackControls.cpp`
- `au3/src/tracks/ui/CommonTrackControls.h`
- `au3/src/tracks/ui/CommonTrackInfo.cpp`
- `au3/src/tracks/ui/CommonTrackInfo.h`
- `au3/src/tracks/ui/CommonTrackPanelCell.cpp`
- `au3/src/tracks/ui/CommonTrackPanelCell.h`
- `au3/src/tracks/ui/EditCursorOverlay.cpp`
- `au3/src/tracks/ui/EditCursorOverlay.h`
- `au3/src/tracks/ui/EnvelopeHandle.cpp`
- `au3/src/tracks/ui/EnvelopeHandle.h`
- `au3/src/tracks/ui/PlayIndicatorOverlay.cpp`
- `au3/src/tracks/ui/PlayIndicatorOverlay.h`
- `au3/src/tracks/ui/Scrubbing.cpp`
- `au3/src/tracks/ui/Scrubbing.h`
- `au3/src/tracks/ui/ScrubUI.cpp`
- `au3/src/tracks/ui/ScrubUI.h`
- `au3/src/tracks/ui/SelectHandle.cpp`
- `au3/src/tracks/ui/SelectHandle.h`
- `au3/src/tracks/ui/SliderHandle.cpp`
- `au3/src/tracks/ui/SliderHandle.h`
- `au3/src/tracks/ui/TextEditHelper.cpp`
- `au3/src/tracks/ui/TextEditHelper.h`
- `au3/src/tracks/ui/TimeShiftHandle.cpp`
- `au3/src/tracks/ui/TimeShiftHandle.h`
- `au3/src/tracks/ui/TrackButtonHandles.cpp`
- `au3/src/tracks/ui/TrackButtonHandles.h`
- `au3/src/tracks/ui/TrackControls.cpp`
- `au3/src/tracks/ui/TrackControls.h`
- `au3/src/tracks/ui/TrackSelectHandle.cpp`
- `au3/src/tracks/ui/TrackSelectHandle.h`
- `au3/src/tracks/ui/ZoomHandle.cpp`
- `au3/src/tracks/ui/ZoomHandle.h`

</details>

<details><summary><b>au3/src/update</b> — 13 files</summary>

- `au3/src/update/NoUpdatesAvailableDialog.cpp`
- `au3/src/update/NoUpdatesAvailableDialog.h`
- `au3/src/update/UpdateDataParser.cpp`
- `au3/src/update/UpdateDataParser.h`
- `au3/src/update/UpdateManager.cpp`
- `au3/src/update/UpdateManager.h`
- `au3/src/update/UpdateNoticeDialog.cpp`
- `au3/src/update/UpdateNoticeDialog.h`
- `au3/src/update/UpdatePopupDialog.cpp`
- `au3/src/update/UpdatePopupDialog.h`
- `au3/src/update/VersionId.cpp`
- `au3/src/update/VersionId.h`
- `au3/src/update/VersionPatch.h`

</details>

<details><summary><b>au3/src/widgets</b> — 76 files</summary>

- `au3/src/widgets/AButton.cpp`
- `au3/src/widgets/AButton.h`
- `au3/src/widgets/ASlider.cpp`
- `au3/src/widgets/ASlider.h`
- `au3/src/widgets/AttachableScrollBar.cpp`
- `au3/src/widgets/AttachableScrollBar.h`
- `au3/src/widgets/auStaticText.cpp`
- `au3/src/widgets/auStaticText.h`
- `au3/src/widgets/BackedPanel.cpp`
- `au3/src/widgets/BackedPanel.h`
- `au3/src/widgets/BasicMenu.cpp`
- `au3/src/widgets/BasicMenu.h`
- `au3/src/widgets/BeatsFormat.cpp`
- `au3/src/widgets/BeatsFormat.h`
- `au3/src/widgets/CustomUpdater.cpp`
- `au3/src/widgets/CustomUpdater.h`
- `au3/src/widgets/CustomUpdaterPosition.cpp`
- `au3/src/widgets/CustomUpdaterPosition.h`
- `au3/src/widgets/CustomUpdaterValue.cpp`
- `au3/src/widgets/CustomUpdaterValue.h`
- `au3/src/widgets/FileHistory.cpp`
- `au3/src/widgets/FileHistory.h`
- `au3/src/widgets/FreqGauge.cpp`
- `au3/src/widgets/FreqGauge.h`
- `au3/src/widgets/GeneratedUpdater.cpp`
- `au3/src/widgets/GeneratedUpdater.h`
- `au3/src/widgets/Grabber.cpp`
- `au3/src/widgets/Grabber.h`
- `au3/src/widgets/Grid.cpp`
- `au3/src/widgets/Grid.h`
- `au3/src/widgets/ImageRoll.cpp`
- `au3/src/widgets/ImageRoll.h`
- `au3/src/widgets/IntFormat.cpp`
- `au3/src/widgets/IntFormat.h`
- `au3/src/widgets/KeyView.cpp`
- `au3/src/widgets/KeyView.h`
- `au3/src/widgets/LinearDBFormat.cpp`
- `au3/src/widgets/LinearDBFormat.h`
- `au3/src/widgets/LinearUpdater.cpp`
- `au3/src/widgets/LinearUpdater.h`
- `au3/src/widgets/LogarithmicUpdater.cpp`
- `au3/src/widgets/LogarithmicUpdater.h`
- `au3/src/widgets/MeterPanel.cpp`
- `au3/src/widgets/MeterPanel.h`
- `au3/src/widgets/MeterPanelBase.cpp`
- `au3/src/widgets/MeterPanelBase.h`
- `au3/src/widgets/MissingPluginsErrorDialog.cpp`
- `au3/src/widgets/MissingPluginsErrorDialog.h`
- `au3/src/widgets/NumericTextCtrl.cpp`
- `au3/src/widgets/NumericTextCtrl.h`
- `au3/src/widgets/numformatter.cpp`
- `au3/src/widgets/numformatter.h`
- `au3/src/widgets/Overlay.cpp`
- `au3/src/widgets/Overlay.h`
- `au3/src/widgets/OverlayPanel.cpp`
- `au3/src/widgets/OverlayPanel.h`
- `au3/src/widgets/PopupMenuTable.cpp`
- `au3/src/widgets/PopupMenuTable.h`
- `au3/src/widgets/RealFormat.cpp`
- `au3/src/widgets/RealFormat.h`
- `au3/src/widgets/Ruler.cpp`
- `au3/src/widgets/Ruler.h`
- `au3/src/widgets/RulerFormat.cpp`
- `au3/src/widgets/RulerFormat.h`
- `au3/src/widgets/RulerPanel.cpp`
- `au3/src/widgets/RulerPanel.h`
- `au3/src/widgets/RulerUpdater.cpp`
- `au3/src/widgets/RulerUpdater.h`
- `au3/src/widgets/TimeFormat.cpp`
- `au3/src/widgets/TimeFormat.h`
- `au3/src/widgets/UnwritableLocationErrorDialog.cpp`
- `au3/src/widgets/UnwritableLocationErrorDialog.h`
- `au3/src/widgets/valnum.cpp`
- `au3/src/widgets/valnum.h`
- `au3/src/widgets/Warning.cpp`
- `au3/src/widgets/Warning.h`

</details>


#### B.3 `au3/modules/` — loadable modules

### au3/modules (grouped)

158 source files (`.cpp/.h/.qml/.ny`) under `au3/modules/`.

<details><summary><b>au3/modules/etc</b> — 2 files</summary>

- `au3/modules/etc/mod-null/ModNullCallback.cpp`
- `au3/modules/etc/mod-null/ModNullCallback.h`

</details>

<details><summary><b>au3/modules/import-export</b> — 149 files</summary>

- `au3/modules/import-export/mod-aup/AUP.cpp`
- `au3/modules/import-export/mod-aup/ImportAUP.cpp`
- `au3/modules/import-export/mod-cl/CL.cpp`
- `au3/modules/import-export/mod-cl/ExportCL.cpp`
- `au3/modules/import-export/mod-ffmpeg/ExportFFmpeg.cpp`
- `au3/modules/import-export/mod-ffmpeg/ExportFFmpeg.h`
- `au3/modules/import-export/mod-ffmpeg/ExportFFmpegOptions.cpp`
- `au3/modules/import-export/mod-ffmpeg/ExportFFmpegOptions.h`
- `au3/modules/import-export/mod-ffmpeg/FFmpeg.cpp`
- `au3/modules/import-export/mod-ffmpeg/FFmpeg.h`
- `au3/modules/import-export/mod-ffmpeg/FFmpegDefines.h`
- `au3/modules/import-export/mod-ffmpeg/FFmpegMetadata.cpp`
- `au3/modules/import-export/mod-ffmpeg/FFmpegMetadata.h`
- `au3/modules/import-export/mod-ffmpeg/FFmpegPrefs.cpp`
- `au3/modules/import-export/mod-ffmpeg/FFmpegPresets.cpp`
- `au3/modules/import-export/mod-ffmpeg/FFmpegPresets.h`
- `au3/modules/import-export/mod-ffmpeg/ImportFFmpeg.cpp`
- `au3/modules/import-export/mod-ffmpeg/ImportFFmpeg.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/AVCodecFunctions.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/AVCodecID.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/AVFormatFunctions.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/AVUtilFunctions.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/FFmpegFunctions.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/FFmpegFunctions.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/FFmpegTypes.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/FifoBuffer.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/FifoBuffer.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/generator/generator.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/55/AVCodecIDLookup.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/55/AVCodecImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/57/AVCodecIDLookup.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/57/AVCodecImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/58/AVCodecIDLookup.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/58/AVCodecImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/59/AVCodecIDLookup.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/59/AVCodecImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/60/AVCodecIDLookup.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/60/AVCodecImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/61/AVCodecIDLookup.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/61/AVCodecImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/62/AVCodecIDLookup.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/62/AVCodecImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/63/AVCodecIDLookup.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/63/AVCodecImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/AVCodecFunctionsLoader.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avcodec/AVCodecFunctionsLoader.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/55/AVFormatImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/57/AVFormatImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/58/AVFormatImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/59/AVFormatImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/60/AVFormatImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/61/AVFormatImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/62/AVFormatImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/63/AVFormatImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/AVFormatFunctionsLoader.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avformat/AVFormatFunctionsLoader.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/52/avconfig.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/52/AVUtilImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/55/avconfig.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/55/AVUtilImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/56/avconfig.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/56/AVUtilImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/57/avconfig.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/57/AVUtilImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/58/avconfig.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/58/AVUtilImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/59/avconfig.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/59/AVUtilImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/60/avconfig.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/60/AVUtilImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/61/avconfig.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/61/AVUtilImpl.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/AVUtilFunctionsLoader.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/avutil/AVUtilFunctionsLoader.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/DynamicLibraryHelpers.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/DynamicLibraryHelpers.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-2.3.6-single-header.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-3.4.8-single-header.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-4.2.4-single-header.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-5.0.1-single-header.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-6.0.0-single-header.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-7.0.0-single-header.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-8.0.0-single-header.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-9.0.0-single-header.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/FFmpegAPIResolver.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/FFmpegAPIResolver.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/FFmpegLog.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVChannelLayoutWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVCodecContextWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVCodecContextWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVCodecWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVCodecWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVDictionaryWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVDictionaryWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVFormatContextWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVFormatContextWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVFrameWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVFrameWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVInputFormatWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVInputFormatWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVIOContextWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVIOContextWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVOutputFormatWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVOutputFormatWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVPacketWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVPacketWrapper.h`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVStreamWrapper.cpp`
- `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/wrappers/AVStreamWrapper.h`
- `au3/modules/import-export/mod-flac/ExportFLAC.cpp`
- `au3/modules/import-export/mod-flac/ExportFLAC.h`
- `au3/modules/import-export/mod-flac/FLAC.cpp`
- `au3/modules/import-export/mod-flac/ImportFLAC.cpp`
- `au3/modules/import-export/mod-flac/ImportFLAC.h`
- `au3/modules/import-export/mod-lof/ImportLOF.cpp`
- `au3/modules/import-export/mod-lof/LOF.cpp`
- `au3/modules/import-export/mod-mp2/ExportMP2.cpp`
- `au3/modules/import-export/mod-mp2/ExportMP2.h`
- `au3/modules/import-export/mod-mp2/MP2.cpp`
- `au3/modules/import-export/mod-mp3/ExportMP3.cpp`
- `au3/modules/import-export/mod-mp3/ExportMP3.h`
- `au3/modules/import-export/mod-mp3/MP3.cpp`
- `au3/modules/import-export/mod-mp3/MP3Prefs.cpp`
- `au3/modules/import-export/mod-mpg123/ImportMP3_MPG123.cpp`
- `au3/modules/import-export/mod-mpg123/ImportMP3_MPG123.h`
- `au3/modules/import-export/mod-mpg123/MPG123.cpp`
- `au3/modules/import-export/mod-ogg/ExportOGG.cpp`
- `au3/modules/import-export/mod-ogg/ExportOGG.h`
- `au3/modules/import-export/mod-ogg/ImportOGG.cpp`
- `au3/modules/import-export/mod-ogg/ImportOGG.h`
- `au3/modules/import-export/mod-ogg/OGG.cpp`
- `au3/modules/import-export/mod-opus/ExportOpus.cpp`
- `au3/modules/import-export/mod-opus/ExportOpus.h`
- `au3/modules/import-export/mod-opus/ImportOpus.cpp`
- `au3/modules/import-export/mod-opus/ImportOpus.h`
- `au3/modules/import-export/mod-opus/Opus.cpp`
- `au3/modules/import-export/mod-pcm/ExportPCM.cpp`
- `au3/modules/import-export/mod-pcm/ExportPCM.h`
- `au3/modules/import-export/mod-pcm/ImportPCM.cpp`
- `au3/modules/import-export/mod-pcm/ImportPCM.h`
- `au3/modules/import-export/mod-pcm/PCM.cpp`
- `au3/modules/import-export/mod-wavpack/ExportWavPack.cpp`
- `au3/modules/import-export/mod-wavpack/ExportWavPack.h`
- `au3/modules/import-export/mod-wavpack/ImportWavPack.cpp`
- `au3/modules/import-export/mod-wavpack/ImportWavPack.h`
- `au3/modules/import-export/mod-wavpack/WavPack.cpp`
- `au3/modules/import-export/RegisterExportPlugins.cpp`
- `au3/modules/import-export/RegisterExportPlugins.h`
- `au3/modules/import-export/RegisterImportPlugins.cpp`
- `au3/modules/import-export/RegisterImportPlugins.h`

</details>

<details><summary><b>au3/modules/nyquist</b> — 2 files</summary>

- `au3/modules/nyquist/mod-nyq-bench/NyqBench.cpp`
- `au3/modules/nyquist/mod-nyq-bench/NyqBench.h`

</details>

<details><summary><b>au3/modules/scripting</b> — 3 files</summary>

- `au3/modules/scripting/mod-script-pipe/PipeServer.cpp`
- `au3/modules/scripting/mod-script-pipe/ScripterCallback.cpp`
- `au3/modules/scripting/mod-script-pipe/ScripterCallback.h`

</details>

<details><summary><b>au3/modules/track-ui</b> — 2 files</summary>

- `au3/modules/track-ui/mod-midi-import-export/ExportMIDI.cpp`
- `au3/modules/track-ui/mod-midi-import-export/ImportMIDI.cpp`

</details>


#### B.4 `src/` — AU4 shell (all modules)

### src (grouped)

2052 source files (`.cpp/.h/.qml/.ny`) under `src/`.

<details><summary><b>src/app</b> — 16 files</summary>

- `src/app/appfactory.cpp`
- `src/app/appfactory.h`
- `src/app/backgroundprocess.h`
- `src/app/cmdoptions.h`
- `src/app/commandlineparser.cpp`
- `src/app/commandlineparser.h`
- `src/app/guiapp.cpp`
- `src/app/guiapp.h`
- `src/app/internal/platform/stub/backgroundprocess.cpp`
- `src/app/main.cpp`
- `src/app/pluginregistrationapp.cpp`
- `src/app/pluginregistrationapp.h`
- `src/app/testflowrunner.cpp`
- `src/app/testflowrunner.h`
- `src/app/winleaktracker.cpp`
- `src/app/winleaktracker.h`

</details>

<details><summary><b>src/appshell</b> — 130 files</summary>

- `src/appshell/appshellcommands.h`
- `src/appshell/appshellmodule.cpp`
- `src/appshell/appshellmodule.h`
- `src/appshell/appshelltypes.h`
- `src/appshell/iapplicationactioncontroller.h`
- `src/appshell/iappshellconfiguration.h`
- `src/appshell/internal/applicationactioncontroller.cpp`
- `src/appshell/internal/applicationactioncontroller.h`
- `src/appshell/internal/appshellcommandsregister.cpp`
- `src/appshell/internal/appshellcommandsregister.h`
- `src/appshell/internal/appshellcommandsstate.cpp`
- `src/appshell/internal/appshellcommandsstate.h`
- `src/appshell/internal/appshellconfiguration.cpp`
- `src/appshell/internal/appshellconfiguration.h`
- `src/appshell/internal/framelesswindowcontroller.cpp`
- `src/appshell/internal/framelesswindowcontroller.h`
- `src/appshell/internal/iappmenumodelhook.h`
- `src/appshell/internal/isessionsmanager.h`
- `src/appshell/internal/platform/macos/macosappmenumodelhook.h`
- `src/appshell/internal/platform/win/winframelesswindowcontroller.cpp`
- `src/appshell/internal/platform/win/winframelesswindowcontroller.h`
- `src/appshell/internal/sessionsmanager.cpp`
- `src/appshell/internal/sessionsmanager.h`
- `src/appshell/internal/splashscreen/loadingscreenview.cpp`
- `src/appshell/internal/splashscreen/loadingscreenview.h`
- `src/appshell/internal/splashscreen/newinstanceloadingscreenview.cpp`
- `src/appshell/internal/splashscreen/newinstanceloadingscreenview.h`
- `src/appshell/internal/splashscreen/splashscreen.cpp`
- `src/appshell/internal/splashscreen/splashscreen.h`
- `src/appshell/internal/startupscenario.cpp`
- `src/appshell/internal/startupscenario.h`
- `src/appshell/internal/testflowstartupscenario.cpp`
- `src/appshell/internal/testflowstartupscenario.h`
- `src/appshell/istartupscenario.h`
- `src/appshell/qml/Audacity/AppShell/AboutDialog.qml`
- `src/appshell/qml/Audacity/AppShell/AboutDialogAudacityTab.qml`
- `src/appshell/qml/Audacity/AppShell/AboutDialogPrivacyTab.qml`
- `src/appshell/qml/Audacity/AppShell/aboutmodel.cpp`
- `src/appshell/qml/Audacity/AppShell/aboutmodel.h`
- `src/appshell/qml/Audacity/AppShell/AlphaWelcomePopup.qml`
- `src/appshell/qml/Audacity/AppShell/appmenumodel.cpp`
- `src/appshell/qml/Audacity/AppShell/appmenumodel.h`
- `src/appshell/qml/Audacity/AppShell/AppWindow.qml`
- `src/appshell/qml/Audacity/AppShell/AutoRecoveryDialog.qml`
- `src/appshell/qml/Audacity/AppShell/autorecoverymodel.cpp`
- `src/appshell/qml/Audacity/AppShell/autorecoverymodel.h`
- `src/appshell/qml/Audacity/AppShell/DevTools/CrashHandler/CrashHandlerDevTools.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/DevToolsMenu.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/DevToolsPage.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/Extensions/ExtensionsListView.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/Gallery/GeneralComponentsGallery.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/Interactive/InteractiveTests.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/Interactive/SampleDialog.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/KeyNav/KeyNavExample.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/KeyNav/KeyNavSection.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/KeyNav/KeyNavSubSection.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/Preferences/SettingsPage.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/Settings/settingslistmodel.cpp`
- `src/appshell/qml/Audacity/AppShell/DevTools/Settings/settingslistmodel.h`
- `src/appshell/qml/Audacity/AppShell/DevTools/Table/TableTests.qml`
- `src/appshell/qml/Audacity/AppShell/DevTools/Table/tabletestsmodel.cpp`
- `src/appshell/qml/Audacity/AppShell/DevTools/Table/tabletestsmodel.h`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/AppUpdatesAndUsageInfoPage.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/appupdateusageinfopagemodel.cpp`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/appupdateusageinfopagemodel.h`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/ClipVisualizationPage.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/clipvisualizationpagemodel.cpp`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/clipvisualizationpagemodel.h`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/DoublePage.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/FirstLaunchSetupDialog.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/firstlaunchsetupmodel.cpp`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/firstlaunchsetupmodel.h`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/Page.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/PlaybackPage.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/SigninAudiocomPage.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/signinaudiocompagemodel.cpp`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/signinaudiocompagemodel.h`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/ThemesPage.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/themespagemodel.cpp`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/themespagemodel.h`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/TutorialsPage.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/UnderConstructionPage.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/WorkspaceLayoutPage.qml`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/workspacelayoutpagemodel.cpp`
- `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/workspacelayoutpagemodel.h`
- `src/appshell/qml/Audacity/AppShell/framelesswindowmodel.cpp`
- `src/appshell/qml/Audacity/AppShell/framelesswindowmodel.h`
- `src/appshell/qml/Audacity/AppShell/HomePage/AccountPage.qml`
- `src/appshell/qml/Audacity/AppShell/HomePage/CloudItem.qml`
- `src/appshell/qml/Audacity/AppShell/HomePage/HomeMenu.qml`
- `src/appshell/qml/Audacity/AppShell/HomePage/HomePage.qml`
- `src/appshell/qml/Audacity/AppShell/HomePage/PluginsPage.qml`
- `src/appshell/qml/Audacity/AppShell/Main.qml`
- `src/appshell/qml/Audacity/AppShell/Main.wasm.qml`
- `src/appshell/qml/Audacity/AppShell/MainToolBar.qml`
- `src/appshell/qml/Audacity/AppShell/maintoolbarmodel.cpp`
- `src/appshell/qml/Audacity/AppShell/maintoolbarmodel.h`
- `src/appshell/qml/Audacity/AppShell/mainwindowtitleprovider.cpp`
- `src/appshell/qml/Audacity/AppShell/mainwindowtitleprovider.h`
- `src/appshell/qml/Audacity/AppShell/navigableappmenumodel.cpp`
- `src/appshell/qml/Audacity/AppShell/navigableappmenumodel.h`
- `src/appshell/qml/Audacity/AppShell/platform/AppButtonBackground.qml`
- `src/appshell/qml/Audacity/AppShell/platform/AppMenuBar.qml`
- `src/appshell/qml/Audacity/AppShell/platform/linux/Main.qml`
- `src/appshell/qml/Audacity/AppShell/platform/mac/Main.qml`
- `src/appshell/qml/Audacity/AppShell/platform/PlatformMenuBar.qml`
- `src/appshell/qml/Audacity/AppShell/platform/win/AppSystemButtons.qml`
- `src/appshell/qml/Audacity/AppShell/platform/win/AppTitleBar.qml`
- `src/appshell/qml/Audacity/AppShell/platform/win/Main.qml`
- `src/appshell/qml/Audacity/AppShell/ProjectPage/ProjectPage.qml`
- `src/appshell/qml/Audacity/AppShell/ProjectPage/ProjectStatusBar.qml`
- `src/appshell/qml/Audacity/AppShell/projectpagemodel.cpp`
- `src/appshell/qml/Audacity/AppShell/projectpagemodel.h`
- `src/appshell/qml/Audacity/AppShell/PublishPage/PublishPage.qml`
- `src/appshell/qml/Audacity/AppShell/PublishPage/PublishToolBar.qml`
- `src/appshell/qml/Audacity/AppShell/PublishPage/publishtoolbarmodel.cpp`
- `src/appshell/qml/Audacity/AppShell/PublishPage/publishtoolbarmodel.h`
- `src/appshell/qml/Audacity/AppShell/shared/AccentColorsList.qml`
- `src/appshell/qml/Audacity/AppShell/shared/internal/ThemeSample.qml`
- `src/appshell/qml/Audacity/AppShell/shared/ThemeSamplesList.qml`
- `src/appshell/qml/Audacity/AppShell/SigninAudiocomDialog.qml`
- `src/appshell/qml/Audacity/AppShell/WelcomeDialog.qml`
- `src/appshell/qml/Audacity/AppShell/welcomedialogmodel.cpp`
- `src/appshell/qml/Audacity/AppShell/welcomedialogmodel.h`
- `src/appshell/qml/Audacity/AppShell/WindowContent.qml`
- `src/appshell/qml/Audacity/AppShell/windowdroparea.cpp`
- `src/appshell/qml/Audacity/AppShell/windowdroparea.h`
- `src/appshell/testflowstartup.h`
- `src/appshell/tests/factoryreset_actioncontroller_tests.cpp`
- `src/appshell/tests/mocks/appshellconfigurationmock.h`

</details>

<details><summary><b>src/au3audio</b> — 31 files</summary>

- `src/au3audio/au3audiomodule.cpp`
- `src/au3audio/au3audiomodule.h`
- `src/au3audio/internal/au3audiodrivercontroller.cpp`
- `src/au3audio/internal/au3audiodrivercontroller.h`
- `src/au3audio/internal/au3audioengine.cpp`
- `src/au3audio/internal/au3audioengine.h`
- `src/au3audio/internal/au3audioiolistener.h`
- `src/au3audio/internal/defaultplaybackpolicy.cpp`
- `src/au3audio/internal/defaultplaybackpolicy.h`
- `src/au3audio/internal/heardframes.cpp`
- `src/au3audio/internal/heardframes.h`
- `src/au3audio/internal/platform/linux/linuxsystemaudiodeviceslistener.cpp`
- `src/au3audio/internal/platform/linux/linuxsystemaudiodeviceslistener.h`
- `src/au3audio/internal/platform/macos/macossystemaudiodeviceslistener.cpp`
- `src/au3audio/internal/platform/macos/macossystemaudiodeviceslistener.h`
- `src/au3audio/internal/platform/stub/stubsystemaudiodeviceslistener.h`
- `src/au3audio/internal/platform/windows/windowssystemaudiodeviceslistener.cpp`
- `src/au3audio/internal/platform/windows/windowssystemaudiodeviceslistener.h`
- `src/au3audio/isystemaudiodeviceslistener.h`
- `src/au3audio/tests/au3audiodrivercontroller_tests.cpp`
- `src/au3audio/tests/au3audioio_tests.cpp`
- `src/au3audio/tests/capturerouting_tests.cpp`
- `src/au3audio/tests/environment.cpp`
- `src/au3audio/tests/fakespeedchanger.h`
- `src/au3audio/tests/heardframes_tests.cpp`
- `src/au3audio/tests/mocks/audioenginemock.h`
- `src/au3audio/tests/playbackqueuedepth_tests.cpp`
- `src/au3audio/tests/speedchangers_tests.cpp`
- `src/au3audio/tests/speedchangerswitch_tests.cpp`
- `src/au3audio/tests/timequeue_tests.cpp`
- `src/au3audio/tests/varispeeddevice_tests.cpp`

</details>

<details><summary><b>src/au3cloud</b> — 39 files</summary>

- `src/au3cloud/au3clouderrors.h`
- `src/au3cloud/au3cloudmodule.cpp`
- `src/au3cloud/au3cloudmodule.h`
- `src/au3cloud/cloudcommands.h`
- `src/au3cloud/cloudtypes.h`
- `src/au3cloud/iau3audiocomservice.h`
- `src/au3cloud/iau3cloudconfiguration.h`
- `src/au3cloud/iauthorization.h`
- `src/au3cloud/icloudprojectsprovider.h`
- `src/au3cloud/internal/au3audiocomservice.cpp`
- `src/au3cloud/internal/au3audiocomservice.h`
- `src/au3cloud/internal/au3audiocomtypeconv.cpp`
- `src/au3cloud/internal/au3audiocomtypeconv.h`
- `src/au3cloud/internal/au3cloudactionscontroller.cpp`
- `src/au3cloud/internal/au3cloudactionscontroller.h`
- `src/au3cloud/internal/au3cloudconfiguration.cpp`
- `src/au3cloud/internal/au3cloudconfiguration.h`
- `src/au3cloud/internal/au3cloudprojectfileioextension.cpp`
- `src/au3cloud/internal/au3cloudprojectfileioextension.h`
- `src/au3cloud/internal/au3cloudservice.cpp`
- `src/au3cloud/internal/au3cloudservice.h`
- `src/au3cloud/internal/cloudcommandsregister.cpp`
- `src/au3cloud/internal/cloudcommandsregister.h`
- `src/au3cloud/internal/cloudcommandsstate.cpp`
- `src/au3cloud/internal/cloudcommandsstate.h`
- `src/au3cloud/internal/cloudprojectsprovider.cpp`
- `src/au3cloud/internal/cloudprojectsprovider.h`
- `src/au3cloud/internal/cloudurlhandler.cpp`
- `src/au3cloud/internal/cloudurlhandler.h`
- `src/au3cloud/internal/customschemeregistrar.cpp`
- `src/au3cloud/internal/customschemeregistrar.h`
- `src/au3cloud/internal/downloadmanager.cpp`
- `src/au3cloud/internal/downloadmanager.h`
- `src/au3cloud/internal/oauthhttpserverreplyhandler.cpp`
- `src/au3cloud/internal/oauthhttpserverreplyhandler.h`
- `src/au3cloud/internal/platform/win/customschemeregistrar.cpp`
- `src/au3cloud/tests/snapshotreconcile_tests.cpp`
- `src/au3cloud/view/accountmodel.cpp`
- `src/au3cloud/view/accountmodel.h`

</details>

<details><summary><b>src/au3wrap</b> — 38 files</summary>

- `src/au3wrap/au3projectcontext.h`
- `src/au3wrap/au3types.h`
- `src/au3wrap/au3wrapmodule.cpp`
- `src/au3wrap/au3wrapmodule.h`
- `src/au3wrap/iau3project.h`
- `src/au3wrap/internal/au3audiometer.cpp`
- `src/au3wrap/internal/au3audiometer.h`
- `src/au3wrap/internal/au3audiometerfactory.cpp`
- `src/au3wrap/internal/au3audiometerfactory.h`
- `src/au3wrap/internal/au3basicui.cpp`
- `src/au3wrap/internal/au3basicui.h`
- `src/au3wrap/internal/au3commonsettings.cpp`
- `src/au3wrap/internal/au3commonsettings.h`
- `src/au3wrap/internal/au3project.cpp`
- `src/au3wrap/internal/au3project.h`
- `src/au3wrap/internal/au3projectcontext.cpp`
- `src/au3wrap/internal/domaccessor.cpp`
- `src/au3wrap/internal/domaccessor.h`
- `src/au3wrap/internal/domconverter.cpp`
- `src/au3wrap/internal/domconverter.h`
- `src/au3wrap/internal/progressdialog.cpp`
- `src/au3wrap/internal/progressdialog.h`
- `src/au3wrap/internal/projectsnap.cpp`
- `src/au3wrap/internal/projectsnap.h`
- `src/au3wrap/internal/projectthumbnail.cpp`
- `src/au3wrap/internal/projectthumbnail.h`
- `src/au3wrap/internal/trackcolor.cpp`
- `src/au3wrap/internal/trackcolor.h`
- `src/au3wrap/internal/wxlogwrap.cpp`
- `src/au3wrap/internal/wxlogwrap.h`
- `src/au3wrap/internal/wxtypes_convert.h`
- `src/au3wrap/tests/clipbufferingnode_tests.cpp`
- `src/au3wrap/tests/clipfades_tests.cpp`
- `src/au3wrap/tests/crossfadingsmoother_tests.cpp`
- `src/au3wrap/tests/filenames_tests.cpp`
- `src/au3wrap/tests/mocks/au3projectmock.h`
- `src/au3wrap/tests/tracktemplatefactory.cpp`
- `src/au3wrap/tests/tracktemplatefactory.h`

</details>

<details><summary><b>src/audio</b> — 16 files</summary>

- `src/audio/audioconfigurationtypes.h`
- `src/audio/audiomodule.cpp`
- `src/audio/audiomodule.h`
- `src/audio/audiotypes.h`
- `src/audio/driver/iaudiodrivercontroller.h`
- `src/audio/iaudioengine.h`
- `src/audio/iaudiometer.h`
- `src/audio/iaudiostreamsuspender.h`
- `src/audio/internal/audiometer.cpp`
- `src/audio/internal/audiometer.h`
- `src/audio/internal/audiothreadsecurer.cpp`
- `src/audio/internal/audiothreadsecurer.h`
- `src/audio/internal/auqttimer.cpp`
- `src/audio/internal/auqttimer.h`
- `src/audio/internal/itimer.h`
- `src/audio/tests/mocks/audiodrivercontrollermock.h`

</details>

<details><summary><b>src/automation</b> — 9 files</summary>

- `src/automation/automationmodule.cpp`
- `src/automation/automationmodule.h`
- `src/automation/automationtypes.h`
- `src/automation/iclipgaininteraction.h`
- `src/automation/internal/au3/au3clipgaininteraction.cpp`
- `src/automation/internal/au3/au3clipgaininteraction.h`
- `src/automation/tests/mocks/clipgaininteractionmock.h`
- `src/automation/view/clipgainmodel.cpp`
- `src/automation/view/clipgainmodel.h`

</details>

<details><summary><b>src/context</b> — 19 files</summary>

- `src/context/contextmodule.cpp`
- `src/context/contextmodule.h`
- `src/context/iglobalcontext.h`
- `src/context/internal/appshortcutsscopes.cpp`
- `src/context/internal/appshortcutsscopes.h`
- `src/context/internal/globalcontext.cpp`
- `src/context/internal/globalcontext.h`
- `src/context/internal/playbackstate.cpp`
- `src/context/internal/playbackstate.h`
- `src/context/internal/uicontextresolver.cpp`
- `src/context/internal/uicontextresolver.h`
- `src/context/iplaybackstate.h`
- `src/context/iuicontextresolver.h`
- `src/context/shortcutscopes.h`
- `src/context/tests/appshortcutsscopes_tests.cpp`
- `src/context/tests/mocks/globalcontextmock.h`
- `src/context/tests/mocks/playbackstatemock.h`
- `src/context/tests/mocks/uicontextresolvermock.h`
- `src/context/uicontext.h`

</details>

<details><summary><b>src/effects</b> — 479 files</summary>

- `src/effects/audio_unit/audiouniteffectsmodule.cpp`
- `src/effects/audio_unit/audiouniteffectsmodule.h`
- `src/effects/audio_unit/internal/audiouniteffectloader.h`
- `src/effects/audio_unit/internal/audiounitpluginsmetareader.cpp`
- `src/effects/audio_unit/internal/audiounitpluginsmetareader.h`
- `src/effects/audio_unit/internal/audiounitpluginsscanner.h`
- `src/effects/audio_unit/internal/audiounittypes.h`
- `src/effects/audio_unit/internal/audiounitviewlauncher.cpp`
- `src/effects/audio_unit/internal/audiounitviewlauncher.h`
- `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitcontrol.h`
- `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitview.cpp`
- `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitview.h`
- `src/effects/audio_unit/qml/Audacity/AudioUnit/AudioUnitViewer.qml`
- `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitviewmodel.cpp`
- `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitviewmodel.h`
- `src/effects/builtin/builtineffectsmodule.cpp`
- `src/effects/builtin/builtineffectsmodule.h`
- `src/effects/builtin/ibuiltineffectsviewregister.h`
- `src/effects/builtin/internal/builtineffectsloader.h`
- `src/effects/builtin/internal/builtineffectsmetareader.cpp`
- `src/effects/builtin/internal/builtineffectsmetareader.h`
- `src/effects/builtin/internal/builtineffectsscanner.h`
- `src/effects/builtin/internal/builtintypes.h`
- `src/effects/builtin/qml/Audacity/BuiltinEffects/BuiltinEffectBase.qml`
- `src/effects/builtin/qml/Audacity/BuiltinEffects/builtineffectinstanceaccess.cpp`
- `src/effects/builtin/qml/Audacity/BuiltinEffects/builtineffectinstanceaccess.h`
- `src/effects/builtin/qml/Audacity/BuiltinEffects/builtineffectmodel.cpp`
- `src/effects/builtin/qml/Audacity/BuiltinEffects/builtineffectmodel.h`
- `src/effects/builtin/qml/Audacity/BuiltinEffects/BuiltinEffectViewer.qml`
- `src/effects/builtin/qml/Audacity/BuiltinEffects/builtineffectviewloader.cpp`
- `src/effects/builtin/qml/Audacity/BuiltinEffects/builtineffectviewloader.h`
- `src/effects/builtin/view/builtineffectsviewregister.cpp`
- `src/effects/builtin/view/builtineffectsviewregister.h`
- `src/effects/builtin_collection/amplify/amplifyeffect.cpp`
- `src/effects/builtin_collection/amplify/amplifyeffect.h`
- `src/effects/builtin_collection/amplify/AmplifyView.qml`
- `src/effects/builtin_collection/amplify/amplifyviewmodel.cpp`
- `src/effects/builtin_collection/amplify/amplifyviewmodel.h`
- `src/effects/builtin_collection/autoduck/autoduckeffect.cpp`
- `src/effects/builtin_collection/autoduck/autoduckeffect.h`
- `src/effects/builtin_collection/autoduck/AutoDuckGraph.qml`
- `src/effects/builtin_collection/autoduck/AutoDuckView.qml`
- `src/effects/builtin_collection/autoduck/autoduckviewmodel.cpp`
- `src/effects/builtin_collection/autoduck/autoduckviewmodel.h`
- `src/effects/builtin_collection/basstreble/basstrebleeffect.cpp`
- `src/effects/builtin_collection/basstreble/basstrebleeffect.h`
- `src/effects/builtin_collection/basstreble/BassTrebleView.qml`
- `src/effects/builtin_collection/basstreble/basstrebleviewmodel.cpp`
- `src/effects/builtin_collection/basstreble/basstrebleviewmodel.h`
- `src/effects/builtin_collection/builtineffectscollectionmodule.cpp`
- `src/effects/builtin_collection/builtineffectscollectionmodule.h`
- `src/effects/builtin_collection/changepitch/changepitcheffect.cpp`
- `src/effects/builtin_collection/changepitch/changepitcheffect.h`
- `src/effects/builtin_collection/changepitch/ChangePitchView.qml`
- `src/effects/builtin_collection/changepitch/changepitchviewmodel.cpp`
- `src/effects/builtin_collection/changepitch/changepitchviewmodel.h`
- `src/effects/builtin_collection/clickremoval/clickremovaleffect.cpp`
- `src/effects/builtin_collection/clickremoval/clickremovaleffect.h`
- `src/effects/builtin_collection/clickremoval/ClickRemovalView.qml`
- `src/effects/builtin_collection/clickremoval/clickremovalviewmodel.cpp`
- `src/effects/builtin_collection/clickremoval/clickremovalviewmodel.h`
- `src/effects/builtin_collection/common/builtineffectsettingmodel.cpp`
- `src/effects/builtin_collection/common/builtineffectsettingmodel.h`
- `src/effects/builtin_collection/common/generatoreffect.cpp`
- `src/effects/builtin_collection/common/generatoreffect.h`
- `src/effects/builtin_collection/common/generatoreffectmodel.cpp`
- `src/effects/builtin_collection/common/generatoreffectmodel.h`
- `src/effects/builtin_collection/common/measureunits.h`
- `src/effects/builtin_collection/common/params.h`
- `src/effects/builtin_collection/common/settingaccess.h`
- `src/effects/builtin_collection/common/settingspecmodel.h`
- `src/effects/builtin_collection/common/valuewarper/valuewarper.cpp`
- `src/effects/builtin_collection/common/valuewarper/valuewarper.h`
- `src/effects/builtin_collection/common/valuewarper/valuewarpertypes.h`
- `src/effects/builtin_collection/common/valuewarper/warpingtransformer.cpp`
- `src/effects/builtin_collection/common/valuewarper/warpingtransformer.h`
- `src/effects/builtin_collection/distortion/distortioneffect.cpp`
- `src/effects/builtin_collection/distortion/distortioneffect.h`
- `src/effects/builtin_collection/distortion/distortionsettingspecs.cpp`
- `src/effects/builtin_collection/distortion/distortionsettingspecs.h`
- `src/effects/builtin_collection/distortion/DistortionView.qml`
- `src/effects/builtin_collection/distortion/distortionviewmodel.cpp`
- `src/effects/builtin_collection/distortion/distortionviewmodel.h`
- `src/effects/builtin_collection/dtmfgen/dtmfgenerator.cpp`
- `src/effects/builtin_collection/dtmfgen/dtmfgenerator.h`
- `src/effects/builtin_collection/dtmfgen/DtmfView.qml`
- `src/effects/builtin_collection/dtmfgen/dtmfviewmodel.cpp`
- `src/effects/builtin_collection/dtmfgen/dtmfviewmodel.h`
- `src/effects/builtin_collection/dynamics/compressor/CompressionCurve.qml`
- `src/effects/builtin_collection/dynamics/compressor/CompressionCurvePainter.qml`
- `src/effects/builtin_collection/dynamics/compressor/compressoreffect.cpp`
- `src/effects/builtin_collection/dynamics/compressor/compressoreffect.h`
- `src/effects/builtin_collection/dynamics/compressor/compressorsettingspecs.cpp`
- `src/effects/builtin_collection/dynamics/compressor/compressorsettingspecs.h`
- `src/effects/builtin_collection/dynamics/compressor/CompressorView.qml`
- `src/effects/builtin_collection/dynamics/compressor/compressorviewmodel.cpp`
- `src/effects/builtin_collection/dynamics/compressor/compressorviewmodel.h`
- `src/effects/builtin_collection/dynamics/dynamicseffectsmacros.h`
- `src/effects/builtin_collection/dynamics/limiter/limitereffect.cpp`
- `src/effects/builtin_collection/dynamics/limiter/limitereffect.h`
- `src/effects/builtin_collection/dynamics/limiter/limitersettingspecs.cpp`
- `src/effects/builtin_collection/dynamics/limiter/limitersettingspecs.h`
- `src/effects/builtin_collection/dynamics/limiter/LimiterView.qml`
- `src/effects/builtin_collection/dynamics/limiter/limiterviewmodel.cpp`
- `src/effects/builtin_collection/dynamics/limiter/limiterviewmodel.h`
- `src/effects/builtin_collection/dynamics/timeline/abstractdynamicseffectinstancemodel.cpp`
- `src/effects/builtin_collection/dynamics/timeline/abstractdynamicseffectinstancemodel.h`
- `src/effects/builtin_collection/dynamics/timeline/ClipIndicator.qml`
- `src/effects/builtin_collection/dynamics/timeline/DynamicsPanel.qml`
- `src/effects/builtin_collection/dynamics/timeline/dynamicsplaystatemodel.cpp`
- `src/effects/builtin_collection/dynamics/timeline/dynamicsplaystatemodel.h`
- `src/effects/builtin_collection/dynamics/timeline/dynamicstimeline.cpp`
- `src/effects/builtin_collection/dynamics/timeline/dynamicstimeline.h`
- `src/effects/builtin_collection/dynamics/timeline/dynamicstimelinetypes.h`
- `src/effects/builtin_collection/dynamics/timeline/meters/abstractdbmetermodel.cpp`
- `src/effects/builtin_collection/dynamics/timeline/meters/abstractdbmetermodel.h`
- `src/effects/builtin_collection/dynamics/timeline/meters/compressiondbmetermodel.cpp`
- `src/effects/builtin_collection/dynamics/timeline/meters/compressiondbmetermodel.h`
- `src/effects/builtin_collection/dynamics/timeline/meters/DynamicsMeter.qml`
- `src/effects/builtin_collection/dynamics/timeline/meters/outputdbmetermodel.cpp`
- `src/effects/builtin_collection/dynamics/timeline/meters/outputdbmetermodel.h`
- `src/effects/builtin_collection/dynamics/timeline/painters/abstractsequencepainter.cpp`
- `src/effects/builtin_collection/dynamics/timeline/painters/abstractsequencepainter.h`
- `src/effects/builtin_collection/dynamics/timeline/painters/areasequencepainter.cpp`
- `src/effects/builtin_collection/dynamics/timeline/painters/areasequencepainter.h`
- `src/effects/builtin_collection/dynamics/timeline/painters/linesequencepainter.cpp`
- `src/effects/builtin_collection/dynamics/timeline/painters/linesequencepainter.h`
- `src/effects/builtin_collection/dynamics/timeline/stopwatch.cpp`
- `src/effects/builtin_collection/dynamics/timeline/stopwatch.h`
- `src/effects/builtin_collection/dynamics/timeline/timelinesourcemodel.cpp`
- `src/effects/builtin_collection/dynamics/timeline/timelinesourcemodel.h`
- `src/effects/builtin_collection/echo/echoeffect.cpp`
- `src/effects/builtin_collection/echo/echoeffect.h`
- `src/effects/builtin_collection/echo/echosettingspecs.cpp`
- `src/effects/builtin_collection/echo/echosettingspecs.h`
- `src/effects/builtin_collection/echo/EchoView.qml`
- `src/effects/builtin_collection/equalization_common/equalizationenvelopeutils.cpp`
- `src/effects/builtin_collection/equalization_common/equalizationenvelopeutils.h`
- `src/effects/builtin_collection/fade/fadeeffect.cpp`
- `src/effects/builtin_collection/fade/fadeeffect.h`
- `src/effects/builtin_collection/filtercurveeq/filtercurveeq.cpp`
- `src/effects/builtin_collection/filtercurveeq/filtercurveeq.h`
- `src/effects/builtin_collection/filtercurveeq/FilterCurveEqTooltip.qml`
- `src/effects/builtin_collection/filtercurveeq/FilterCurveEqView.qml`
- `src/effects/builtin_collection/filtercurveeq/filtercurveeqviewmodel.cpp`
- `src/effects/builtin_collection/filtercurveeq/filtercurveeqviewmodel.h`
- `src/effects/builtin_collection/filtercurveeq/filtercurvemodel.cpp`
- `src/effects/builtin_collection/filtercurveeq/filtercurvemodel.h`
- `src/effects/builtin_collection/graphiceq/equalizationbandsliders.cpp`
- `src/effects/builtin_collection/graphiceq/equalizationbandsliders.h`
- `src/effects/builtin_collection/graphiceq/graphiceq.cpp`
- `src/effects/builtin_collection/graphiceq/graphiceq.h`
- `src/effects/builtin_collection/graphiceq/graphiceqbandsmodel.cpp`
- `src/effects/builtin_collection/graphiceq/graphiceqbandsmodel.h`
- `src/effects/builtin_collection/graphiceq/GraphicEqBoard.qml`
- `src/effects/builtin_collection/graphiceq/GraphicEqFader.qml`
- `src/effects/builtin_collection/graphiceq/GraphicEqFaderHandle.qml`
- `src/effects/builtin_collection/graphiceq/GraphicEqGridLines.qml`
- `src/effects/builtin_collection/graphiceq/GraphicEqView.qml`
- `src/effects/builtin_collection/graphiceq/graphiceqviewmodel.cpp`
- `src/effects/builtin_collection/graphiceq/graphiceqviewmodel.h`
- `src/effects/builtin_collection/internal/builtincollectionloader.cpp`
- `src/effects/builtin_collection/internal/builtincollectionloader.h`
- `src/effects/builtin_collection/internal/builtinviewlauncher.cpp`
- `src/effects/builtin_collection/internal/builtinviewlauncher.h`
- `src/effects/builtin_collection/invert/inverteffect.cpp`
- `src/effects/builtin_collection/invert/inverteffect.h`
- `src/effects/builtin_collection/legacycompressor/legacycompressoreffect.cpp`
- `src/effects/builtin_collection/legacycompressor/legacycompressoreffect.h`
- `src/effects/builtin_collection/legacycompressor/legacycompressorsettingspecs.cpp`
- `src/effects/builtin_collection/legacycompressor/legacycompressorsettingspecs.h`
- `src/effects/builtin_collection/legacycompressor/LegacyCompressorView.qml`
- `src/effects/builtin_collection/legacycompressor/legacycompressorviewmodel.cpp`
- `src/effects/builtin_collection/legacycompressor/legacycompressorviewmodel.h`
- `src/effects/builtin_collection/loudness/normalizeloudnesseffect.cpp`
- `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h`
- `src/effects/builtin_collection/loudness/NormalizeLoudnessView.qml`
- `src/effects/builtin_collection/loudness/normalizeloudnessviewmodel.cpp`
- `src/effects/builtin_collection/loudness/normalizeloudnessviewmodel.h`
- `src/effects/builtin_collection/noisegen/noisegenerator.cpp`
- `src/effects/builtin_collection/noisegen/noisegenerator.h`
- `src/effects/builtin_collection/noisegen/NoiseView.qml`
- `src/effects/builtin_collection/noisegen/noiseviewmodel.cpp`
- `src/effects/builtin_collection/noisegen/noiseviewmodel.h`
- `src/effects/builtin_collection/noisereduction/noisereductioneffect.cpp`
- `src/effects/builtin_collection/noisereduction/noisereductioneffect.h`
- `src/effects/builtin_collection/noisereduction/NoiseReductionSlider.qml`
- `src/effects/builtin_collection/noisereduction/NoiseReductionView.qml`
- `src/effects/builtin_collection/noisereduction/noisereductionviewmodel.cpp`
- `src/effects/builtin_collection/noisereduction/noisereductionviewmodel.h`
- `src/effects/builtin_collection/normalize/normalizeeffect.cpp`
- `src/effects/builtin_collection/normalize/normalizeeffect.h`
- `src/effects/builtin_collection/normalize/NormalizeView.qml`
- `src/effects/builtin_collection/normalize/normalizeviewmodel.cpp`
- `src/effects/builtin_collection/normalize/normalizeviewmodel.h`
- `src/effects/builtin_collection/paulstretch/paulstretcheffect.cpp`
- `src/effects/builtin_collection/paulstretch/paulstretcheffect.h`
- `src/effects/builtin_collection/paulstretch/PaulstretchView.qml`
- `src/effects/builtin_collection/paulstretch/paulstretchviewmodel.cpp`
- `src/effects/builtin_collection/paulstretch/paulstretchviewmodel.h`
- `src/effects/builtin_collection/phaser/phasereffect.cpp`
- `src/effects/builtin_collection/phaser/phasereffect.h`
- `src/effects/builtin_collection/phaser/phasersettingspecs.cpp`
- `src/effects/builtin_collection/phaser/phasersettingspecs.h`
- `src/effects/builtin_collection/phaser/PhaserView.qml`
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/BigParameterKnob.qml`
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/DynamicsEffectBase.qml`
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/ParameterKnob.qml`
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/SettingKnob.qml`
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/SliderWithTextInput.qml`
- `src/effects/builtin_collection/removedcoffset/removedcoffseteffect.cpp`
- `src/effects/builtin_collection/removedcoffset/removedcoffseteffect.h`
- `src/effects/builtin_collection/repair/repaireffect.cpp`
- `src/effects/builtin_collection/repair/repaireffect.h`
- `src/effects/builtin_collection/reverb/reverbeffect.cpp`
- `src/effects/builtin_collection/reverb/reverbeffect.h`
- `src/effects/builtin_collection/reverb/reverbsettingspecs.cpp`
- `src/effects/builtin_collection/reverb/reverbsettingspecs.h`
- `src/effects/builtin_collection/reverb/ReverbView.qml`
- `src/effects/builtin_collection/reverse/reverseeffect.cpp`
- `src/effects/builtin_collection/reverse/reverseeffect.h`
- `src/effects/builtin_collection/silencegen/silencegenerator.cpp`
- `src/effects/builtin_collection/silencegen/silencegenerator.h`
- `src/effects/builtin_collection/silencegen/SilenceView.qml`
- `src/effects/builtin_collection/silencegen/silenceviewmodel.h`
- `src/effects/builtin_collection/slidingstretch/SlidingStretchCard.qml`
- `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.cpp`
- `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h`
- `src/effects/builtin_collection/slidingstretch/SlidingStretchPitchControls.qml`
- `src/effects/builtin_collection/slidingstretch/slidingstretchsettingspecs.cpp`
- `src/effects/builtin_collection/slidingstretch/slidingstretchsettingspecs.h`
- `src/effects/builtin_collection/slidingstretch/SlidingStretchTempoControls.qml`
- `src/effects/builtin_collection/slidingstretch/SlidingStretchView.qml`
- `src/effects/builtin_collection/slidingstretch/slidingstretchviewmodel.cpp`
- `src/effects/builtin_collection/slidingstretch/slidingstretchviewmodel.h`
- `src/effects/builtin_collection/tests/DynamicRangeProcessorHistory_tests.cpp`
- `src/effects/builtin_collection/tests/environment.cpp`
- `src/effects/builtin_collection/tests/settingaccess_tests.cpp`
- `src/effects/builtin_collection/tonegen/chirpeffect.cpp`
- `src/effects/builtin_collection/tonegen/chirpeffect.h`
- `src/effects/builtin_collection/tonegen/ChirpView.qml`
- `src/effects/builtin_collection/tonegen/toneeffect.cpp`
- `src/effects/builtin_collection/tonegen/toneeffect.h`
- `src/effects/builtin_collection/tonegen/ToneView.qml`
- `src/effects/builtin_collection/tonegen/toneviewmodel.cpp`
- `src/effects/builtin_collection/tonegen/toneviewmodel.h`
- `src/effects/builtin_collection/truncatesilence/truncatesilenceeffect.cpp`
- `src/effects/builtin_collection/truncatesilence/truncatesilenceeffect.h`
- `src/effects/builtin_collection/truncatesilence/TruncateSilenceView.qml`
- `src/effects/builtin_collection/truncatesilence/truncatesilenceviewmodel.cpp`
- `src/effects/builtin_collection/truncatesilence/truncatesilenceviewmodel.h`
- `src/effects/builtin_collection/wahwah/wahwaheffect.cpp`
- `src/effects/builtin_collection/wahwah/wahwaheffect.h`
- `src/effects/builtin_collection/wahwah/wahwahsettingspecs.cpp`
- `src/effects/builtin_collection/wahwah/wahwahsettingspecs.h`
- `src/effects/builtin_collection/wahwah/WahWahView.qml`
- `src/effects/effects_base/effecterrors.h`
- `src/effects/effects_base/effectscommands.h`
- `src/effects/effects_base/effectsmodule.cpp`
- `src/effects/effects_base/effectsmodule.h`
- `src/effects/effects_base/effectstypes.h`
- `src/effects/effects_base/ieffectexecutionscenario.h`
- `src/effects/effects_base/ieffectinstancesregister.h`
- `src/effects/effects_base/ieffectloader.h`
- `src/effects/effects_base/ieffectloadersregister.h`
- `src/effects/effects_base/ieffectparametersprovider.h`
- `src/effects/effects_base/ieffectpresetsprovider.h`
- `src/effects/effects_base/ieffectpresetsscenario.h`
- `src/effects/effects_base/ieffectsconfiguration.h`
- `src/effects/effects_base/ieffectsmenuprovider.h`
- `src/effects/effects_base/ieffectsprovider.h`
- `src/effects/effects_base/ieffectsproviderinitializer.h`
- `src/effects/effects_base/ieffectsuiengine.h`
- `src/effects/effects_base/ieffectviewcontroller.h`
- `src/effects/effects_base/ieffectviewlauncher.h`
- `src/effects/effects_base/ieffectviewlaunchregister.h`
- `src/effects/effects_base/imissingeffectchecker.h`
- `src/effects/effects_base/internal/abstractviewlauncher.cpp`
- `src/effects/effects_base/internal/abstractviewlauncher.h`
- `src/effects/effects_base/internal/au3/au3audiopluginmetareader.cpp`
- `src/effects/effects_base/internal/au3/au3audiopluginmetareader.h`
- `src/effects/effects_base/internal/au3/au3audiopluginscanner.cpp`
- `src/effects/effects_base/internal/au3/au3audiopluginscanner.h`
- `src/effects/effects_base/internal/au3/au3effectsutils.cpp`
- `src/effects/effects_base/internal/au3/au3effectsutils.h`
- `src/effects/effects_base/internal/au3effectloader.cpp`
- `src/effects/effects_base/internal/au3effectloader.h`
- `src/effects/effects_base/internal/effectconfigsettings.cpp`
- `src/effects/effects_base/internal/effectconfigsettings.h`
- `src/effects/effects_base/internal/effectexecutionscenario.cpp`
- `src/effects/effects_base/internal/effectexecutionscenario.h`
- `src/effects/effects_base/internal/effectidresolver.cpp`
- `src/effects/effects_base/internal/effectidresolver.h`
- `src/effects/effects_base/internal/effectinstancesregister.cpp`
- `src/effects/effects_base/internal/effectinstancesregister.h`
- `src/effects/effects_base/internal/effectloadersregister.cpp`
- `src/effects/effects_base/internal/effectloadersregister.h`
- `src/effects/effects_base/internal/effectparametersprovider.cpp`
- `src/effects/effects_base/internal/effectparametersprovider.h`
- `src/effects/effects_base/internal/effectpresetsprovider.cpp`
- `src/effects/effects_base/internal/effectpresetsprovider.h`
- `src/effects/effects_base/internal/effectpresetsscenario.cpp`
- `src/effects/effects_base/internal/effectpresetsscenario.h`
- `src/effects/effects_base/internal/effectsactionscontroller.cpp`
- `src/effects/effects_base/internal/effectsactionscontroller.h`
- `src/effects/effects_base/internal/effectscommandsregister.cpp`
- `src/effects/effects_base/internal/effectscommandsregister.h`
- `src/effects/effects_base/internal/effectscommandsstate.cpp`
- `src/effects/effects_base/internal/effectscommandsstate.h`
- `src/effects/effects_base/internal/effectsconfiguration.cpp`
- `src/effects/effects_base/internal/effectsconfiguration.h`
- `src/effects/effects_base/internal/effectsmenuprovider.cpp`
- `src/effects/effects_base/internal/effectsmenuprovider.h`
- `src/effects/effects_base/internal/effectsprovider.cpp`
- `src/effects/effects_base/internal/effectsprovider.h`
- `src/effects/effects_base/internal/effectsproviderinitializer.cpp`
- `src/effects/effects_base/internal/effectsproviderinitializer.h`
- `src/effects/effects_base/internal/effectsutils.cpp`
- `src/effects/effects_base/internal/effectsutils.h`
- `src/effects/effects_base/internal/effectviewcontroller.cpp`
- `src/effects/effects_base/internal/effectviewcontroller.h`
- `src/effects/effects_base/internal/effectviewlaunchregister.cpp`
- `src/effects/effects_base/internal/effectviewlaunchregister.h`
- `src/effects/effects_base/internal/knownaudiopluginsconfigurator.cpp`
- `src/effects/effects_base/internal/knownaudiopluginsconfigurator.h`
- `src/effects/effects_base/internal/missingeffectchecker.cpp`
- `src/effects/effects_base/internal/missingeffectchecker.h`
- `src/effects/effects_base/internal/parameterextractorregistry.cpp`
- `src/effects/effects_base/internal/parameterextractorregistry.h`
- `src/effects/effects_base/internal/realtimeeffectrestorer.cpp`
- `src/effects/effects_base/internal/realtimeeffectrestorer.h`
- `src/effects/effects_base/internal/realtimeeffectservice.cpp`
- `src/effects/effects_base/internal/realtimeeffectservice.h`
- `src/effects/effects_base/internal/realtimeeffectserviceutils.cpp`
- `src/effects/effects_base/internal/realtimeeffectserviceutils.h`
- `src/effects/effects_base/iparameterextractorregistry.h`
- `src/effects/effects_base/iparameterextractorservice.h`
- `src/effects/effects_base/ipresetstatesregister.h`
- `src/effects/effects_base/irealtimeeffectservice.h`
- `src/effects/effects_base/qml/Audacity/Effects/BypassEffectButton.qml`
- `src/effects/effects_base/qml/Audacity/Effects/DestructiveEffectsViewerDialog.qml`
- `src/effects/effects_base/qml/Audacity/Effects/EffectControlsDisablingOverlay.qml`
- `src/effects/effects_base/qml/Audacity/Effects/EffectPresetsBar.qml`
- `src/effects/effects_base/qml/Audacity/Effects/EffectStyledDialogView.qml`
- `src/effects/effects_base/qml/Audacity/Effects/GeneratedEffectViewer.qml`
- `src/effects/effects_base/qml/Audacity/Effects/GeneratedIncrementalPropertyControl.qml`
- `src/effects/effects_base/qml/Audacity/Effects/MissingPluginsDialog.qml`
- `src/effects/effects_base/qml/Audacity/Effects/ParameterControl.qml`
- `src/effects/effects_base/qml/Audacity/Effects/PluginManagerDialog.qml`
- `src/effects/effects_base/qml/Audacity/Effects/PluginManagerTableView.qml`
- `src/effects/effects_base/qml/Audacity/Effects/PluginManagerTopPanel.qml`
- `src/effects/effects_base/qml/Audacity/Effects/PresetNameDialog.qml`
- `src/effects/effects_base/qml/Audacity/Effects/RealtimeEffectViewerDialog.qml`
- `src/effects/effects_base/tests/config_tests.cpp`
- `src/effects/effects_base/tests/effectscommands_tests.cpp`
- `src/effects/effects_base/tests/effectsutils_tests.cpp`
- `src/effects/effects_base/tests/environment.cpp`
- `src/effects/effects_base/tests/pluginmigration_tests.cpp`
- `src/effects/effects_base/tests/realtimeeffectscopy_tests.cpp`
- `src/effects/effects_base/tests/realtimeeffectservice_tests.cpp`
- `src/effects/effects_base/view/abstracteffectviewmodel.cpp`
- `src/effects/effects_base/view/abstracteffectviewmodel.h`
- `src/effects/effects_base/view/destructiveeffectviewerdialogmodel.cpp`
- `src/effects/effects_base/view/destructiveeffectviewerdialogmodel.h`
- `src/effects/effects_base/view/dropdownoptionsmodel.cpp`
- `src/effects/effects_base/view/dropdownoptionsmodel.h`
- `src/effects/effects_base/view/effectparameterslistmodel.cpp`
- `src/effects/effects_base/view/effectparameterslistmodel.h`
- `src/effects/effects_base/view/effectpresetsbarmodel.cpp`
- `src/effects/effects_base/view/effectpresetsbarmodel.h`
- `src/effects/effects_base/view/effectsavecontextmenu.cpp`
- `src/effects/effects_base/view/effectsavecontextmenu.h`
- `src/effects/effects_base/view/effectsuiengine.cpp`
- `src/effects/effects_base/view/effectsuiengine.h`
- `src/effects/effects_base/view/effectsviewtypes.h`
- `src/effects/effects_base/view/effectsviewutils.cpp`
- `src/effects/effects_base/view/effectsviewutils.h`
- `src/effects/effects_base/view/generatedeffectviewermodel.cpp`
- `src/effects/effects_base/view/generatedeffectviewermodel.h`
- `src/effects/effects_base/view/pluginmanagersortfilterproxy.cpp`
- `src/effects/effects_base/view/pluginmanagersortfilterproxy.h`
- `src/effects/effects_base/view/pluginmanagertableviewmodel.cpp`
- `src/effects/effects_base/view/pluginmanagertableviewmodel.h`
- `src/effects/effects_base/view/pluginmanagertableviewverticalheader.cpp`
- `src/effects/effects_base/view/pluginmanagertableviewverticalheader.h`
- `src/effects/effects_base/view/presetscontextmenumodel.cpp`
- `src/effects/effects_base/view/presetscontextmenumodel.h`
- `src/effects/effects_base/view/presetstatesregister.cpp`
- `src/effects/effects_base/view/presetstatesregister.h`
- `src/effects/effects_base/view/realtimeeffectviewerdialogmodel.cpp`
- `src/effects/effects_base/view/realtimeeffectviewerdialogmodel.h`
- `src/effects/extensions/extensioneffectsmodule.cpp`
- `src/effects/extensions/extensioneffectsmodule.h`
- `src/effects/extensions/internal/extensioneffect.cpp`
- `src/effects/extensions/internal/extensioneffect.h`
- `src/effects/extensions/internal/extensioneffectloader.cpp`
- `src/effects/extensions/internal/extensioneffectloader.h`
- `src/effects/extensions/internal/extensioneffectrunner.cpp`
- `src/effects/extensions/internal/extensioneffectrunner.h`
- `src/effects/extensions/internal/extensioneffectruntime.cpp`
- `src/effects/extensions/internal/extensioneffectruntime.h`
- `src/effects/extensions/internal/extensioneffectsmetareader.cpp`
- `src/effects/extensions/internal/extensioneffectsmetareader.h`
- `src/effects/extensions/internal/extensioneffectsrepository.cpp`
- `src/effects/extensions/internal/extensioneffectsrepository.h`
- `src/effects/extensions/internal/extensioneffectsscanner.cpp`
- `src/effects/extensions/internal/extensioneffectsscanner.h`
- `src/effects/extensions/internal/extensioneffecttypes.h`
- `src/effects/extensions/internal/extensionparameterextractor.cpp`
- `src/effects/extensions/internal/extensionparameterextractor.h`
- `src/effects/extensions/internal/extensiontypes.h`
- `src/effects/extensions/internal/extensionviewlauncher.cpp`
- `src/effects/extensions/internal/extensionviewlauncher.h`
- `src/effects/lv2/internal/lv2effectloader.h`
- `src/effects/lv2/internal/lv2parameterextractorservice.cpp`
- `src/effects/lv2/internal/lv2parameterextractorservice.h`
- `src/effects/lv2/internal/lv2pluginmetareader.cpp`
- `src/effects/lv2/internal/lv2pluginmetareader.h`
- `src/effects/lv2/internal/lv2pluginsscanner.h`
- `src/effects/lv2/internal/lv2types.h`
- `src/effects/lv2/internal/lv2uiselect.cpp`
- `src/effects/lv2/internal/lv2uiselect.h`
- `src/effects/lv2/internal/lv2viewlauncher.cpp`
- `src/effects/lv2/internal/lv2viewlauncher.h`
- `src/effects/lv2/lv2effectsmodule.cpp`
- `src/effects/lv2/lv2effectsmodule.h`
- `src/effects/lv2/qml/Audacity/Lv2/Lv2Viewer.qml`
- `src/effects/lv2/view/externalidleui.cpp`
- `src/effects/lv2/view/externalidleui.h`
- `src/effects/lv2/view/ilv2idleui.h`
- `src/effects/lv2/view/lv2idleuifactory.cpp`
- `src/effects/lv2/view/lv2idleuifactory.h`
- `src/effects/lv2/view/lv2uihandler.cpp`
- `src/effects/lv2/view/lv2uihandler.h`
- `src/effects/lv2/view/lv2viewmodel.cpp`
- `src/effects/lv2/view/lv2viewmodel.h`
- `src/effects/lv2/view/x11idleui.cpp`
- `src/effects/lv2/view/x11idleui.h`
- `src/effects/nyquist/internal/nyquisteffectsloader.h`
- `src/effects/nyquist/internal/nyquisteffectsrepository.cpp`
- `src/effects/nyquist/internal/nyquisteffectsrepository.h`
- `src/effects/nyquist/internal/nyquistparameterextractorservice.cpp`
- `src/effects/nyquist/internal/nyquistparameterextractorservice.h`
- `src/effects/nyquist/internal/nyquistpluginsmetareader.cpp`
- `src/effects/nyquist/internal/nyquistpluginsmetareader.h`
- `src/effects/nyquist/internal/nyquistpluginsscanner.cpp`
- `src/effects/nyquist/internal/nyquistpluginsscanner.h`
- `src/effects/nyquist/internal/nyquisttypes.h`
- `src/effects/nyquist/internal/nyquistviewlauncher.cpp`
- `src/effects/nyquist/internal/nyquistviewlauncher.h`
- `src/effects/nyquist/libnyquist/nyx.h`
- `src/effects/nyquist/nyquisteffectsmodule.cpp`
- `src/effects/nyquist/nyquisteffectsmodule.h`
- `src/effects/nyquist/nyquistprompt/nyquistprompteffect.cpp`
- `src/effects/nyquist/nyquistprompt/nyquistprompteffect.h`
- `src/effects/nyquist/nyquistprompt/nyquistpromptloader.cpp`
- `src/effects/nyquist/nyquistprompt/nyquistpromptloader.h`
- `src/effects/nyquist/nyquistprompt/NyquistPromptView.qml`
- `src/effects/nyquist/nyquistprompt/nyquistpromptviewmodel.cpp`
- `src/effects/nyquist/nyquistprompt/nyquistpromptviewmodel.h`
- `src/effects/nyquist/tests/nyquistbase_tests.cpp`
- `src/effects/vst/internal/musevstplugininstance.cpp`
- `src/effects/vst/internal/musevstplugininstance.h`
- `src/effects/vst/internal/musevstpluginsregister.cpp`
- `src/effects/vst/internal/musevstpluginsregister.h`
- `src/effects/vst/internal/vst3effectloader.h`
- `src/effects/vst/internal/vst3pluginsmetareader.cpp`
- `src/effects/vst/internal/vst3pluginsmetareader.h`
- `src/effects/vst/internal/vst3pluginsscanner.h`
- `src/effects/vst/internal/vst3viewlauncher.cpp`
- `src/effects/vst/internal/vst3viewlauncher.h`
- `src/effects/vst/internal/vstparameterextractorservice.cpp`
- `src/effects/vst/internal/vstparameterextractorservice.h`
- `src/effects/vst/internal/vsttypes.h`
- `src/effects/vst/qml/Audacity/Vst/VstViewer.qml`
- `src/effects/vst/qml/Audacity/Vst/vstviewmodel.cpp`
- `src/effects/vst/qml/Audacity/Vst/vstviewmodel.h`
- `src/effects/vst/vsteffectsmodule.cpp`
- `src/effects/vst/vsteffectsmodule.h`

</details>

<details><summary><b>src/extensions</b> — 15 files</summary>

- `src/extensions/api/audiotransformapi.cpp`
- `src/extensions/api/audiotransformapi.h`
- `src/extensions/api/nativeapi.cpp`
- `src/extensions/api/nativeapi.h`
- `src/extensions/api/preferencesapi.cpp`
- `src/extensions/api/preferencesapi.h`
- `src/extensions/audacityextensionsmodule.cpp`
- `src/extensions/audacityextensionsmodule.h`
- `src/extensions/extensionpreferences.cpp`
- `src/extensions/extensionpreferences.h`
- `src/extensions/native/bytebuffer.cpp`
- `src/extensions/native/bytebuffer.h`
- `src/extensions/native/nativeextension.h`
- `src/extensions/native/nativelibrary.cpp`
- `src/extensions/native/nativelibrary.h`

</details>

<details><summary><b>src/importexport</b> — 98 files</summary>

- `src/importexport/export/exportcommands.h`
- `src/importexport/export/exportermodule.cpp`
- `src/importexport/export/exportermodule.h`
- `src/importexport/export/exportutils.cpp`
- `src/importexport/export/exportutils.h`
- `src/importexport/export/iexportconfiguration.h`
- `src/importexport/export/iexporter.h`
- `src/importexport/export/iffmpegoptionsaccessor.h`
- `src/importexport/export/internal/au3/au3exporter.cpp`
- `src/importexport/export/internal/au3/au3exporter.h`
- `src/importexport/export/internal/au3/au3exportparameters.cpp`
- `src/importexport/export/internal/au3/au3exportparameters.h`
- `src/importexport/export/internal/au3/au3ffmpegoptionsaccessor.cpp`
- `src/importexport/export/internal/au3/au3ffmpegoptionsaccessor.h`
- `src/importexport/export/internal/exportcommandoptions.cpp`
- `src/importexport/export/internal/exportcommandoptions.h`
- `src/importexport/export/internal/exportcommandscontroller.cpp`
- `src/importexport/export/internal/exportcommandscontroller.h`
- `src/importexport/export/internal/exportcommandsregister.cpp`
- `src/importexport/export/internal/exportcommandsregister.h`
- `src/importexport/export/internal/exportconfiguration.cpp`
- `src/importexport/export/internal/exportconfiguration.h`
- `src/importexport/export/internal/exportstephandlers.cpp`
- `src/importexport/export/internal/exportstephandlers.h`
- `src/importexport/export/qml/Export/CustomFFmpegDialog.qml`
- `src/importexport/export/qml/Export/CustomMappingDialog.qml`
- `src/importexport/export/qml/Export/ExportAudioStepDialog.qml`
- `src/importexport/export/qml/Export/ExportDialog.qml`
- `src/importexport/export/qml/Export/internal/ChannelMappingTableView.qml`
- `src/importexport/export/qml/Export/internal/ExportStepFileSection.qml`
- `src/importexport/export/qml/Export/internal/FLACOptionsSection.qml`
- `src/importexport/export/qml/Export/internal/FormatAndCodecSection.qml`
- `src/importexport/export/qml/Export/internal/GeneralOptionsSection.qml`
- `src/importexport/export/qml/Export/internal/MetadataControlPanel.qml`
- `src/importexport/export/qml/Export/internal/MPEGOptionsSection.qml`
- `src/importexport/export/qml/Export/MetadataDialog.qml`
- `src/importexport/export/tests/au3exportparameters_tests.cpp`
- `src/importexport/export/tests/environment.cpp`
- `src/importexport/export/tests/exportaudiostepmodel_tests.cpp`
- `src/importexport/export/tests/exportcommandoptions_tests.cpp`
- `src/importexport/export/tests/exportdefaults_tests.cpp`
- `src/importexport/export/tests/exportutils_tests.cpp`
- `src/importexport/export/tests/ffmpegmetadata_tests.cpp`
- `src/importexport/export/tests/metadataroundtrip_tests.cpp`
- `src/importexport/export/tests/mocks/exportermock.h`
- `src/importexport/export/types/exportformatsettings.h`
- `src/importexport/export/types/exporttypes.h`
- `src/importexport/export/view/channelmappingtableviewmodel.cpp`
- `src/importexport/export/view/channelmappingtableviewmodel.h`
- `src/importexport/export/view/customffmpegpreferencesmodel.cpp`
- `src/importexport/export/view/customffmpegpreferencesmodel.h`
- `src/importexport/export/view/custommappingmodel.cpp`
- `src/importexport/export/view/custommappingmodel.h`
- `src/importexport/export/view/dynamicexportoptionsmodel.cpp`
- `src/importexport/export/view/dynamicexportoptionsmodel.h`
- `src/importexport/export/view/exportaudiostepmodel.cpp`
- `src/importexport/export/view/exportaudiostepmodel.h`
- `src/importexport/export/view/exportpreferencesmodel.cpp`
- `src/importexport/export/view/exportpreferencesmodel.h`
- `src/importexport/export/view/exportstepoutput.cpp`
- `src/importexport/export/view/exportstepoutput.h`
- `src/importexport/export/view/metadatamodel.cpp`
- `src/importexport/export/view/metadatamodel.h`
- `src/importexport/import/iimporter.h`
- `src/importexport/import/iimporterconfiguration.h`
- `src/importexport/import/importermodule.cpp`
- `src/importexport/import/importermodule.h`
- `src/importexport/import/internal/au3/au3importer.cpp`
- `src/importexport/import/internal/au3/au3importer.h`
- `src/importexport/import/internal/au3/filenamebpmparser.cpp`
- `src/importexport/import/internal/au3/filenamebpmparser.h`
- `src/importexport/import/internal/au3/lteaudioreaderbridge.cpp`
- `src/importexport/import/internal/au3/lteaudioreaderbridge.h`
- `src/importexport/import/internal/au3/tempodetection.cpp`
- `src/importexport/import/internal/au3/tempodetection.h`
- `src/importexport/import/internal/importerconfiguration.cpp`
- `src/importexport/import/internal/importerconfiguration.h`
- `src/importexport/import/internal/legacyaupimporter.cpp`
- `src/importexport/import/internal/legacyaupimporter.h`
- `src/importexport/import/tests/legacyaupimporter_tests.cpp`
- `src/importexport/import/types/importtypes.h`
- `src/importexport/labels/ilabelsconfiguration.h`
- `src/importexport/labels/ilabelsexporter.h`
- `src/importexport/labels/ilabelsimporter.h`
- `src/importexport/labels/internal/au3/au3labelsexporter.cpp`
- `src/importexport/labels/internal/au3/au3labelsexporter.h`
- `src/importexport/labels/internal/au3/au3labelsimporter.cpp`
- `src/importexport/labels/internal/au3/au3labelsimporter.h`
- `src/importexport/labels/internal/labelsconfiguration.cpp`
- `src/importexport/labels/internal/labelsconfiguration.h`
- `src/importexport/labels/labelsmodule.cpp`
- `src/importexport/labels/labelsmodule.h`
- `src/importexport/labels/labelstypes.h`
- `src/importexport/labels/labelsutils.h`
- `src/importexport/labels/qml/Export/ExportLabelsDialog.qml`
- `src/importexport/labels/qml/Export/internal/LabelTracksSelectionView.qml`
- `src/importexport/labels/view/exportlabelsmodel.cpp`
- `src/importexport/labels/view/exportlabelsmodel.h`

</details>

<details><summary><b>src/macromanager</b> — 71 files</summary>

- `src/macromanager/imacrorunner.h`
- `src/macromanager/imacrosrepository.h`
- `src/macromanager/imacrostephandler.h`
- `src/macromanager/imacrostephandlersregister.h`
- `src/macromanager/internal/macrooutputnames.cpp`
- `src/macromanager/internal/macrooutputnames.h`
- `src/macromanager/internal/macrorunner.cpp`
- `src/macromanager/internal/macrorunner.h`
- `src/macromanager/internal/macroscommandscontroller.cpp`
- `src/macromanager/internal/macroscommandscontroller.h`
- `src/macromanager/internal/macroscommandsregister.cpp`
- `src/macromanager/internal/macroscommandsregister.h`
- `src/macromanager/internal/macroscommandsstate.cpp`
- `src/macromanager/internal/macroscommandsstate.h`
- `src/macromanager/internal/macroserialization.cpp`
- `src/macromanager/internal/macroserialization.h`
- `src/macromanager/internal/macrosrepository.cpp`
- `src/macromanager/internal/macrosrepository.h`
- `src/macromanager/internal/macrostephandlersregister.cpp`
- `src/macromanager/internal/macrostephandlersregister.h`
- `src/macromanager/internal/runonfilesrequests.cpp`
- `src/macromanager/internal/runonfilesrequests.h`
- `src/macromanager/internal/runonfilesstarter.cpp`
- `src/macromanager/internal/runonfilesstarter.h`
- `src/macromanager/irunonfilesrequests.h`
- `src/macromanager/macromanagercommands.cpp`
- `src/macromanager/macromanagercommands.h`
- `src/macromanager/macromanagermodule.cpp`
- `src/macromanager/macromanagermodule.h`
- `src/macromanager/macromanagertypes.h`
- `src/macromanager/qml/Audacity/MacroManager/availablecommandsmodel.cpp`
- `src/macromanager/qml/Audacity/MacroManager/availablecommandsmodel.h`
- `src/macromanager/qml/Audacity/MacroManager/commanddisplay.cpp`
- `src/macromanager/qml/Audacity/MacroManager/commanddisplay.h`
- `src/macromanager/qml/Audacity/MacroManager/CommandParamsDialog.qml`
- `src/macromanager/qml/Audacity/MacroManager/commandparamsmodel.cpp`
- `src/macromanager/qml/Audacity/MacroManager/commandparamsmodel.h`
- `src/macromanager/qml/Audacity/MacroManager/commandsearch.cpp`
- `src/macromanager/qml/Audacity/MacroManager/commandsearch.h`
- `src/macromanager/qml/Audacity/MacroManager/EditMacroDialog.qml`
- `src/macromanager/qml/Audacity/MacroManager/internal/AvailableCommandsList.qml`
- `src/macromanager/qml/Audacity/MacroManager/internal/MacroCommandItem.qml`
- `src/macromanager/qml/Audacity/MacroManager/internal/MacroCommandsTable.qml`
- `src/macromanager/qml/Audacity/MacroManager/internal/MacroItem.qml`
- `src/macromanager/qml/Audacity/MacroManager/internal/MacroManagerHeader.qml`
- `src/macromanager/qml/Audacity/MacroManager/internal/MacroTitleBar.qml`
- `src/macromanager/qml/Audacity/MacroManager/internal/RunOnFilesItem.qml`
- `src/macromanager/qml/Audacity/MacroManager/internal/RunOnFilesTable.qml`
- `src/macromanager/qml/Audacity/MacroManager/macroactions.cpp`
- `src/macromanager/qml/Audacity/MacroManager/macroactions.h`
- `src/macromanager/qml/Audacity/MacroManager/macrocommandsmodel.cpp`
- `src/macromanager/qml/Audacity/MacroManager/macrocommandsmodel.h`
- `src/macromanager/qml/Audacity/MacroManager/macromanagermodel.cpp`
- `src/macromanager/qml/Audacity/MacroManager/macromanagermodel.h`
- `src/macromanager/qml/Audacity/MacroManager/MacroManagerPanel.qml`
- `src/macromanager/qml/Audacity/MacroManager/MacroManagerTitleBar.qml`
- `src/macromanager/qml/Audacity/MacroManager/MacroNameDialog.qml`
- `src/macromanager/qml/Audacity/MacroManager/RunOnFilesDialog.qml`
- `src/macromanager/qml/Audacity/MacroManager/runonfileslauncher.cpp`
- `src/macromanager/qml/Audacity/MacroManager/runonfileslauncher.h`
- `src/macromanager/qml/Audacity/MacroManager/runonfilesmodel.cpp`
- `src/macromanager/qml/Audacity/MacroManager/runonfilesmodel.h`
- `src/macromanager/qml/Audacity/MacroManager/tests/commandparamsmodel_tests.cpp`
- `src/macromanager/tests/macrooutputnames_tests.cpp`
- `src/macromanager/tests/macrorunner_tests.cpp`
- `src/macromanager/tests/macroscommandscontroller_tests.cpp`
- `src/macromanager/tests/macroscommandsregister_tests.cpp`
- `src/macromanager/tests/macroserialization_tests.cpp`
- `src/macromanager/tests/macrosrepository_tests.cpp`
- `src/macromanager/tests/mocks/commandsregistermock.h`
- `src/macromanager/tests/mocks/macrorunnermock.h`

</details>

<details><summary><b>src/musehub</b> — 15 files</summary>

- `src/musehub/internal/musehubcommandscontroller.cpp`
- `src/musehub/internal/musehubcommandscontroller.h`
- `src/musehub/internal/musehubcommandsregister.cpp`
- `src/musehub/internal/musehubcommandsregister.h`
- `src/musehub/internal/musehubcommandsstate.cpp`
- `src/musehub/internal/musehubcommandsstate.h`
- `src/musehub/musehubcommands.h`
- `src/musehub/musehubmodule.cpp`
- `src/musehub/musehubmodule.h`
- `src/musehub/qml/Audacity/MuseHub/GetEffectsDialog.qml`
- `src/musehub/qml/Audacity/MuseHub/GetEffectsMenu.qml`
- `src/musehub/qml/Audacity/MuseHub/geteffectsmodel.cpp`
- `src/musehub/qml/Audacity/MuseHub/geteffectsmodel.h`
- `src/musehub/qml/Audacity/MuseHub/internal/EffectCard.qml`
- `src/musehub/qml/Audacity/MuseHub/internal/GetEffectsContent.qml`

</details>

<details><summary><b>src/playback</b> — 82 files</summary>

- `src/playback/iaudiooutput.h`
- `src/playback/internal/au3/au3audiooutput.cpp`
- `src/playback/internal/au3/au3audiooutput.h`
- `src/playback/internal/au3/au3playback.cpp`
- `src/playback/internal/au3/au3playback.h`
- `src/playback/internal/au3/au3player.cpp`
- `src/playback/internal/au3/au3player.h`
- `src/playback/internal/au3/au3trackplaybackcontrol.cpp`
- `src/playback/internal/au3/au3trackplaybackcontrol.h`
- `src/playback/internal/meters/dblinearmeter.cpp`
- `src/playback/internal/meters/dblinearmeter.h`
- `src/playback/internal/meters/dblogmeter.cpp`
- `src/playback/internal/meters/dblogmeter.h`
- `src/playback/internal/meters/linearmeter.cpp`
- `src/playback/internal/meters/linearmeter.h`
- `src/playback/internal/playbackcommandsregister.cpp`
- `src/playback/internal/playbackcommandsregister.h`
- `src/playback/internal/playbackcommandsstate.cpp`
- `src/playback/internal/playbackcommandsstate.h`
- `src/playback/internal/playbackconfiguration.cpp`
- `src/playback/internal/playbackconfiguration.h`
- `src/playback/internal/playbackcontroller.cpp`
- `src/playback/internal/playbackcontroller.h`
- `src/playback/internal/playbackmetercontroller.cpp`
- `src/playback/internal/playbackmetercontroller.h`
- `src/playback/internal/playbackuistate.cpp`
- `src/playback/internal/playbackuistate.h`
- `src/playback/iplayback.h`
- `src/playback/iplaybackconfiguration.h`
- `src/playback/iplaybackcontroller.h`
- `src/playback/iplaybackmeter.h`
- `src/playback/iplaybackmetercontroller.h`
- `src/playback/iplaybackuistate.h`
- `src/playback/iplayer.h`
- `src/playback/itrackplaybackcontrol.h`
- `src/playback/playbackcommands.h`
- `src/playback/playbackmodule.cpp`
- `src/playback/playbackmodule.h`
- `src/playback/playbacktypes.h`
- `src/playback/qml/Audacity/Playback/components/HorizontalVolumePressureMeter.qml`
- `src/playback/qml/Audacity/Playback/components/HorizontalVolumePressureRuler.qml`
- `src/playback/qml/Audacity/Playback/components/MeterStyle.qml`
- `src/playback/qml/Audacity/Playback/components/VerticalVolumeSlider.qml`
- `src/playback/qml/Audacity/Playback/components/VolumeSlider.qml`
- `src/playback/qml/Audacity/Playback/dialogs/LoopRegionInOut.qml`
- `src/playback/qml/Audacity/Playback/panels/PlaybackMeterPanel.qml`
- `src/playback/qml/Audacity/Playback/toolbars/PlaybackLevel.qml`
- `src/playback/qml/Audacity/Playback/toolbars/PlaybackMeterCustomisePopup.qml`
- `src/playback/tests/au3player_tests.cpp`
- `src/playback/tests/au3trackplaybackcontrol_tests.cpp`
- `src/playback/tests/environment.cpp`
- `src/playback/tests/mocks/playbackconfigurationmock.h`
- `src/playback/tests/mocks/playbackcontrollermock.h`
- `src/playback/tests/mocks/playbackmock.h`
- `src/playback/tests/mocks/playermock.h`
- `src/playback/tests/playbackcontroller_tests.cpp`
- `src/playback/view/common/horizontalvolumepressuremeteritem.cpp`
- `src/playback/view/common/horizontalvolumepressuremeteritem.h`
- `src/playback/view/common/metermodel.cpp`
- `src/playback/view/common/metermodel.h`
- `src/playback/view/common/playbackmetermodel.cpp`
- `src/playback/view/common/playbackmetermodel.h`
- `src/playback/view/common/playbackstatemodel.cpp`
- `src/playback/view/common/playbackstatemodel.h`
- `src/playback/view/common/playbackstatusmodel.cpp`
- `src/playback/view/common/playbackstatusmodel.h`
- `src/playback/view/common/volumepressuremeteritembase.cpp`
- `src/playback/view/common/volumepressuremeteritembase.h`
- `src/playback/view/panels/playbackmeterpanelmodel.cpp`
- `src/playback/view/panels/playbackmeterpanelmodel.h`
- `src/playback/view/toolbars/playbacktoolbarbpmitem.cpp`
- `src/playback/view/toolbars/playbacktoolbarbpmitem.h`
- `src/playback/view/toolbars/playbacktoolbarcontrolitem.cpp`
- `src/playback/view/toolbars/playbacktoolbarcontrolitem.h`
- `src/playback/view/toolbars/playbacktoolbarlevelitem.cpp`
- `src/playback/view/toolbars/playbacktoolbarlevelitem.h`
- `src/playback/view/toolbars/playbacktoolbarspeeditem.cpp`
- `src/playback/view/toolbars/playbacktoolbarspeeditem.h`
- `src/playback/view/toolbars/playbacktoolbartimeitem.cpp`
- `src/playback/view/toolbars/playbacktoolbartimeitem.h`
- `src/playback/view/toolbars/playbacktoolbartimesignatureitem.cpp`
- `src/playback/view/toolbars/playbacktoolbartimesignatureitem.h`

</details>

<details><summary><b>src/preferences</b> — 114 files</summary>

- `src/preferences/preferencesmodule.cpp`
- `src/preferences/preferencesmodule.h`
- `src/preferences/qml/Audacity/Preferences/advancedpreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/advancedpreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/AdvancedPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/appearancepreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/appearancepreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/AppearancePreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/AudioPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/commonaudioapiconfigurationmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/commonaudioapiconfigurationmodel.h`
- `src/preferences/qml/Audacity/Preferences/editpreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/editpreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/EditPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/ExportPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/exportpreferencespagemodel.cpp`
- `src/preferences/qml/Audacity/Preferences/exportpreferencespagemodel.h`
- `src/preferences/qml/Audacity/Preferences/foreign.h`
- `src/preferences/qml/Audacity/Preferences/generalpreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/generalpreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/GeneralPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/internal/AccentColorsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/AdvancedTopSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/AsioSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/AsymmetricStereoHeightsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/AudioApiSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/AudioEngineSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/AutomaticUpdateSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/AutoSaveSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/BufferAndLatencySection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/CharsetsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ClipStyleSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ColorAndWallpaperSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ComboBoxWithTitle.qml`
- `src/preferences/qml/Audacity/Preferences/internal/CrashReportsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/CursorSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/DefaultFilesSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/DeleteBehaviorSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/EffectBehaviorSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/EffectOptionsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ExportBehaviorSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ExtensionPreferencesSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/FFmpegLibrarySection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/FoldersSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/FreeSpaceSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/IncrementalPropertyControlWithTitle.qml`
- `src/preferences/qml/Audacity/Preferences/internal/KeyboardLayoutsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/LanguagesSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/LeadInRecordingSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/MeiSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/MeterDbRangeSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/MiscellaneousSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/MixerSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/MonoStereoConversionSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/NumberFormatSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/PasteBehaviorSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/PlayAtSpeedSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/PlaybackPerformanceSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/PluginLocationsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/PreferencesButtonsPanel.qml`
- `src/preferences/qml/Audacity/Preferences/internal/PreferencesMenu.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ProgramStartSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/RecordingBehaviorSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/RemoteControlSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/SampleRateSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/SaveBehaviorSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/SaveToCloudSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ScrollPagesSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/SoundActivatedRecordingSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/SpectrogramAlgorithmSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/SpectrogramBaseSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/SpectrogramColorsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/SpectrogramScaleSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/SpectrogramSelectionSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/TemporaryFilesSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ThemeAdditionalOptionsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ThemesSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/TrackDisplaySection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/UiColorsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/UiFontSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/UsageInfoSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/WorkspacesAsymmetricChannelsSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/WorkspacesTempoDetectionSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ZoomSection.qml`
- `src/preferences/qml/Audacity/Preferences/internal/ZoomToggleSection.qml`
- `src/preferences/qml/Audacity/Preferences/musicpreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/musicpreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/MusicPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/playbackpreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/playbackpreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/PlaybackPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/pluginpreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/pluginpreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/PluginPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/preferencepageitem.cpp`
- `src/preferences/qml/Audacity/Preferences/preferencepageitem.h`
- `src/preferences/qml/Audacity/Preferences/PreferencesDialog.qml`
- `src/preferences/qml/Audacity/Preferences/preferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/preferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/PreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/recordingpreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/recordingpreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/ShortcutsPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/SpectrogramPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/trackspreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/trackspreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/TracksPreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/updatepreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/updatepreferencesmodel.h`
- `src/preferences/qml/Audacity/Preferences/UpdatePreferencesPage.qml`
- `src/preferences/qml/Audacity/Preferences/usageinfopreferencesmodel.cpp`
- `src/preferences/qml/Audacity/Preferences/usageinfopreferencesmodel.h`
- `src/preferences/tests/commonaudioapiconfigurationmodel_tests.cpp`
- `src/preferences/types/preferencestypes.h`

</details>

<details><summary><b>src/project</b> — 120 files</summary>

- `src/project/iaudacityproject.h`
- `src/project/imetadata.h`
- `src/project/internal/au3/au3metadata.cpp`
- `src/project/internal/au3/au3metadata.h`
- `src/project/internal/audacityproject.cpp`
- `src/project/internal/audacityproject.h`
- `src/project/internal/iopensaveprojectscenario.h`
- `src/project/internal/opensaveprojectscenario.cpp`
- `src/project/internal/opensaveprojectscenario.h`
- `src/project/internal/platform/macos/macosrecentfilescontroller.h`
- `src/project/internal/platform/windows/windowsrecentfilescontroller.cpp`
- `src/project/internal/platform/windows/windowsrecentfilescontroller.h`
- `src/project/internal/projectactionscontroller.cpp`
- `src/project/internal/projectactionscontroller.h`
- `src/project/internal/projectautosaver.cpp`
- `src/project/internal/projectautosaver.h`
- `src/project/internal/projectcommandsregister.cpp`
- `src/project/internal/projectcommandsregister.h`
- `src/project/internal/projectcommandsstate.cpp`
- `src/project/internal/projectcommandsstate.h`
- `src/project/internal/projectconfiguration.cpp`
- `src/project/internal/projectconfiguration.h`
- `src/project/internal/projectcreator.cpp`
- `src/project/internal/projectcreator.h`
- `src/project/internal/projectprovider.h`
- `src/project/internal/recentfilescontroller.cpp`
- `src/project/internal/recentfilescontroller.h`
- `src/project/internal/thumbnailcreator.cpp`
- `src/project/internal/thumbnailcreator.h`
- `src/project/iprojectautosaver.h`
- `src/project/iprojectconfiguration.h`
- `src/project/iprojectcreator.h`
- `src/project/iprojectfilescontroller.h`
- `src/project/irecentfilescontroller.h`
- `src/project/ithumbnailcreator.h`
- `src/project/projectcommands.h`
- `src/project/projecterrors.cpp`
- `src/project/projecterrors.h`
- `src/project/projectmodule.cpp`
- `src/project/projectmodule.h`
- `src/project/qml/Audacity/Project/AlsoShareAudioComDialog.qml`
- `src/project/qml/Audacity/Project/AskLocationTypeDialog.qml`
- `src/project/qml/Audacity/Project/CloudProjectSyncDialog.qml`
- `src/project/qml/Audacity/Project/internal/NewProject/GeneralInfoItem.qml`
- `src/project/qml/Audacity/Project/internal/NewProject/GeneralInfoView.qml`
- `src/project/qml/Audacity/Project/internal/NewProject/ProjectInfoPage.qml`
- `src/project/qml/Audacity/Project/internal/NewProject/TitleListView.qml`
- `src/project/qml/Audacity/Project/internal/ProjectsPage/CloudAudioFilesView.qml`
- `src/project/qml/Audacity/Project/internal/ProjectsPage/CloudProjectIndicatorButton.qml`
- `src/project/qml/Audacity/Project/internal/ProjectsPage/CloudProjectsView.qml`
- `src/project/qml/Audacity/Project/internal/ProjectsPage/DefaultProjectListView.qml`
- `src/project/qml/Audacity/Project/internal/ProjectsPage/ProjectGridItem.qml`
- `src/project/qml/Audacity/Project/internal/ProjectsPage/ProjectListItem.qml`
- `src/project/qml/Audacity/Project/internal/ProjectsPage/ProjectThumbnail.qml`
- `src/project/qml/Audacity/Project/internal/ProjectsPage/RecentProjectsView.qml`
- `src/project/qml/Audacity/Project/internal/Properties/ProjectPropertiesFileInfoPanel.qml`
- `src/project/qml/Audacity/Project/internal/Properties/ProjectPropertiesView.qml`
- `src/project/qml/Audacity/Project/internal/Properties/PropertyItem.qml`
- `src/project/qml/Audacity/Project/internal/SaveToCloud/SaveLocationOption.qml`
- `src/project/qml/Audacity/Project/Message.qml`
- `src/project/qml/Audacity/Project/NewProjectDialog.qml`
- `src/project/qml/Audacity/Project/ProjectPropertiesDialog.qml`
- `src/project/qml/Audacity/Project/ProjectsGridView.qml`
- `src/project/qml/Audacity/Project/ProjectsListView.qml`
- `src/project/qml/Audacity/Project/ProjectsPage.qml`
- `src/project/qml/Audacity/Project/ProjectsView.qml`
- `src/project/qml/Audacity/Project/ProjectUploadedDialog.qml`
- `src/project/qml/Audacity/Project/SaveToCloudDialog.qml`
- `src/project/qml/Audacity/Project/UploadProgressDialog.qml`
- `src/project/tests/au3metadata_tests.cpp`
- `src/project/tests/audacityproject_tests.cpp`
- `src/project/tests/clearandpaste_tests.cpp`
- `src/project/tests/clipfadespersistence_tests.cpp`
- `src/project/tests/cliptempopersistence_tests.cpp`
- `src/project/tests/damagedproject_tests.cpp`
- `src/project/tests/environment.cpp`
- `src/project/tests/mocks/audacityprojectmock.h`
- `src/project/tests/mocks/cloudprojectsprovidermock.h`
- `src/project/tests/mocks/dummyeffectinstancefactory.h`
- `src/project/tests/mocks/projectconfigurationmock.h`
- `src/project/tests/mocks/projectfilescontrollermock.h`
- `src/project/tests/mocks/projectviewstatecreatormock.h`
- `src/project/tests/mocks/trackeditprojectcreatormock.h`
- `src/project/tests/playbackfades_tests.cpp`
- `src/project/tests/projectrecovery_tests.cpp`
- `src/project/tests/realtimeeffectspersistence_tests.cpp`
- `src/project/tests/testtools.h`
- `src/project/tests/waveformfades_tests.cpp`
- `src/project/types/projectmeta.h`
- `src/project/types/projecttypes.h`
- `src/project/view/abstractitemmodel.cpp`
- `src/project/view/abstractitemmodel.h`
- `src/project/view/cloudaudiofilecontextmenumodel.cpp`
- `src/project/view/cloudaudiofilecontextmenumodel.h`
- `src/project/view/cloudaudiofilesmodel.cpp`
- `src/project/view/cloudaudiofilesmodel.h`
- `src/project/view/cloudprojectcontextmenumodel.cpp`
- `src/project/view/cloudprojectcontextmenumodel.h`
- `src/project/view/cloudprojectsmodel.cpp`
- `src/project/view/cloudprojectsmodel.h`
- `src/project/view/cloudprojectstatuswatcher.cpp`
- `src/project/view/cloudprojectstatuswatcher.h`
- `src/project/view/cloudprojectsyncmodel.cpp`
- `src/project/view/cloudprojectsyncmodel.h`
- `src/project/view/newprojectmodel.cpp`
- `src/project/view/newprojectmodel.h`
- `src/project/view/pixmapprojectthumbnailview.cpp`
- `src/project/view/pixmapprojectthumbnailview.h`
- `src/project/view/projectpropertiesmodel.cpp`
- `src/project/view/projectpropertiesmodel.h`
- `src/project/view/projectspagemodel.cpp`
- `src/project/view/projectspagemodel.h`
- `src/project/view/projectthumbnailloader.cpp`
- `src/project/view/projectthumbnailloader.h`
- `src/project/view/recentprojectcontextmenumodel.cpp`
- `src/project/view/recentprojectcontextmenumodel.h`
- `src/project/view/recentprojectsmodel.cpp`
- `src/project/view/recentprojectsmodel.h`
- `src/project/view/thumbnailloader.cpp`
- `src/project/view/thumbnailloader.h`

</details>

<details><summary><b>src/projectrecovery</b> — 39 files</summary>

- `src/projectrecovery/internal/binaryxml.cpp`
- `src/projectrecovery/internal/binaryxml.h`
- `src/projectrecovery/internal/database.cpp`
- `src/projectrecovery/internal/database.h`
- `src/projectrecovery/internal/documentedit.cpp`
- `src/projectrecovery/internal/documentedit.h`
- `src/projectrecovery/internal/projectdocument.cpp`
- `src/projectrecovery/internal/projectdocument.h`
- `src/projectrecovery/internal/projectinspector.cpp`
- `src/projectrecovery/internal/projectinspector.h`
- `src/projectrecovery/internal/projectrecoverycommandscontroller.cpp`
- `src/projectrecovery/internal/projectrecoverycommandscontroller.h`
- `src/projectrecovery/internal/projectrecoverycommandsregister.cpp`
- `src/projectrecovery/internal/projectrecoverycommandsregister.h`
- `src/projectrecovery/internal/projectrecoverycommandsstate.cpp`
- `src/projectrecovery/internal/projectrecoverycommandsstate.h`
- `src/projectrecovery/internal/projectrecoveryservice.cpp`
- `src/projectrecovery/internal/projectrecoveryservice.h`
- `src/projectrecovery/internal/projectrepairer.cpp`
- `src/projectrecovery/internal/projectrepairer.h`
- `src/projectrecovery/internal/workingcopy.cpp`
- `src/projectrecovery/internal/workingcopy.h`
- `src/projectrecovery/iprojectrecoveryservice.h`
- `src/projectrecovery/projectrecoverycommands.h`
- `src/projectrecovery/projectrecoveryerrors.h`
- `src/projectrecovery/projectrecoverymodule.cpp`
- `src/projectrecovery/projectrecoverymodule.h`
- `src/projectrecovery/qml/Audacity/ProjectRecovery/ProjectRecoveryDialog.qml`
- `src/projectrecovery/qml/Audacity/ProjectRecovery/projectrecoverywizardmodel.cpp`
- `src/projectrecovery/qml/Audacity/ProjectRecovery/projectrecoverywizardmodel.h`
- `src/projectrecovery/tests/binaryxml_tests.cpp`
- `src/projectrecovery/tests/database_tests.cpp`
- `src/projectrecovery/tests/documentedit_tests.cpp`
- `src/projectrecovery/tests/projectdocument_tests.cpp`
- `src/projectrecovery/tests/projectinspector_tests.cpp`
- `src/projectrecovery/tests/projectrecoveryservice_tests.cpp`
- `src/projectrecovery/tests/projectrepairer_tests.cpp`
- `src/projectrecovery/tests/testprojectbuilder.cpp`
- `src/projectrecovery/tests/testprojectbuilder.h`

</details>

<details><summary><b>src/projectscene</b> — 317 files</summary>

- `src/projectscene/internal/au3/trackheightattachment.cpp`
- `src/projectscene/internal/au3/trackheightattachment.h`
- `src/projectscene/internal/au3/trackrulertypeattachment.cpp`
- `src/projectscene/internal/au3/trackrulertypeattachment.h`
- `src/projectscene/internal/au3/trackviewtypeattachment.cpp`
- `src/projectscene/internal/au3/trackviewtypeattachment.h`
- `src/projectscene/internal/au3/viewinfo.cpp`
- `src/projectscene/internal/au3/viewinfo.h`
- `src/projectscene/internal/au3/waveformscale.cpp`
- `src/projectscene/internal/au3/waveformscale.h`
- `src/projectscene/internal/irealtimeeffectpaneltrackselection.h`
- `src/projectscene/internal/projectsceneactionscontroller.cpp`
- `src/projectscene/internal/projectsceneactionscontroller.h`
- `src/projectscene/internal/projectscenecommandsregister.cpp`
- `src/projectscene/internal/projectscenecommandsregister.h`
- `src/projectscene/internal/projectscenecommandsstate.cpp`
- `src/projectscene/internal/projectscenecommandsstate.h`
- `src/projectscene/internal/projectsceneconfiguration.cpp`
- `src/projectscene/internal/projectsceneconfiguration.h`
- `src/projectscene/internal/projectsceneuistate.cpp`
- `src/projectscene/internal/projectsceneuistate.h`
- `src/projectscene/internal/projectviewstate.cpp`
- `src/projectscene/internal/projectviewstate.h`
- `src/projectscene/internal/projectviewstatecreator.cpp`
- `src/projectscene/internal/projectviewstatecreator.h`
- `src/projectscene/internal/realtimeeffectpaneltrackselection.cpp`
- `src/projectscene/internal/realtimeeffectpaneltrackselection.h`
- `src/projectscene/internal/tapholdshortcut.cpp`
- `src/projectscene/internal/tapholdshortcut.h`
- `src/projectscene/internal/trackheightcontroller.cpp`
- `src/projectscene/internal/trackheightcontroller.h`
- `src/projectscene/iplaypositionviewcontroller.h`
- `src/projectscene/iprojectsceneactionscontroller.h`
- `src/projectscene/iprojectsceneconfiguration.h`
- `src/projectscene/iprojectsceneuistate.h`
- `src/projectscene/iprojectviewstate.h`
- `src/projectscene/iprojectviewstatecreator.h`
- `src/projectscene/itimelineviewcontroller.h`
- `src/projectscene/projectscenecommands.h`
- `src/projectscene/projectscenemodule.cpp`
- `src/projectscene/projectscenemodule.h`
- `src/projectscene/qml/Audacity/ProjectScene/common/TracksListView.qml`
- `src/projectscene/qml/Audacity/ProjectScene/historypanel/HistoryPanel.qml`
- `src/projectscene/qml/Audacity/ProjectScene/statusbar/SelectionStatus.qml`
- `src/projectscene/qml/Audacity/ProjectScene/toolbars/internal/CustomiseView.qml`
- `src/projectscene/qml/Audacity/ProjectScene/toolbars/internal/PlaybackToolBarActionDelegate.qml`
- `src/projectscene/qml/Audacity/ProjectScene/toolbars/internal/PlaybackToolBarCustomisePopup.qml`
- `src/projectscene/qml/Audacity/ProjectScene/toolbars/PlaybackToolBar.qml`
- `src/projectscene/qml/Audacity/ProjectScene/toolbars/ProjectToolBar.qml`
- `src/projectscene/qml/Audacity/ProjectScene/toolbars/UndoRedoToolBar.qml`
- `src/projectscene/qml/Audacity/ProjectScene/toolbars/WorkspacesToolBar.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackruler/SpectrogramTrackRulers.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackruler/TrackRulerCustomizePopup.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackruler/WaveformRuler.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ChannelSplitter.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ClipFade.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ClipFadeHandle.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ClipFades.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/clipfades/ClipFadesEditDialog.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/clipfades/FadeSection.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ClipHandleIcon.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ClipHandles.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ClipItem.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ClipItemPropertyButton.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ClipPreview.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/FadeTypeOptions.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ImportDropArea.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/ItemsSelection.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/LabelEar.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/labeleditor/AddNewLabelTrackDialog.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/labeleditor/LabelEditorDialog.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/labeleditor/LabelEditorLabelsTableView.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/labeleditor/LabelEditorTopPanel.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/LabelHeader.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/LabelItem.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/LabelStalk.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/LoopRegionGuideline.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/pitchandspeed/GeneralSection.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/pitchandspeed/PitchAndSpeedChangeDialog.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/pitchandspeed/PitchSection.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/pitchandspeed/PropertyView.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/pitchandspeed/SpeedSection.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/PlaybackSeekLine.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/PlayCursorHead.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/PlayCursorLine.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/PlayRegion.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/Timeline.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/TrackClipsContainer.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/TrackItemsContainer.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/TrackLabelsContainer.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/TracksItemsView.qml`
- `src/projectscene/qml/Audacity/ProjectScene/tracksitemsview/VerticalRulersPanel.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/AddNewTrackPopup.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/audio/KnobControl.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/audio/PanKnob.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/audio/VolumePressureMeter.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/audio/VolumePressureRuler.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/audio/VolumeSlider.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/EditableLabel.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/LabelTrackItem.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/RealtimeEffectListItem.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/RealtimeEffectListItemButtonBackground.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/TrackEffectList.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/TrackEffectsSection.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/TrackItem.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/TrackSelectionBar.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/TracksPanel.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/TracksTitleBar.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/TracksTitleBarBackground.qml`
- `src/projectscene/qml/Audacity/ProjectScene/trackspanel/WaveTrackItem.qml`
- `src/projectscene/tests/doubleclickselection_tests.cpp`
- `src/projectscene/tests/environment.cpp`
- `src/projectscene/tests/findguideline_tests.cpp`
- `src/projectscene/tests/marqueeselection_tests.cpp`
- `src/projectscene/tests/mocks/audacity4projectmock.h`
- `src/projectscene/tests/mocks/audiooutputmock.h`
- `src/projectscene/tests/mocks/globalcontextmock.h`
- `src/projectscene/tests/mocks/projectsceneconfigurationmock.h`
- `src/projectscene/tests/mocks/projectviewstatemock.h`
- `src/projectscene/tests/playcursorcontroller_tests.cpp`
- `src/projectscene/tests/playpositionactioncontroller_tests.cpp`
- `src/projectscene/tests/projectviewstate_tests.cpp`
- `src/projectscene/tests/sample_tests.cpp`
- `src/projectscene/tests/selectionbelowtracks_tests.cpp`
- `src/projectscene/tests/snaptestaccess.h`
- `src/projectscene/tests/snaptimeformatter_tests.cpp`
- `src/projectscene/tests/timeformat_tests.cpp`
- `src/projectscene/tests/trackclipsboundaryedit_tests.cpp`
- `src/projectscene/tests/trackclipsclipitemwanted_tests.cpp`
- `src/projectscene/tests/trackclipsfadeedit_tests.cpp`
- `src/projectscene/tests/trackclipsnavigationentry_tests.cpp`
- `src/projectscene/tests/trackheightcontroller_tests.cpp`
- `src/projectscene/tests/trackitemsmovecontroller_tests.cpp`
- `src/projectscene/tests/trackitemsselection_tests.cpp`
- `src/projectscene/tests/tracklabelslayoutmanager_tests.cpp`
- `src/projectscene/tests/wavedatacache_tests.cpp`
- `src/projectscene/tests/wavescenegraph_tests.cpp`
- `src/projectscene/types/projectscenetypes.h`
- `src/projectscene/view/common/customcursor.cpp`
- `src/projectscene/view/common/customcursor.h`
- `src/projectscene/view/common/selectioncolor.cpp`
- `src/projectscene/view/common/selectioncolor.h`
- `src/projectscene/view/common/tracksviewstatemodel.cpp`
- `src/projectscene/view/common/tracksviewstatemodel.h`
- `src/projectscene/view/common/trackviewstatemodel.cpp`
- `src/projectscene/view/common/trackviewstatemodel.h`
- `src/projectscene/view/historypanel/historypanelmodel.cpp`
- `src/projectscene/view/historypanel/historypanelmodel.h`
- `src/projectscene/view/playcursor/playcursorcontroller.cpp`
- `src/projectscene/view/playcursor/playcursorcontroller.h`
- `src/projectscene/view/playcursor/playpositionactioncontroller.cpp`
- `src/projectscene/view/playcursor/playpositionactioncontroller.h`
- `src/projectscene/view/statusbar/selectionstatusmodel.cpp`
- `src/projectscene/view/statusbar/selectionstatusmodel.h`
- `src/projectscene/view/timeline/beatsmeasuresformat.cpp`
- `src/projectscene/view/timeline/beatsmeasuresformat.h`
- `src/projectscene/view/timeline/gridlines.cpp`
- `src/projectscene/view/timeline/gridlines.h`
- `src/projectscene/view/timeline/irulerformat.h`
- `src/projectscene/view/timeline/playregioncontroller.cpp`
- `src/projectscene/view/timeline/playregioncontroller.h`
- `src/projectscene/view/timeline/playregionmodel.cpp`
- `src/projectscene/view/timeline/playregionmodel.h`
- `src/projectscene/view/timeline/snaptimeformatter.cpp`
- `src/projectscene/view/timeline/snaptimeformatter.h`
- `src/projectscene/view/timeline/timeformat.cpp`
- `src/projectscene/view/timeline/timeformat.h`
- `src/projectscene/view/timeline/timelinecontext.cpp`
- `src/projectscene/view/timeline/timelinecontext.h`
- `src/projectscene/view/timeline/timelinecontextmenumodel.cpp`
- `src/projectscene/view/timeline/timelinecontextmenumodel.h`
- `src/projectscene/view/timeline/timelineruler.cpp`
- `src/projectscene/view/timeline/timelineruler.h`
- `src/projectscene/view/timeline/timelineviewcontroller.cpp`
- `src/projectscene/view/timeline/timelineviewcontroller.h`
- `src/projectscene/view/toolbars/audiosetupcontextmenumodel.cpp`
- `src/projectscene/view/toolbars/audiosetupcontextmenumodel.h`
- `src/projectscene/view/toolbars/playbacktoolbarconfig.h`
- `src/projectscene/view/toolbars/playbacktoolbarcustomiseitem.cpp`
- `src/projectscene/view/toolbars/playbacktoolbarcustomiseitem.h`
- `src/projectscene/view/toolbars/playbacktoolbarcustomisemodel.cpp`
- `src/projectscene/view/toolbars/playbacktoolbarcustomisemodel.h`
- `src/projectscene/view/toolbars/playbacktoolbarmodel.cpp`
- `src/projectscene/view/toolbars/playbacktoolbarmodel.h`
- `src/projectscene/view/toolbars/projecttoolbarmodel.cpp`
- `src/projectscene/view/toolbars/projecttoolbarmodel.h`
- `src/projectscene/view/toolbars/snaptoolbaritem.cpp`
- `src/projectscene/view/toolbars/snaptoolbaritem.h`
- `src/projectscene/view/toolbars/undoredotoolbarmodel.cpp`
- `src/projectscene/view/toolbars/undoredotoolbarmodel.h`
- `src/projectscene/view/toolbars/workspacestoolbarmodel.cpp`
- `src/projectscene/view/toolbars/workspacestoolbarmodel.h`
- `src/projectscene/view/trackruler/dblinearbaseruler.cpp`
- `src/projectscene/view/trackruler/dblinearbaseruler.h`
- `src/projectscene/view/trackruler/dblinearmonoruler.cpp`
- `src/projectscene/view/trackruler/dblinearmonoruler.h`
- `src/projectscene/view/trackruler/dblinearstereoruler.cpp`
- `src/projectscene/view/trackruler/dblinearstereoruler.h`
- `src/projectscene/view/trackruler/dblogbaseruler.cpp`
- `src/projectscene/view/trackruler/dblogbaseruler.h`
- `src/projectscene/view/trackruler/dblogmonoruler.cpp`
- `src/projectscene/view/trackruler/dblogmonoruler.h`
- `src/projectscene/view/trackruler/dblogstereoruler.cpp`
- `src/projectscene/view/trackruler/dblogstereoruler.h`
- `src/projectscene/view/trackruler/itrackruler.h`
- `src/projectscene/view/trackruler/linearbaseruler.cpp`
- `src/projectscene/view/trackruler/linearbaseruler.h`
- `src/projectscene/view/trackruler/linearmonoruler.cpp`
- `src/projectscene/view/trackruler/linearmonoruler.h`
- `src/projectscene/view/trackruler/linearstereoruler.cpp`
- `src/projectscene/view/trackruler/linearstereoruler.h`
- `src/projectscene/view/trackruler/trackrulermodel.cpp`
- `src/projectscene/view/trackruler/trackrulermodel.h`
- `src/projectscene/view/tracksitemsview/au3/clipfadecurveitem.cpp`
- `src/projectscene/view/tracksitemsview/au3/clipfadecurveitem.h`
- `src/projectscene/view/tracksitemsview/au3/iminmaxrmspainter.h`
- `src/projectscene/view/tracksitemsview/au3/minmaxrmspainter.cpp`
- `src/projectscene/view/tracksitemsview/au3/minmaxrmspainter.h`
- `src/projectscene/view/tracksitemsview/au3/samplespainterutils.cpp`
- `src/projectscene/view/tracksitemsview/au3/samplespainterutils.h`
- `src/projectscene/view/tracksitemsview/au3/WaveformPainter.cpp`
- `src/projectscene/view/tracksitemsview/au3/WaveformPainter.h`
- `src/projectscene/view/tracksitemsview/au3/WaveformSettings.cpp`
- `src/projectscene/view/tracksitemsview/au3/WaveformSettings.h`
- `src/projectscene/view/tracksitemsview/au3/WaveMetrics.h`
- `src/projectscene/view/tracksitemsview/au3/wavepainterutils.cpp`
- `src/projectscene/view/tracksitemsview/au3/wavepainterutils.h`
- `src/projectscene/view/tracksitemsview/canvascontextmenumodel.cpp`
- `src/projectscene/view/tracksitemsview/canvascontextmenumodel.h`
- `src/projectscene/view/tracksitemsview/clipcontextmenumodel.cpp`
- `src/projectscene/view/tracksitemsview/clipcontextmenumodel.h`
- `src/projectscene/view/tracksitemsview/clipfadeseditmodel.cpp`
- `src/projectscene/view/tracksitemsview/clipfadeseditmodel.h`
- `src/projectscene/view/tracksitemsview/dropcontroller.cpp`
- `src/projectscene/view/tracksitemsview/dropcontroller.h`
- `src/projectscene/view/tracksitemsview/fadetypeconversion.h`
- `src/projectscene/view/tracksitemsview/iwavepainter.h`
- `src/projectscene/view/tracksitemsview/labelcontextmenumodel.cpp`
- `src/projectscene/view/tracksitemsview/labelcontextmenumodel.h`
- `src/projectscene/view/tracksitemsview/labeleditor/addnewlabeltrackmodel.cpp`
- `src/projectscene/view/tracksitemsview/labeleditor/addnewlabeltrackmodel.h`
- `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewmodel.cpp`
- `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewmodel.h`
- `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewtimecodecell.cpp`
- `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewtimecodecell.h`
- `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewtrackcell.cpp`
- `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewtrackcell.h`
- `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewverticalheader.cpp`
- `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewverticalheader.h`
- `src/projectscene/view/tracksitemsview/mousehelper.cpp`
- `src/projectscene/view/tracksitemsview/mousehelper.h`
- `src/projectscene/view/tracksitemsview/multiclipcontextmenumodel.cpp`
- `src/projectscene/view/tracksitemsview/multiclipcontextmenumodel.h`
- `src/projectscene/view/tracksitemsview/pitchandspeedchangemodel.cpp`
- `src/projectscene/view/tracksitemsview/pitchandspeedchangemodel.h`
- `src/projectscene/view/tracksitemsview/selectioncontextmenumodel.cpp`
- `src/projectscene/view/tracksitemsview/selectioncontextmenumodel.h`
- `src/projectscene/view/tracksitemsview/selectionviewcontroller.cpp`
- `src/projectscene/view/tracksitemsview/selectionviewcontroller.h`
- `src/projectscene/view/tracksitemsview/splittoolcontroller.cpp`
- `src/projectscene/view/tracksitemsview/splittoolcontroller.h`
- `src/projectscene/view/tracksitemsview/trackclipitem.cpp`
- `src/projectscene/view/tracksitemsview/trackclipitem.h`
- `src/projectscene/view/tracksitemsview/trackclipslistmodel.cpp`
- `src/projectscene/view/tracksitemsview/trackclipslistmodel.h`
- `src/projectscene/view/tracksitemsview/trackclipsview.cpp`
- `src/projectscene/view/tracksitemsview/trackclipsview.h`
- `src/projectscene/view/tracksitemsview/trackitemslistmodel.cpp`
- `src/projectscene/view/tracksitemsview/trackitemslistmodel.h`
- `src/projectscene/view/tracksitemsview/trackitemsmovecontroller.cpp`
- `src/projectscene/view/tracksitemsview/trackitemsmovecontroller.h`
- `src/projectscene/view/tracksitemsview/tracklabelitem.cpp`
- `src/projectscene/view/tracksitemsview/tracklabelitem.h`
- `src/projectscene/view/tracksitemsview/tracklabelslayoutmanager.cpp`
- `src/projectscene/view/tracksitemsview/tracklabelslayoutmanager.h`
- `src/projectscene/view/tracksitemsview/tracklabelslistmodel.cpp`
- `src/projectscene/view/tracksitemsview/tracklabelslistmodel.h`
- `src/projectscene/view/tracksitemsview/viewtrackitem.cpp`
- `src/projectscene/view/tracksitemsview/viewtrackitem.h`
- `src/projectscene/view/tracksitemsview/viewtrackslistmodel.cpp`
- `src/projectscene/view/tracksitemsview/viewtrackslistmodel.h`
- `src/projectscene/view/tracksitemsview/wavecolumn.h`
- `src/projectscene/view/tracksitemsview/wavedisplaybounds.h`
- `src/projectscene/view/tracksitemsview/wavescenegraph.cpp`
- `src/projectscene/view/tracksitemsview/wavescenegraph.h`
- `src/projectscene/view/tracksitemsview/waveview.cpp`
- `src/projectscene/view/tracksitemsview/waveview.h`
- `src/projectscene/view/tracksitemsview/waveviewnotifier.cpp`
- `src/projectscene/view/tracksitemsview/waveviewnotifier.h`
- `src/projectscene/view/trackspanel/addeffectmenumodel.cpp`
- `src/projectscene/view/trackspanel/addeffectmenumodel.h`
- `src/projectscene/view/trackspanel/labeltrackitem.cpp`
- `src/projectscene/view/trackspanel/labeltrackitem.h`
- `src/projectscene/view/trackspanel/paneltrackslistmodel.cpp`
- `src/projectscene/view/trackspanel/paneltrackslistmodel.h`
- `src/projectscene/view/trackspanel/realtimeeffectlistitemmenumodel.cpp`
- `src/projectscene/view/trackspanel/realtimeeffectlistitemmenumodel.h`
- `src/projectscene/view/trackspanel/realtimeeffectlistitemmodel.cpp`
- `src/projectscene/view/trackspanel/realtimeeffectlistitemmodel.h`
- `src/projectscene/view/trackspanel/realtimeeffectlistmodel.cpp`
- `src/projectscene/view/trackspanel/realtimeeffectlistmodel.h`
- `src/projectscene/view/trackspanel/realtimeeffectmenumodelbase.cpp`
- `src/projectscene/view/trackspanel/realtimeeffectmenumodelbase.h`
- `src/projectscene/view/trackspanel/realtimeeffectrowactionscontroller.cpp`
- `src/projectscene/view/trackspanel/realtimeeffectrowactionscontroller.h`
- `src/projectscene/view/trackspanel/realtimeeffectsectionmodel.cpp`
- `src/projectscene/view/trackspanel/realtimeeffectsectionmodel.h`
- `src/projectscene/view/trackspanel/trackcontextmenumodel.cpp`
- `src/projectscene/view/trackspanel/trackcontextmenumodel.h`
- `src/projectscene/view/trackspanel/trackitem.cpp`
- `src/projectscene/view/trackspanel/trackitem.h`
- `src/projectscene/view/trackspanel/trackspanelcontextmenumodel.cpp`
- `src/projectscene/view/trackspanel/trackspanelcontextmenumodel.h`
- `src/projectscene/view/trackspanel/volumepressuremeteritem.cpp`
- `src/projectscene/view/trackspanel/volumepressuremeteritem.h`
- `src/projectscene/view/trackspanel/wavetrackitem.cpp`
- `src/projectscene/view/trackspanel/wavetrackitem.h`

</details>

<details><summary><b>src/record</b> — 61 files</summary>

- `src/record/iaudioinput.h`
- `src/record/internal/au3/au3audioinput.cpp`
- `src/record/internal/au3/au3audioinput.h`
- `src/record/internal/au3/au3record.cpp`
- `src/record/internal/au3/au3record.h`
- `src/record/internal/au3/au3recordingtracks.cpp`
- `src/record/internal/au3/au3recordingtracks.h`
- `src/record/internal/recordcommandsregister.cpp`
- `src/record/internal/recordcommandsregister.h`
- `src/record/internal/recordcommandsstate.cpp`
- `src/record/internal/recordcommandsstate.h`
- `src/record/internal/recordconfiguration.cpp`
- `src/record/internal/recordconfiguration.h`
- `src/record/internal/recordcontroller.cpp`
- `src/record/internal/recordcontroller.h`
- `src/record/internal/recordmetercontroller.cpp`
- `src/record/internal/recordmetercontroller.h`
- `src/record/internal/timedrecordingformatter.cpp`
- `src/record/internal/timedrecordingformatter.h`
- `src/record/internal/timedrecordingscenario.cpp`
- `src/record/internal/timedrecordingscenario.h`
- `src/record/irecord.h`
- `src/record/irecordconfiguration.h`
- `src/record/irecordcontroller.h`
- `src/record/irecordmetercontroller.h`
- `src/record/itimedrecordingscenario.h`
- `src/record/qml/Audacity/Record/internal/RecordLevelPopup.qml`
- `src/record/qml/Audacity/Record/leadinrecordingindicatormodel.cpp`
- `src/record/qml/Audacity/Record/leadinrecordingindicatormodel.h`
- `src/record/qml/Audacity/Record/playbacktoolbarrecordlevelitem.cpp`
- `src/record/qml/Audacity/Record/playbacktoolbarrecordlevelitem.h`
- `src/record/qml/Audacity/Record/RecordLevel.qml`
- `src/record/qml/Audacity/Record/recordmetermodel.cpp`
- `src/record/qml/Audacity/Record/recordmetermodel.h`
- `src/record/qml/Audacity/Record/SoundActivationLevelControl.qml`
- `src/record/qml/Audacity/Record/SoundActivationLevelDialog.qml`
- `src/record/qml/Audacity/Record/soundactivationlevelmodel.cpp`
- `src/record/qml/Audacity/Record/soundactivationlevelmodel.h`
- `src/record/qml/Audacity/Record/TimedRecordingDialog.qml`
- `src/record/qml/Audacity/Record/TimedRecordingProgressDialog.qml`
- `src/record/qml/Audacity/Record/timedrecordingprogressmodel.cpp`
- `src/record/qml/Audacity/Record/timedrecordingprogressmodel.h`
- `src/record/qml/Audacity/Record/timedrecordingsetupmodel.cpp`
- `src/record/qml/Audacity/Record/timedrecordingsetupmodel.h`
- `src/record/qml/Audacity/Record/timedrecordingviewformatter.cpp`
- `src/record/qml/Audacity/Record/timedrecordingviewformatter.h`
- `src/record/recordcommands.h`
- `src/record/recorderrors.h`
- `src/record/recordmodule.cpp`
- `src/record/recordmodule.h`
- `src/record/tests/au3audioinput_tests.cpp`
- `src/record/tests/au3record_tests.cpp`
- `src/record/tests/environment.cpp`
- `src/record/tests/mocks/recordconfigurationmock.h`
- `src/record/tests/mocks/recordcontrollermock.h`
- `src/record/tests/mocks/recordmetercontrollermock.h`
- `src/record/tests/mocks/recordmock.h`
- `src/record/tests/recordcontroller_tests.cpp`
- `src/record/tests/timedrecordingformatter_tests.cpp`
- `src/record/tests/timedrecordingschedule_tests.cpp`
- `src/record/timedrecordingtypes.h`

</details>

<details><summary><b>src/shared</b> — 14 files</summary>

- `src/shared/axis/axislabel.cpp`
- `src/shared/axis/axislabel.h`
- `src/shared/axis/axisscale.h`
- `src/shared/axis/axisticks.cpp`
- `src/shared/axis/axisticks.h`
- `src/shared/axis/axistypes.h`
- `src/shared/axis/numberscale.h`
- `src/shared/io/uniquefilenames.cpp`
- `src/shared/io/uniquefilenames.h`
- `src/shared/tests/axisticks_tests.cpp`
- `src/shared/tests/uniquefilenames_tests.cpp`
- `src/shared/types/decibel.cpp`
- `src/shared/types/decibel.h`
- `src/shared/types/workspacetitles.h`

</details>

<details><summary><b>src/spectrogram</b> — 106 files</summary>

- `src/spectrogram/ifrequencyselectioncontroller.h`
- `src/spectrogram/iglobalspectrogramconfiguration.h`
- `src/spectrogram/internal/au3/au3clipchannelreader.cpp`
- `src/spectrogram/internal/au3/au3clipchannelreader.h`
- `src/spectrogram/internal/au3/au3concurrentclipchannelreader.cpp`
- `src/spectrogram/internal/au3/au3concurrentclipchannelreader.h`
- `src/spectrogram/internal/au3/au3frequencyselectionrestorer.cpp`
- `src/spectrogram/internal/au3/au3frequencyselectionrestorer.h`
- `src/spectrogram/internal/au3/au3peakfinder.cpp`
- `src/spectrogram/internal/au3/au3peakfinder.h`
- `src/spectrogram/internal/au3/au3peakfinderfactory.cpp`
- `src/spectrogram/internal/au3/au3peakfinderfactory.h`
- `src/spectrogram/internal/au3/au3spectrogramclipchannelpainter.cpp`
- `src/spectrogram/internal/au3/au3spectrogramclipchannelpainter.h`
- `src/spectrogram/internal/au3/au3spectrogrampainter.cpp`
- `src/spectrogram/internal/au3/au3spectrogrampainter.h`
- `src/spectrogram/internal/au3/au3spectrogramsettings.cpp`
- `src/spectrogram/internal/au3/au3spectrogramsettings.h`
- `src/spectrogram/internal/au3/au3spectrogramtypes.h`
- `src/spectrogram/internal/au3/au3spectrogramutils.h`
- `src/spectrogram/internal/au3/au3trackspectrogramconfiguration.cpp`
- `src/spectrogram/internal/au3/au3trackspectrogramconfiguration.h`
- `src/spectrogram/internal/au3/SpectrumCache.cpp`
- `src/spectrogram/internal/au3/SpectrumCache.h`
- `src/spectrogram/internal/clipparameters.cpp`
- `src/spectrogram/internal/clipparameters.h`
- `src/spectrogram/internal/frequencyselectioncontroller.cpp`
- `src/spectrogram/internal/frequencyselectioncontroller.h`
- `src/spectrogram/internal/globalspectrogramconfiguration.cpp`
- `src/spectrogram/internal/globalspectrogramconfiguration.h`
- `src/spectrogram/internal/iclipchannelreader.h`
- `src/spectrogram/internal/ifrequencyselectionrestorer.h`
- `src/spectrogram/internal/ipeakfinder.h`
- `src/spectrogram/internal/ipeakfinderfactory.h`
- `src/spectrogram/internal/ispectrogrampainter.h`
- `src/spectrogram/internal/macromagic.h`
- `src/spectrogram/internal/roseuscolormaps.h`
- `src/spectrogram/internal/snapshotspectrogramconfiguration.h`
- `src/spectrogram/internal/spectraleffectsregister.cpp`
- `src/spectrogram/internal/spectraleffectsregister.h`
- `src/spectrogram/internal/spectrogramactionscontroller.cpp`
- `src/spectrogram/internal/spectrogramactionscontroller.h`
- `src/spectrogram/internal/spectrogramcolordefinitions.cpp`
- `src/spectrogram/internal/spectrogramcolordefinitions.h`
- `src/spectrogram/internal/spectrogramcolorregister.cpp`
- `src/spectrogram/internal/spectrogramcolorregister.h`
- `src/spectrogram/internal/spectrogramcolors.cpp`
- `src/spectrogram/internal/spectrogramcolors.h`
- `src/spectrogram/internal/spectrogramcommandsregister.cpp`
- `src/spectrogram/internal/spectrogramcommandsregister.h`
- `src/spectrogram/internal/spectrogramcommandsstate.cpp`
- `src/spectrogram/internal/spectrogramcommandsstate.h`
- `src/spectrogram/internal/spectrogramservice.cpp`
- `src/spectrogram/internal/spectrogramservice.h`
- `src/spectrogram/internal/spectrogramutils.cpp`
- `src/spectrogram/internal/spectrogramutils.h`
- `src/spectrogram/ispectraleffectsregister.h`
- `src/spectrogram/ispectrogramconfiguration.h`
- `src/spectrogram/ispectrogramservice.h`
- `src/spectrogram/itrackspectrogramconfiguration.h`
- `src/spectrogram/qml/Audacity/Spectrogram/ChannelSpectralSelectionContainer.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/ClipSpectrogramView.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/SpectrogramChannelRuler.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/SpectrogramRulerCustomizePopup.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/TrackSpectralSelectionContainer.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/TrackSpectrogramAlgorithmSection.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/TrackSpectrogramBaseSection.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/TrackSpectrogramColorsSection.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/TrackSpectrogramScaleSection.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/TrackSpectrogramSelectionSection.qml`
- `src/spectrogram/qml/Audacity/Spectrogram/TrackSpectrogramSettingsDialog.qml`
- `src/spectrogram/spectrogramcommands.h`
- `src/spectrogram/spectrogrammodule.cpp`
- `src/spectrogram/spectrogrammodule.h`
- `src/spectrogram/spectrogramtypes.cpp`
- `src/spectrogram/spectrogramtypes.h`
- `src/spectrogram/tests/mocks/frequencyselectioncontrollermock.h`
- `src/spectrogram/tests/mocks/globalspectrogramconfigurationmock.h`
- `src/spectrogram/view/abstractsectionparameterslistmodel.cpp`
- `src/spectrogram/view/abstractsectionparameterslistmodel.h`
- `src/spectrogram/view/abstractspectrogramsettingsmodel.cpp`
- `src/spectrogram/view/abstractspectrogramsettingsmodel.h`
- `src/spectrogram/view/algorithmsectionparameterlistmodel.cpp`
- `src/spectrogram/view/algorithmsectionparameterlistmodel.h`
- `src/spectrogram/view/channelspectralselectionmodel.cpp`
- `src/spectrogram/view/channelspectralselectionmodel.h`
- `src/spectrogram/view/clipchannelspectrogramview.cpp`
- `src/spectrogram/view/clipchannelspectrogramview.h`
- `src/spectrogram/view/colorsectionparameterlistmodel.cpp`
- `src/spectrogram/view/colorsectionparameterlistmodel.h`
- `src/spectrogram/view/globalspectrogramsettingsmodel.cpp`
- `src/spectrogram/view/globalspectrogramsettingsmodel.h`
- `src/spectrogram/view/ispectrogramviewservice.h`
- `src/spectrogram/view/scalesectionparameterlistmodel.cpp`
- `src/spectrogram/view/scalesectionparameterlistmodel.h`
- `src/spectrogram/view/spectrogramchannelrulermodel.cpp`
- `src/spectrogram/view/spectrogramchannelrulermodel.h`
- `src/spectrogram/view/spectrogramhit.cpp`
- `src/spectrogram/view/spectrogramhit.h`
- `src/spectrogram/view/spectrogramviewservice.cpp`
- `src/spectrogram/view/spectrogramviewservice.h`
- `src/spectrogram/view/spectrogramviewutils.h`
- `src/spectrogram/view/trackspectrogramcontextmenumodel.cpp`
- `src/spectrogram/view/trackspectrogramcontextmenumodel.h`
- `src/spectrogram/view/trackspectrogramsettingsmodel.cpp`
- `src/spectrogram/view/trackspectrogramsettingsmodel.h`

</details>

<details><summary><b>src/stubs</b> — 29 files</summary>

- `src/stubs/au3cloud/au3audiocomservicestub.cpp`
- `src/stubs/au3cloud/au3audiocomservicestub.h`
- `src/stubs/au3cloud/au3cloudconfigurationstub.cpp`
- `src/stubs/au3cloud/au3cloudconfigurationstub.h`
- `src/stubs/au3cloud/au3cloudstubmodule.cpp`
- `src/stubs/au3cloud/au3cloudstubmodule.h`
- `src/stubs/au3cloud/authorizationstub.cpp`
- `src/stubs/au3cloud/authorizationstub.h`
- `src/stubs/au3cloud/cloudprojectsproviderstub.cpp`
- `src/stubs/au3cloud/cloudprojectsproviderstub.h`
- `src/stubs/audio_unit/audiouniteffectsstubmodule.cpp`
- `src/stubs/audio_unit/audiouniteffectsstubmodule.h`
- `src/stubs/audio_unit/qml/Audacity/AudioUnit/AudioUnitViewer.qml`
- `src/stubs/effects_extensions/extensioneffectsstubmodule.cpp`
- `src/stubs/effects_extensions/extensioneffectsstubmodule.h`
- `src/stubs/extensions/audacityextensionsstubmodule.cpp`
- `src/stubs/extensions/audacityextensionsstubmodule.h`
- `src/stubs/lv2/lv2effectsstubmodule.cpp`
- `src/stubs/lv2/lv2effectsstubmodule.h`
- `src/stubs/lv2/qml/Audacity/Lv2/Lv2ViewerStub.qml`
- `src/stubs/musehub/musehubstubmodule.cpp`
- `src/stubs/musehub/musehubstubmodule.h`
- `src/stubs/usageinfo/usageinfostub.cpp`
- `src/stubs/usageinfo/usageinfostub.h`
- `src/stubs/usageinfo/usageinfostubmodule.cpp`
- `src/stubs/usageinfo/usageinfostubmodule.h`
- `src/stubs/vst/qml/Audacity/Vst/VstViewer.qml`
- `src/stubs/vst/vsteffectsstubmodule.cpp`
- `src/stubs/vst/vsteffectsstubmodule.h`

</details>

<details><summary><b>src/testing</b> — 1 files</summary>

- `src/testing/testcontext.h`

</details>

<details><summary><b>src/trackedit</b> — 139 files</summary>

- `src/trackedit/api/audiotransform.h`
- `src/trackedit/api/internal/projecteditstate.h`
- `src/trackedit/api/projectapi.cpp`
- `src/trackedit/api/projectapi.h`
- `src/trackedit/api/projectaudio.cpp`
- `src/trackedit/api/projectaudio.h`
- `src/trackedit/api/projectedit.cpp`
- `src/trackedit/api/projectedit.h`
- `src/trackedit/api/projecteditobject.cpp`
- `src/trackedit/api/projecteditobject.h`
- `src/trackedit/api/projectlabels.cpp`
- `src/trackedit/api/projectlabels.h`
- `src/trackedit/dom/clip.cpp`
- `src/trackedit/dom/clip.h`
- `src/trackedit/dom/label.h`
- `src/trackedit/dom/track.h`
- `src/trackedit/dom/wave.cpp`
- `src/trackedit/dom/wave.h`
- `src/trackedit/iclipboarddata.h`
- `src/trackedit/iclipfades.h`
- `src/trackedit/iclipsinteraction.h`
- `src/trackedit/ilabelsinteraction.h`
- `src/trackedit/internal/au3/au3clipsinteraction.cpp`
- `src/trackedit/internal/au3/au3clipsinteraction.h`
- `src/trackedit/internal/au3/au3interactiontypes.h`
- `src/trackedit/internal/au3/au3interactionutils.cpp`
- `src/trackedit/internal/au3/au3interactionutils.h`
- `src/trackedit/internal/au3/au3labelsinteraction.cpp`
- `src/trackedit/internal/au3/au3labelsinteraction.h`
- `src/trackedit/internal/au3/au3projecthistory.cpp`
- `src/trackedit/internal/au3/au3projecthistory.h`
- `src/trackedit/internal/au3/au3selectioncontroller.cpp`
- `src/trackedit/internal/au3/au3selectioncontroller.h`
- `src/trackedit/internal/au3/au3trackdata.cpp`
- `src/trackedit/internal/au3/au3trackdata.h`
- `src/trackedit/internal/au3/au3trackeditclipboard.cpp`
- `src/trackedit/internal/au3/au3trackeditclipboard.h`
- `src/trackedit/internal/au3/au3trackeditproject.cpp`
- `src/trackedit/internal/au3/au3trackeditproject.h`
- `src/trackedit/internal/au3/au3tracksinteraction.cpp`
- `src/trackedit/internal/au3/au3tracksinteraction.h`
- `src/trackedit/internal/changedetection.cpp`
- `src/trackedit/internal/changedetection.h`
- `src/trackedit/internal/clipboarddata.cpp`
- `src/trackedit/internal/clipboarddata.h`
- `src/trackedit/internal/clipfadedrag.cpp`
- `src/trackedit/internal/clipfadedrag.h`
- `src/trackedit/internal/clipfades.cpp`
- `src/trackedit/internal/clipfades.h`
- `src/trackedit/internal/deletebehavioronboardingscenario.cpp`
- `src/trackedit/internal/deletebehavioronboardingscenario.h`
- `src/trackedit/internal/itracknavigationcontroller.h`
- `src/trackedit/internal/iundomanager.h`
- `src/trackedit/internal/selectstep.cpp`
- `src/trackedit/internal/selectstep.h`
- `src/trackedit/internal/selectstephandler.cpp`
- `src/trackedit/internal/selectstephandler.h`
- `src/trackedit/internal/trackeditactionscontroller.cpp`
- `src/trackedit/internal/trackeditactionscontroller.h`
- `src/trackedit/internal/trackeditcommandsregister.cpp`
- `src/trackedit/internal/trackeditcommandsregister.h`
- `src/trackedit/internal/trackeditcommandsstate.cpp`
- `src/trackedit/internal/trackeditcommandsstate.h`
- `src/trackedit/internal/trackeditconfiguration.cpp`
- `src/trackedit/internal/trackeditconfiguration.h`
- `src/trackedit/internal/trackeditinteraction.cpp`
- `src/trackedit/internal/trackeditinteraction.h`
- `src/trackedit/internal/trackeditoperationcontroller.cpp`
- `src/trackedit/internal/trackeditoperationcontroller.h`
- `src/trackedit/internal/tracknavigationcontroller.cpp`
- `src/trackedit/internal/tracknavigationcontroller.h`
- `src/trackedit/internal/trackspectrogramsettingsupdater.cpp`
- `src/trackedit/internal/trackspectrogramsettingsupdater.h`
- `src/trackedit/internal/tracksviewrequestsservice.cpp`
- `src/trackedit/internal/tracksviewrequestsservice.h`
- `src/trackedit/internal/undomanager.cpp`
- `src/trackedit/internal/undomanager.h`
- `src/trackedit/iprojecthistory.h`
- `src/trackedit/iselectioncontroller.h`
- `src/trackedit/itrackdata.h`
- `src/trackedit/itrackeditclipboard.h`
- `src/trackedit/itrackeditconfiguration.h`
- `src/trackedit/itrackeditinteraction.h`
- `src/trackedit/itrackeditproject.h`
- `src/trackedit/itracksinteraction.h`
- `src/trackedit/itracksviewrequestsservice.h`
- `src/trackedit/qml/Audacity/TrackEdit/BehaviorChoice.qml`
- `src/trackedit/qml/Audacity/TrackEdit/ClipImageButton.qml`
- `src/trackedit/qml/Audacity/TrackEdit/CustomRateDialog.qml`
- `src/trackedit/qml/Audacity/TrackEdit/CustomTimeDialog.qml`
- `src/trackedit/qml/Audacity/TrackEdit/DeleteBehaviorOnboardingDialog.qml`
- `src/trackedit/qml/Audacity/TrackEdit/DeleteBehaviorOnboardingFollowupDialog.qml`
- `src/trackedit/qml/Audacity/TrackEdit/DeleteBehaviorPanel.qml`
- `src/trackedit/qml/Audacity/TrackEdit/PasteBehaviorPanel.qml`
- `src/trackedit/qml/Audacity/TrackEdit/SelectStepDialog.qml`
- `src/trackedit/qml/Audacity/TrackEdit/StyledTextLabelWithCustomLinkActivatedSignal.qml`
- `src/trackedit/tests/au3clipsinteraction_tests.cpp`
- `src/trackedit/tests/au3interactiontestbase.h`
- `src/trackedit/tests/au3labelsinteractions_tests.cpp`
- `src/trackedit/tests/au3selectioncontroller_tests.cpp`
- `src/trackedit/tests/au3trackeditclipboard_tests.cpp`
- `src/trackedit/tests/au3tracksinteraction_tests.cpp`
- `src/trackedit/tests/changedetection_tests.cpp`
- `src/trackedit/tests/clipfadedrag_tests.cpp`
- `src/trackedit/tests/clipfades_tests.cpp`
- `src/trackedit/tests/environment.cpp`
- `src/trackedit/tests/mocks/clipboardmock.h`
- `src/trackedit/tests/mocks/clipfadesmock.h`
- `src/trackedit/tests/mocks/clipsinteractionmock.h`
- `src/trackedit/tests/mocks/projecthistorymock.h`
- `src/trackedit/tests/mocks/selectioncontrollermock.h`
- `src/trackedit/tests/mocks/trackeditconfigurationmock.h`
- `src/trackedit/tests/mocks/trackeditinteractionmock.h`
- `src/trackedit/tests/mocks/trackeditprojectmock.h`
- `src/trackedit/tests/mocks/tracknavigationcontrollermock.h`
- `src/trackedit/tests/mocks/tracksinteractionmock.h`
- `src/trackedit/tests/trackeditactionscontroller_tests.cpp`
- `src/trackedit/tests/trackeditcommandsstate_tests.cpp`
- `src/trackedit/tests/trackeditoperationcontroller_tests.cpp`
- `src/trackedit/tests/trackeditutils_tests.cpp`
- `src/trackedit/tests/tracknavigationcontroller_tests.cpp`
- `src/trackedit/tests/tracknavigationmodel_tests.cpp`
- `src/trackedit/timespan.cpp`
- `src/trackedit/timespan.h`
- `src/trackedit/trackeditcommands.h`
- `src/trackedit/trackediterrors.h`
- `src/trackedit/trackeditmodule.cpp`
- `src/trackedit/trackeditmodule.h`
- `src/trackedit/trackedittypes.h`
- `src/trackedit/trackeditutils.cpp`
- `src/trackedit/trackeditutils.h`
- `src/trackedit/view/deletebehaviorpanelmodel.cpp`
- `src/trackedit/view/deletebehaviorpanelmodel.h`
- `src/trackedit/view/pastebehaviorpanelmodel.cpp`
- `src/trackedit/view/pastebehaviorpanelmodel.h`
- `src/trackedit/view/selectstepparamsmodel.cpp`
- `src/trackedit/view/selectstepparamsmodel.h`
- `src/trackedit/view/tracknavigationmodel.cpp`
- `src/trackedit/view/tracknavigationmodel.h`

</details>

<details><summary><b>src/uicomponents</b> — 49 files</summary>

- `src/uicomponents/qml/Audacity/UiComponents/beatsformatter.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/beatsformatter.h`
- `src/uicomponents/qml/Audacity/UiComponents/bpmmodel.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/bpmmodel.h`
- `src/uicomponents/qml/Audacity/UiComponents/components/ArrowButton.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/ArrowMenuButton.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/BaseSection.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/BPM.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/Callout.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/DropdownWithTitle.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/Frequency.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/GridPlot.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/IndeterminateProgressBar.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/internal/CornerHandle.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/internal/DualFocusBorder.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/internal/EdgeHandle.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/internal/NumericField.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/internal/NumericView.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/internal/PlaybackSpeedPopup.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/internal/TimeSignaturePopup.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/MarqueeSelection.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/PlaybackSpeed.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/RadioOptionsGroup.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/StepIndicator.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/Timecode.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/TimecodeStartEnd.qml`
- `src/uicomponents/qml/Audacity/UiComponents/components/TimeSignature.qml`
- `src/uicomponents/qml/Audacity/UiComponents/fieldsinteractioncontroller.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/fieldsinteractioncontroller.h`
- `src/uicomponents/qml/Audacity/UiComponents/frequencymodel.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/frequencymodel.h`
- `src/uicomponents/qml/Audacity/UiComponents/numericformatter.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/numericformatter.h`
- `src/uicomponents/qml/Audacity/UiComponents/numericviewmodel.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/numericviewmodel.h`
- `src/uicomponents/qml/Audacity/UiComponents/playbackspeedmodel.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/playbackspeedmodel.h`
- `src/uicomponents/qml/Audacity/UiComponents/tablesortfilterproxymodel.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/tablesortfilterproxymodel.h`
- `src/uicomponents/qml/Audacity/UiComponents/timecodeformatter.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/timecodeformatter.h`
- `src/uicomponents/qml/Audacity/UiComponents/timecodemodel.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/timecodemodel.h`
- `src/uicomponents/qml/Audacity/UiComponents/timecodemodeselector.cpp`
- `src/uicomponents/qml/Audacity/UiComponents/timecodemodeselector.h`
- `src/uicomponents/tests/timecodemodel_tests.cpp`
- `src/uicomponents/types/numerictypes.h`
- `src/uicomponents/uicomponentsmodule.cpp`
- `src/uicomponents/uicomponentsmodule.h`

</details>

<details><summary><b>src/usageinfo</b> — 5 files</summary>

- `src/usageinfo/internal/usageinfoservice.cpp`
- `src/usageinfo/internal/usageinfoservice.h`
- `src/usageinfo/iusageinfo.h`
- `src/usageinfo/usageinfomodule.cpp`
- `src/usageinfo/usageinfomodule.h`

</details>


#### B.5 `share/nyquist-plug-ins/` and runtime-adjacent scripts

### share/nyquist-plug-ins (grouped)

28 source files (`.cpp/.h/.qml/.ny`) under `share/nyquist-plug-ins/`.

<details><summary><b>share/nyquist-plug-ins/(root)</b> — 28 files</summary>

- `share/nyquist-plug-ins/adjustable-fade.ny`
- `share/nyquist-plug-ins/beat.ny`
- `share/nyquist-plug-ins/clipfix.ny`
- `share/nyquist-plug-ins/crossfadeclips.ny`
- `share/nyquist-plug-ins/crossfadetracks.ny`
- `share/nyquist-plug-ins/delay.ny`
- `share/nyquist-plug-ins/equalabel.ny`
- `share/nyquist-plug-ins/highpass.ny`
- `share/nyquist-plug-ins/label-sounds.ny`
- `share/nyquist-plug-ins/legacy-limiter.ny`
- `share/nyquist-plug-ins/lowpass.ny`
- `share/nyquist-plug-ins/noisegate.ny`
- `share/nyquist-plug-ins/notch.ny`
- `share/nyquist-plug-ins/nyquist-plug-in-installer.ny`
- `share/nyquist-plug-ins/pluck.ny`
- `share/nyquist-plug-ins/rhythmtrack.ny`
- `share/nyquist-plug-ins/rissetdrum.ny`
- `share/nyquist-plug-ins/rms.ny`
- `share/nyquist-plug-ins/sample-data-export.ny`
- `share/nyquist-plug-ins/sample-data-import.ny`
- `share/nyquist-plug-ins/ShelfFilter.ny`
- `share/nyquist-plug-ins/spectral-delete.ny`
- `share/nyquist-plug-ins/SpectralEditMulti.ny`
- `share/nyquist-plug-ins/SpectralEditParametricEQ.ny`
- `share/nyquist-plug-ins/SpectralEditShelves.ny`
- `share/nyquist-plug-ins/StudioFadeOut.ny`
- `share/nyquist-plug-ins/tremolo.ny`
- `share/nyquist-plug-ins/vocoder.ny`

</details>

