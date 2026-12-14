# Octavius Audio Lab — SoundCraft Deep Audit (file-by-file, line-referenced)

Source: `Assests/soundcraft-main/soundcraft-main/` (SoundCraft workspace, version 0.21.0 — `Cargo.toml:7`; repository `https://github.com/storytold/soundcraft` — `Cargo.toml:11`). Same parameters as `AUDACITY_DEEP_AUDIT.md`, adapted to Rust. Machine-readable evidence: `docs/audit-data/soundcraft_file_inventory.csv` (one row per file in the tree). Requirement mapping (which SoundCraft file feeds which Octavius feature): `SOUNDCRAFT_REQUIREMENTS.md`.

## 0. Method and strict rules

1. Every file in the tree was visited (no sampling). For every `.rs` file: line count, `pub` items with line numbers, `impl` blocks, parameter-helper calls (`lin/log/toggle/choice("id", …)`) with line numbers, `PluginInfo` ids, engine `cmd!("…")` ids, `use` statements, `#[test]` counts, `unsafe` occurrences, TODO/panic markers — all extracted by script.
2. Claims are tied to `path:line`. Interpretation lives in `SOUNDCRAFT_REQUIREMENTS.md`; this document is the evidence layer.
3. Honest limit: ^~156958 Rust lines were machine-extracted exhaustively, not hand-read line by line. External crates (`craft-*` from storytold/craft-libs, pinned at rev `33da5638…` per `Cargo.toml:14` ff.) are NOT present in this tree; cargo-checkout presence on this machine: False (searched `C:\Users\jishu\.cargo\git\checkouts`). Anything implemented there (audio decode/encode/peaks, session format) is marked UNVERIFIED-SOURCE-ABSENT wherever it appears below.

## 1. Totals (computed over the whole tree)

- Rust files: **473**; Rust lines: **156958**; `pub` items extracted: **1816**; parameter-helper calls: **222**; engine `cmd!` ids: **243**; `PluginInfo` entries found in dsp plugins: **31**.

| Crate/area | .rs files | Lines | pub items | param calls | #[test] | unsafe |
|---|---|---|---|---|---|---|
| `apps/soundcraft` | 17 | 3573 | 53 | 0 | 86 | 0 |
| `apps/soundcraft-cli` | 23 | 3395 | 5 | 0 | 97 | 0 |
| `apps/soundcraft-web` | 3 | 391 | 2 | 0 | 0 | 0 |
| `crates/au-host` | 6 | 2126 | 67 | 0 | 14 | 66 |
| `crates/automation` | 9 | 2710 | 58 | 0 | 55 | 0 |
| `crates/clap-host` | 20 | 5863 | 132 | 0 | 40 | 303 |
| `crates/dsp` | 34 | 11493 | 230 | 222 | 146 | 0 |
| `crates/engine` | 94 | 36331 | 349 | 0 | 720 | 1 |
| `crates/interchange` | 2 | 1432 | 23 | 0 | 12 | 0 |
| `crates/midi` | 6 | 721 | 19 | 0 | 13 | 0 |
| `crates/mix` | 26 | 10794 | 109 | 0 | 187 | 0 |
| `crates/model` | 2 | 85 | 5 | 0 | 1 | 0 |
| `crates/playback` | 8 | 7265 | 105 | 0 | 138 | 1 |
| `crates/time` | 4 | 116 | 0 | 0 | 6 | 0 |
| `crates/ui-egui` | 185 | 60777 | 449 | 0 | 881 | 0 |
| `crates/video` | 6 | 1417 | 38 | 0 | 21 | 0 |
| `crates/vst3-host` | 25 | 7868 | 165 | 0 | 62 | 440 |
| `xtask` | 3 | 601 | 7 | 0 | 11 | 0 |

### 1.1 Largest Rust files

| File | Lines |
|---|---|
| `crates/ui-egui/src/edit_window/tests.rs` | 3255 |
| `crates/playback/src/tests.rs` | 2580 |
| `crates/mix/src/tests.rs` | 2547 |
| `crates/ui-egui/locales/pt-BR/mod.rs` | 2421 |
| `crates/ui-egui/locales/es/mod.rs` | 2352 |
| `crates/ui-egui/src/tests.rs` | 1816 |
| `crates/ui-egui/src/dialogs.rs` | 1785 |
| `crates/engine/src/io.rs` | 1740 |
| `crates/ui-egui/src/preferences.rs` | 1703 |
| `crates/mix/src/stream.rs` | 1603 |
| `crates/ui-egui/locales/fr/mod.rs` | 1462 |
| `crates/ui-egui/locales/zh-Hans/mod.rs` | 1456 |
| `crates/engine/src/cmd/track.rs` | 1384 |
| `crates/ui-egui/src/menus.rs` | 1379 |
| `crates/engine/src/cmd/edit.rs` | 1358 |
| `crates/ui-egui/src/widgets.rs` | 1323 |
| `crates/playback/src/callback.rs` | 1313 |
| `crates/engine/tests/aaf_import.rs` | 1266 |
| `crates/engine/src/file_access.rs` | 1259 |
| `crates/engine/src/cmd/edit_more.rs` | 1240 |
| `crates/engine/src/io/session.rs` | 1212 |
| `crates/playback/src/midi.rs` | 1210 |
| `crates/mix/src/live_midi.rs` | 1151 |
| `crates/interchange/src/aaf.rs` | 1142 |
| `crates/ui-egui/src/panels/windows.rs` | 1086 |

## 2. DSP plugin catalogue (crates/dsp)

Registry source: `crates/dsp/src/plugins.rs:20-52` (REGISTRY) and `instantiate` at `:55-90`. Extracted `PluginInfo` entries:

| id | name | category | INFO static | Defined at |
|---|---|---|---|---|
| `auto_pan` | Auto Pan | Modulation | `AUTOPAN_INFO` | `crates/dsp/src/plugins/auto_pan.rs:40` |
| `channel_strip` | Channel Strip | Dynamics | `STRIP_INFO` | `crates/dsp/src/plugins/strip.rs:34` |
| `chorus` | Chorus | Modulation | `CHORUS_INFO` | `crates/dsp/src/plugins/modulation.rs:160` |
| `compressor` | Compressor/Limiter | Dynamics | `COMP_INFO` | `crates/dsp/src/plugins/dynamics.rs:48` |
| `dc_offset_removal` | DC Offset Removal | Other | `DC_INFO` | `crates/dsp/src/plugins/utility.rs:296` |
| `de_esser` | De-Esser | Dynamics | `DEESS_INFO` | `crates/dsp/src/plugins/dynamics.rs:342` |
| `dither` | Dither | Dither | `DITHER_INFO` | `crates/dsp/src/plugins/utility.rs:448` |
| `drum_synth` | Drum Synth | Instrument | `DRUM_INFO` | `crates/dsp/src/plugins/drums.rs:28` |
| `eq_1band` | EQ 1-Band | Eq | `EQ1_INFO` | `crates/dsp/src/plugins/eq.rs:56` |
| `eq_7band` | EQ 7-Band | Eq | `EQ7_INFO` | `crates/dsp/src/plugins/eq.rs:36` |
| `expander_gate` | Expander/Gate | Dynamics | `GATE_INFO` | `crates/dsp/src/plugins/dynamics.rs:212` |
| `flanger` | Flanger | Modulation | `FLANGER_INFO` | `crates/dsp/src/plugins/modulation.rs:178` |
| `freq_shifter` | Frequency Shifter | Modulation | `FREQ_SHIFTER_INFO` | `crates/dsp/src/plugins/freq_shifter.rs:40` |
| `gain` | Gain | Other | `GAIN_INFO` | `crates/dsp/src/plugins/utility.rs:146` |
| `invert` | Invert | Other | `INVERT_INFO` | `crates/dsp/src/plugins/utility.rs:257` |
| `lofi` | Bit Crusher | Harmonic | `LOFI_INFO` | `crates/dsp/src/plugins/harmonic.rs:135` |
| `maximizer` | Maximizer | Dynamics | `MAX_INFO` | `crates/dsp/src/plugins/dynamics.rs:485` |
| `mod_delay` | Mod Delay | Delay | `DELAY_INFO` | `crates/dsp/src/plugins/modulation.rs:28` |
| `phaser` | Phaser | Modulation | `PHASER_INFO` | `crates/dsp/src/plugins/modulation.rs:346` |
| `pitch_shifter` | Pitch Shifter | PitchShift | `PITCH_INFO` | `crates/dsp/src/plugins/pitch.rs:16` |
| `plate_reverb` | Plate Reverb | Reverb | `PLATE_INFO` | `crates/dsp/src/plugins/reverb.rs:60` |
| `rectifier` | Rectifier | Harmonic | `RECT_INFO` | `crates/dsp/src/plugins/harmonic.rs:238` |
| `ring_mod` | Ring Modulator | Modulation | `RING_INFO` | `crates/dsp/src/plugins/modulation.rs:485` |
| `room_reverb` | Room Reverb | Reverb | `ROOM_INFO` | `crates/dsp/src/plugins/reverb.rs:50` |
| `sampler` | Sampler | Instrument | `SAMPLER_INFO` | `crates/dsp/src/plugins/sampler.rs:61` |
| `saturator` | Saturator | Harmonic | `SAT_INFO` | `crates/dsp/src/plugins/harmonic.rs:17` |
| `signal_generator` | Signal Generator | Other | `GEN_INFO` | `crates/dsp/src/plugins/utility.rs:363` |
| `subharmonic` | Subharmonic | Harmonic | `SUB_INFO` | `crates/dsp/src/plugins/harmonic.rs:352` |
| `subtractive_synth` | Subtractive Synth | Instrument | `SYNTH_INFO` | `crates/dsp/src/plugins/synth.rs:110` |
| `time_shift` | Time Shift | Other | `SHIFT_INFO` | `crates/dsp/src/plugins/utility.rs:46` |
| `trim` | Trim | Other | `TRIM_INFO` | `crates/dsp/src/plugins/utility.rs:202` |

### 2.1 Per-plugin-file parameters (every lin/log/toggle/choice call, with line)

#### `crates/dsp/src/plugins/auto_pan.rs` (385 lines)
- pub items: `static AUTOPAN_INFO`@39; `struct AutoPan`@126; `fn new`@161
- `crates/dsp/src/plugins/auto_pan.rs:24` lin("output", "Output", -24.0, 12.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/auto_pan.rs:25` lin("width", "Width", 0.0, 100.0, 100.0, Unit::Percent)
- `crates/dsp/src/plugins/auto_pan.rs:26` lin("manual", "Manual", -100.0, 100.0, 0.0, Unit::Percent)
- `crates/dsp/src/plugins/auto_pan.rs:27` choice("source", "Source", SOURCE_CHOICES, 0)
- `crates/dsp/src/plugins/auto_pan.rs:28` choice("path", "Path", PATH_CHOICES, 0)
- `crates/dsp/src/plugins/auto_pan.rs:29` log("rate", "Rate (BPM)", 1.0, 960.0, 120.0, Unit::None)
- `crates/dsp/src/plugins/auto_pan.rs:30` choice("waveform", "Waveform", WAVEFORM_CHOICES, 0)
- `crates/dsp/src/plugins/auto_pan.rs:31` choice("trigger", "Trigger", TRIGGER_CHOICES, 0)
- `crates/dsp/src/plugins/auto_pan.rs:32` toggle("retrigger", "Manual Trigger", false)
- `crates/dsp/src/plugins/auto_pan.rs:33` toggle("link_tempo", "Link to Tempo", false)
- `crates/dsp/src/plugins/auto_pan.rs:34` choice("duration", "Duration", DURATION_CHOICES, 4)
- `crates/dsp/src/plugins/auto_pan.rs:35` lin("threshold", "Threshold", -60.0, -1.0, -30.0, Unit::Db)
- `crates/dsp/src/plugins/auto_pan.rs:36` log("attack", "Attack", 0.1, 100.0, 5.0, Unit::Ms)
- `crates/dsp/src/plugins/auto_pan.rs:37` log("release", "Release", 5.0, 2000.0, 150.0, Unit::Ms)

#### `crates/dsp/src/plugins/drums.rs` (405 lines)
- pub items: `static DRUM_INFO`@27; `struct DrumSynth`@121; `fn new`@198
- `crates/dsp/src/plugins/drums.rs:15` lin("level", "Level", -48.0, 6.0, -6.0, Unit::Db)
- `crates/dsp/src/plugins/drums.rs:16` lin("kick_tune", "Kick Tune", -12.0, 12.0, 0.0, Unit::Semitones)
- `crates/dsp/src/plugins/drums.rs:17` log("kick_decay", "Kick Decay", 50.0, 2000.0, 450.0, Unit::Ms)
- `crates/dsp/src/plugins/drums.rs:18` lin("snare_tune", "Snare Tune", -12.0, 12.0, 0.0, Unit::Semitones)
- `crates/dsp/src/plugins/drums.rs:19` lin("snare_snappy", "Snare Snappy", 0.0, 100.0, 60.0, Unit::Percent)
- `crates/dsp/src/plugins/drums.rs:20` log("snare_decay", "Snare Decay", 50.0, 1000.0, 220.0, Unit::Ms)
- `crates/dsp/src/plugins/drums.rs:21` log("hat_decay", "Closed Hat Decay", 20.0, 500.0, 80.0, Unit::Ms)
- `crates/dsp/src/plugins/drums.rs:22` log("open_hat_decay", "Open Hat Decay", 100.0, 3000.0, 600.0, Unit::Ms)
- `crates/dsp/src/plugins/drums.rs:23` lin("tom_tune", "Tom Tune", -12.0, 12.0, 0.0, Unit::Semitones)
- `crates/dsp/src/plugins/drums.rs:24` log("tom_decay", "Tom Decay", 50.0, 2000.0, 500.0, Unit::Ms)
- `crates/dsp/src/plugins/drums.rs:25` log("cymbal_decay", "Cymbal Decay", 200.0, 6000.0, 2000.0, Unit::Ms)

#### `crates/dsp/src/plugins/dynamics.rs` (714 lines)
- pub items: `static COMP_INFO`@47; `struct Compressor`@59; `fn new`@80; `static GATE_INFO`@211; `struct ExpanderGate`@223; `fn new`@244; `static DEESS_INFO`@341; `struct DeEsser`@355; `fn new`@374; `static MAX_INFO`@484; `struct Maximizer`@500; `fn new`@526
- `crates/dsp/src/plugins/dynamics.rs:35` lin("threshold", "Threshold", -60.0, 0.0, -20.0, Unit::Db)
- `crates/dsp/src/plugins/dynamics.rs:36` log("ratio", "Ratio", 1.0, 100.0, 4.0, Unit::Ratio)
- `crates/dsp/src/plugins/dynamics.rs:37` log("attack", "Attack", 0.01, 300.0, 10.0, Unit::Ms)
- `crates/dsp/src/plugins/dynamics.rs:38` log("release", "Release", 5.0, 3000.0, 100.0, Unit::Ms)
- `crates/dsp/src/plugins/dynamics.rs:39` lin("knee", "Knee", 0.0, 24.0, 6.0, Unit::Db)
- `crates/dsp/src/plugins/dynamics.rs:40` lin("makeup", "Makeup", 0.0, 40.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/dynamics.rs:41` toggle("sc_hpf_on", "SC HPF", false)
- `crates/dsp/src/plugins/dynamics.rs:42` log("sc_hpf_freq", "SC HPF Freq", 20.0, 500.0, 100.0, Unit::Hz)
- `crates/dsp/src/plugins/dynamics.rs:43` toggle("limiter", "Limit", false)
- `crates/dsp/src/plugins/dynamics.rs:44` lin("lookahead", "Lookahead", 0.0, 10.0, 0.0, Unit::Ms)
- `crates/dsp/src/plugins/dynamics.rs:45` lin("mix", "Mix", 0.0, 100.0, 100.0, Unit::Percent)
- `crates/dsp/src/plugins/dynamics.rs:204` lin("threshold", "Threshold", -80.0, 0.0, -40.0, Unit::Db)
- `crates/dsp/src/plugins/dynamics.rs:205` log("ratio", "Ratio", 1.0, 100.0, 100.0, Unit::Ratio)
- `crates/dsp/src/plugins/dynamics.rs:206` lin("range", "Range", 0.0, 80.0, 80.0, Unit::Db)
- `crates/dsp/src/plugins/dynamics.rs:207` log("attack", "Attack", 0.01, 100.0, 0.5, Unit::Ms)
- `crates/dsp/src/plugins/dynamics.rs:208` lin("hold", "Hold", 0.0, 2000.0, 50.0, Unit::Ms)
- `crates/dsp/src/plugins/dynamics.rs:209` log("release", "Release", 1.0, 4000.0, 100.0, Unit::Ms)
- `crates/dsp/src/plugins/dynamics.rs:336` log("freq", "Freq", 2000.0, 16000.0, 6000.0, Unit::Hz)
- `crates/dsp/src/plugins/dynamics.rs:337` lin("range", "Range", 0.0, 40.0, 10.0, Unit::Db)
- `crates/dsp/src/plugins/dynamics.rs:338` lin("threshold", "Threshold", -60.0, 0.0, -30.0, Unit::Db)
- `crates/dsp/src/plugins/dynamics.rs:339` toggle("listen", "Listen", false)
- `crates/dsp/src/plugins/dynamics.rs:480` lin("threshold", "Threshold", -30.0, 0.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/dynamics.rs:481` lin("ceiling", "Ceiling", -30.0, 0.0, -0.3, Unit::Db)
- `crates/dsp/src/plugins/dynamics.rs:482` log("release", "Release", 1.0, 1000.0, 50.0, Unit::Ms)

#### `crates/dsp/src/plugins/eq.rs` (319 lines)
- pub items: `static EQ7_INFO`@35; `static EQ1_INFO`@55; `struct Eq`@129; `type Eq7`@143; `type Eq1`@145; `fn new`@148; `fn new`@160; `fn response_db`@216; `fn eq7_response`@312; `fn eq1_response`@317
- `crates/dsp/src/plugins/eq.rs:11` lin("input_gain", "Input", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/eq.rs:12` toggle("hpf_on", "HPF", false)
- `crates/dsp/src/plugins/eq.rs:13` log("hpf_freq", "HPF Freq", 10.0, 2000.0, 80.0, Unit::Hz)
- `crates/dsp/src/plugins/eq.rs:14` choice("hpf_slope", "HPF Slope", SLOPES, 1)
- `crates/dsp/src/plugins/eq.rs:15` log("low_shelf_freq", "LF Freq", 20.0, 1000.0, 100.0, Unit::Hz)
- `crates/dsp/src/plugins/eq.rs:16` lin("low_shelf_gain", "LF Gain", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/eq.rs:17` log("low_shelf_q", "LF Q", 0.3, 2.0, 0.707, Unit::None)
- `crates/dsp/src/plugins/eq.rs:18` log("low_mid_freq", "LMF Freq", 20.0, 2000.0, 250.0, Unit::Hz)
- `crates/dsp/src/plugins/eq.rs:19` lin("low_mid_gain", "LMF Gain", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/eq.rs:20` log("low_mid_q", "LMF Q", 0.1, 10.0, 1.0, Unit::None)
- `crates/dsp/src/plugins/eq.rs:21` log("mid_freq", "MF Freq", 100.0, 8000.0, 1000.0, Unit::Hz)
- `crates/dsp/src/plugins/eq.rs:22` lin("mid_gain", "MF Gain", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/eq.rs:23` log("mid_q", "MF Q", 0.1, 10.0, 1.0, Unit::None)
- `crates/dsp/src/plugins/eq.rs:24` log("high_mid_freq", "HMF Freq", 500.0, 20000.0, 4000.0, Unit::Hz)
- `crates/dsp/src/plugins/eq.rs:25` lin("high_mid_gain", "HMF Gain", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/eq.rs:26` log("high_mid_q", "HMF Q", 0.1, 10.0, 1.0, Unit::None)
- `crates/dsp/src/plugins/eq.rs:27` log("high_shelf_freq", "HF Freq", 1000.0, 20000.0, 8000.0, Unit::Hz)
- `crates/dsp/src/plugins/eq.rs:28` lin("high_shelf_gain", "HF Gain", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/eq.rs:29` log("high_shelf_q", "HF Q", 0.3, 2.0, 0.707, Unit::None)
- `crates/dsp/src/plugins/eq.rs:30` toggle("lpf_on", "LPF", false)
- `crates/dsp/src/plugins/eq.rs:31` log("lpf_freq", "LPF Freq", 1000.0, 20000.0, 18000.0, Unit::Hz)
- `crates/dsp/src/plugins/eq.rs:32` choice("lpf_slope", "LPF Slope", SLOPES, 1)
- `crates/dsp/src/plugins/eq.rs:33` lin("output_gain", "Output", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/eq.rs:49` choice("type", "Type", EQ1_TYPES, 0)
- `crates/dsp/src/plugins/eq.rs:50` log("freq", "Freq", 20.0, 20000.0, 1000.0, Unit::Hz)
- `crates/dsp/src/plugins/eq.rs:51` lin("gain", "Gain", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/eq.rs:52` log("q", "Q", 0.1, 10.0, 1.0, Unit::None)
- `crates/dsp/src/plugins/eq.rs:53` lin("output_gain", "Output", -24.0, 24.0, 0.0, Unit::Db)

#### `crates/dsp/src/plugins/freq_shifter.rs` (468 lines)
- pub items: `static FREQ_SHIFTER_INFO`@39; `struct FreqShifter`@212; `fn new`@237
- `crates/dsp/src/plugins/freq_shifter.rs:34` log("frequency", "Frequency", 0.01, 5000.0, 100.0, Unit::Hz)
- `crates/dsp/src/plugins/freq_shifter.rs:35` choice("mode", "Mode", MODE_CHOICES, 0)
- `crates/dsp/src/plugins/freq_shifter.rs:36` lin("feedback", "Feedback", 0.0, MAX_FEEDBACK, 0.0, Unit::Percent)
- `crates/dsp/src/plugins/freq_shifter.rs:37` lin("mix", "Mix", 0.0, 100.0, 100.0, Unit::Percent)

#### `crates/dsp/src/plugins/harmonic.rs` (597 lines)
- pub items: `static SAT_INFO`@16; `struct Saturator`@29; `fn new`@48; `static LOFI_INFO`@134; `struct LoFi`@146; `fn new`@163; `static RECT_INFO`@237; `struct Rectifier`@249; `fn new`@264; `static SUB_INFO`@351; `struct SubHarmonic`@442; `fn new`@462
- `crates/dsp/src/plugins/harmonic.rs:10` lin("drive", "Drive", 0.0, 36.0, 6.0, Unit::Db)
- `crates/dsp/src/plugins/harmonic.rs:11` lin("bias", "Asymmetry", 0.0, 100.0, 0.0, Unit::Percent)
- `crates/dsp/src/plugins/harmonic.rs:12` log("tone", "Tone", 1000.0, 20000.0, 20000.0, Unit::Hz)
- `crates/dsp/src/plugins/harmonic.rs:13` lin("mix", "Mix", 0.0, 100.0, 100.0, Unit::Percent)
- `crates/dsp/src/plugins/harmonic.rs:14` lin("output", "Output", -24.0, 12.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/harmonic.rs:129` lin("bits", "Bit Depth", 1.0, 24.0, 8.0, Unit::None)
- `crates/dsp/src/plugins/harmonic.rs:130` log("sample_rate", "Sample Rate", 500.0, 48000.0, 11025.0, Unit::Hz)
- `crates/dsp/src/plugins/harmonic.rs:131` lin("noise", "Noise", 0.0, 100.0, 0.0, Unit::Percent)
- `crates/dsp/src/plugins/harmonic.rs:132` lin("mix", "Mix", 0.0, 100.0, 100.0, Unit::Percent)
- `crates/dsp/src/plugins/harmonic.rs:233` choice("mode", "Mode", &["Half Wave", "Full Wave"], 1)
- `crates/dsp/src/plugins/harmonic.rs:234` lin("mix", "Mix", 0.0, 100.0, 100.0, Unit::Percent)
- `crates/dsp/src/plugins/harmonic.rs:235` lin("output", "Output", -24.0, 12.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/harmonic.rs:333` lin("input", "Input", -18.0, 18.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/harmonic.rs:334` choice("range", "Range", SUB_RANGES, 2)
- `crates/dsp/src/plugins/harmonic.rs:335` lin("lower_gain", "Lower Gain", SUB_OFF_DB, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/harmonic.rs:336` lin("upper_gain", "Upper Gain", SUB_OFF_DB, 24.0, -6.0, Unit::Db)
- `crates/dsp/src/plugins/harmonic.rs:337` lin("direct_gain", "Direct Gain", SUB_OFF_DB, 24.0, SUB_OFF_DB, Unit::Db)
- `crates/dsp/src/plugins/harmonic.rs:338` toggle("lower_solo", "Lower Solo", false)
- `crates/dsp/src/plugins/harmonic.rs:339` toggle("upper_solo", "Upper Solo", false)
- `crates/dsp/src/plugins/harmonic.rs:340` toggle("direct_solo", "Direct Solo", false)
- `crates/dsp/src/plugins/harmonic.rs:341` lin("drive", "Drive", -18.0, 18.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/harmonic.rs:342` choice("character", "Character", SUB_CHARACTERS, 0)
- `crates/dsp/src/plugins/harmonic.rs:343` log("hp_freq", "HP Freq", 5.0, 1000.0, 20.0, Unit::Hz)
- `crates/dsp/src/plugins/harmonic.rs:344` log("hp_q", "HP Q", 0.1, 5.0, 0.707, Unit::None)
- `crates/dsp/src/plugins/harmonic.rs:345` log("lp_freq", "LP Freq", 5.0, 1000.0, 200.0, Unit::Hz)
- `crates/dsp/src/plugins/harmonic.rs:346` log("lp_q", "LP Q", 0.1, 5.0, 0.707, Unit::None)
- `crates/dsp/src/plugins/harmonic.rs:347` lin("mix", "Mix", 0.0, 100.0, 50.0, Unit::Percent)
- `crates/dsp/src/plugins/harmonic.rs:348` toggle("wet_solo", "Wet Solo", false)
- `crates/dsp/src/plugins/harmonic.rs:349` lin("output", "Output", -18.0, 18.0, 0.0, Unit::Db)

#### `crates/dsp/src/plugins/modulation.rs` (679 lines)
- pub items: `static DELAY_INFO`@27; `struct ModDelay`@39; `fn new`@59; `static CHORUS_INFO`@159; `static FLANGER_INFO`@177; `struct ModFx`@195; `fn chorus`@209; `fn flanger`@212; `static PHASER_INFO`@345; `struct Phaser`@357; `fn new`@377; `static RING_INFO`@484; `struct RingMod`@506; `fn new`@532
- `crates/dsp/src/plugins/modulation.rs:20` log("time", "Time", 1.0, MAX_DELAY_MS, 250.0, Unit::Ms)
- `crates/dsp/src/plugins/modulation.rs:21` lin("feedback", "Feedback", -99.0, 99.0, 30.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:22` lin("mix", "Mix", 0.0, 100.0, 30.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:23` log("mod_rate", "Mod Rate", 0.01, 10.0, 0.5, Unit::Hz)
- `crates/dsp/src/plugins/modulation.rs:24` lin("mod_depth", "Mod Depth", 0.0, 100.0, 0.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:25` log("lpf", "LPF", 500.0, 20000.0, 12000.0, Unit::Hz)
- `crates/dsp/src/plugins/modulation.rs:152` log("rate", "Rate", 0.05, 5.0, 0.8, Unit::Hz)
- `crates/dsp/src/plugins/modulation.rs:153` lin("depth", "Depth", 0.0, 100.0, 50.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:154` lin("delay", "Delay", 5.0, 30.0, 12.0, Unit::Ms)
- `crates/dsp/src/plugins/modulation.rs:155` lin("feedback", "Feedback", 0.0, 90.0, 0.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:156` lin("mix", "Mix", 0.0, 100.0, 50.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:157` lin("spread", "Spread", 0.0, 100.0, 100.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:171` log("rate", "Rate", 0.02, 5.0, 0.25, Unit::Hz)
- `crates/dsp/src/plugins/modulation.rs:172` lin("depth", "Depth", 0.0, 100.0, 70.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:173` lin("delay", "Delay", 0.1, 10.0, 2.0, Unit::Ms)
- `crates/dsp/src/plugins/modulation.rs:174` lin("feedback", "Feedback", -95.0, 95.0, 50.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:175` lin("mix", "Mix", 0.0, 100.0, 50.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:338` log("rate", "Rate", 0.02, 5.0, 0.5, Unit::Hz)
- `crates/dsp/src/plugins/modulation.rs:339` lin("depth", "Depth", 0.0, 100.0, 70.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:340` choice("stages", "Stages", STAGE_CHOICES, 2)
- `crates/dsp/src/plugins/modulation.rs:341` lin("feedback", "Feedback", -95.0, 95.0, 40.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:342` log("center", "Center", 100.0, 4000.0, 800.0, Unit::Hz)
- `crates/dsp/src/plugins/modulation.rs:343` lin("mix", "Mix", 0.0, 100.0, 50.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:476` choice("effect", "Effect", RING_EFFECTS, 0)
- `crates/dsp/src/plugins/modulation.rs:477` log("frequency", "Frequency", RING_MIN_HZ, 5000.0, 440.0, Unit::Hz)
- `crates/dsp/src/plugins/modulation.rs:478` lin("resonance", "Resonance", 0.0, 95.0, 50.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:479` choice("mod_source", "Mod Source", RING_SOURCES, 0)
- `crates/dsp/src/plugins/modulation.rs:480` log("mod_rate", "Mod Rate", 0.05, 20.0, 1.0, Unit::Hz)
- `crates/dsp/src/plugins/modulation.rs:481` lin("mod_depth", "Mod Depth", 0.0, 100.0, 0.0, Unit::Percent)
- `crates/dsp/src/plugins/modulation.rs:482` lin("mix", "Mix", 0.0, 100.0, 100.0, Unit::Percent)

#### `crates/dsp/src/plugins/pitch.rs` (120 lines)
- pub items: `static PITCH_INFO`@15; `struct PitchShifter`@25; `fn new`@43
- `crates/dsp/src/plugins/pitch.rs:11` lin("semitones", "Semitones", -24.0, 24.0, 0.0, Unit::Semitones)
- `crates/dsp/src/plugins/pitch.rs:12` lin("cents", "Fine", -100.0, 100.0, 0.0, Unit::Cents)
- `crates/dsp/src/plugins/pitch.rs:13` lin("mix", "Mix", 0.0, 100.0, 100.0, Unit::Percent)

#### `crates/dsp/src/plugins/reverb.rs` (354 lines)
- pub items: `static ROOM_INFO`@49; `static PLATE_INFO`@59; `struct Reverb`@118; `fn room`@139; `fn plate`@142
- `crates/dsp/src/plugins/reverb.rs:35` lin("mix", "Mix", 0.0, 100.0, $mix, Unit::Percent)
- `crates/dsp/src/plugins/reverb.rs:36` lin("pre_delay", "Pre-Delay", 0.0, MAX_PREDELAY_MS, $pre, Unit::Ms)
- `crates/dsp/src/plugins/reverb.rs:37` log("decay", "Decay", 0.1, 20.0, $decay, Unit::Seconds)
- `crates/dsp/src/plugins/reverb.rs:38` lin("size", "Size", 0.0, 100.0, 50.0, Unit::Percent)
- `crates/dsp/src/plugins/reverb.rs:39` log("damping", "HF Damping", 1000.0, 20000.0, $damp, Unit::Hz)
- `crates/dsp/src/plugins/reverb.rs:40` lin("diffusion", "Diffusion", 0.0, 100.0, $diff, Unit::Percent)
- `crates/dsp/src/plugins/reverb.rs:41` lin("width", "Width", 0.0, 100.0, 100.0, Unit::Percent)
- `crates/dsp/src/plugins/reverb.rs:42` log("low_cut", "Low Cut", 20.0, 1000.0, 20.0, Unit::Hz)

#### `crates/dsp/src/plugins/sampler.rs` (459 lines)
- pub items: `static SAMPLER_INFO`@60; `struct Sampler`@159; `fn new`@182
- `crates/dsp/src/plugins/sampler.rs:40` lin("root_note", "Root Note", 0.0, 127.0, 60.0, Unit::None)
- `crates/dsp/src/plugins/sampler.rs:41` lin("transpose", "Transpose", -48.0, 48.0, 0.0, Unit::Semitones)
- `crates/dsp/src/plugins/sampler.rs:42` lin("fine_tune", "Fine Tune", -100.0, 100.0, 0.0, Unit::Cents)
- `crates/dsp/src/plugins/sampler.rs:43` toggle("key_track", "Key Tracking", true)
- `crates/dsp/src/plugins/sampler.rs:44` lin("key_low", "Lowest Key", 0.0, 127.0, 0.0, Unit::None)
- `crates/dsp/src/plugins/sampler.rs:45` lin("key_high", "Highest Key", 0.0, 127.0, 127.0, Unit::None)
- `crates/dsp/src/plugins/sampler.rs:46` lin("vel_low", "Lowest Velocity", 1.0, 127.0, 1.0, Unit::None)
- `crates/dsp/src/plugins/sampler.rs:47` lin("vel_high", "Highest Velocity", 1.0, 127.0, 127.0, Unit::None)
- `crates/dsp/src/plugins/sampler.rs:48` lin("velocity", "Velocity Sens", 0.0, 100.0, 70.0, Unit::Percent)
- `crates/dsp/src/plugins/sampler.rs:49` log("attack", "Attack", 0.1, 5000.0, 1.0, Unit::Ms)
- `crates/dsp/src/plugins/sampler.rs:50` log("decay", "Decay", 1.0, 10000.0, 300.0, Unit::Ms)
- `crates/dsp/src/plugins/sampler.rs:51` lin("sustain", "Sustain", 0.0, 100.0, 100.0, Unit::Percent)
- `crates/dsp/src/plugins/sampler.rs:52` log("release", "Release", 1.0, 10000.0, 150.0, Unit::Ms)
- `crates/dsp/src/plugins/sampler.rs:53` choice("play_mode", "Play Mode", PLAY_MODES, 0)
- `crates/dsp/src/plugins/sampler.rs:54` lin("start", "Sample Start", 0.0, 100.0, 0.0, Unit::Percent)
- `crates/dsp/src/plugins/sampler.rs:55` choice("loop_mode", "Loop", LOOP_MODES, 0)
- `crates/dsp/src/plugins/sampler.rs:56` lin("loop_start", "Loop Start", 0.0, 100.0, 0.0, Unit::Percent)
- `crates/dsp/src/plugins/sampler.rs:57` lin("loop_end", "Loop End", 0.0, 100.0, 100.0, Unit::Percent)
- `crates/dsp/src/plugins/sampler.rs:58` lin("level", "Level", -48.0, 12.0, 0.0, Unit::Db)

#### `crates/dsp/src/plugins/sampler/tests.rs` (413 lines)
- pub items: —

#### `crates/dsp/src/plugins/strip.rs` (202 lines)
- pub items: `static STRIP_INFO`@33; `struct ChannelStrip`@73; `fn new`@90
- `crates/dsp/src/plugins/strip.rs:10` lin("input_gain", "Input", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/strip.rs:11` toggle("gate_on", "Gate", false)
- `crates/dsp/src/plugins/strip.rs:12` lin("gate_threshold", "Gate Thresh", -80.0, 0.0, -50.0, Unit::Db)
- `crates/dsp/src/plugins/strip.rs:13` lin("gate_range", "Gate Range", 0.0, 80.0, 40.0, Unit::Db)
- `crates/dsp/src/plugins/strip.rs:14` log("gate_release", "Gate Release", 1.0, 4000.0, 150.0, Unit::Ms)
- `crates/dsp/src/plugins/strip.rs:15` toggle("comp_on", "Comp", false)
- `crates/dsp/src/plugins/strip.rs:16` lin("comp_threshold", "Comp Thresh", -60.0, 0.0, -18.0, Unit::Db)
- `crates/dsp/src/plugins/strip.rs:17` log("comp_ratio", "Comp Ratio", 1.0, 100.0, 3.0, Unit::Ratio)
- `crates/dsp/src/plugins/strip.rs:18` log("comp_attack", "Comp Attack", 0.01, 300.0, 10.0, Unit::Ms)
- `crates/dsp/src/plugins/strip.rs:19` log("comp_release", "Comp Release", 5.0, 3000.0, 120.0, Unit::Ms)
- `crates/dsp/src/plugins/strip.rs:20` lin("comp_makeup", "Comp Makeup", 0.0, 40.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/strip.rs:21` toggle("eq_on", "EQ", true)
- `crates/dsp/src/plugins/strip.rs:22` toggle("hpf_on", "HPF", false)
- `crates/dsp/src/plugins/strip.rs:23` log("hpf_freq", "HPF Freq", 10.0, 2000.0, 80.0, Unit::Hz)
- `crates/dsp/src/plugins/strip.rs:24` lin("low_gain", "Low Gain", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/strip.rs:25` log("low_freq", "Low Freq", 20.0, 1000.0, 100.0, Unit::Hz)
- `crates/dsp/src/plugins/strip.rs:26` lin("mid_gain", "Mid Gain", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/strip.rs:27` log("mid_freq", "Mid Freq", 100.0, 8000.0, 1000.0, Unit::Hz)
- `crates/dsp/src/plugins/strip.rs:28` log("mid_q", "Mid Q", 0.1, 10.0, 1.0, Unit::None)
- `crates/dsp/src/plugins/strip.rs:29` lin("high_gain", "High Gain", -24.0, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/strip.rs:30` log("high_freq", "High Freq", 1000.0, 20000.0, 8000.0, Unit::Hz)
- `crates/dsp/src/plugins/strip.rs:31` lin("output_gain", "Output", -24.0, 24.0, 0.0, Unit::Db)

#### `crates/dsp/src/plugins/synth.rs` (595 lines)
- pub items: `static SYNTH_INFO`@109; `struct SubtractiveSynth`@267; `fn new`@291
- `crates/dsp/src/plugins/synth.rs:89` choice("osc1_wave", "Osc 1", WAVES, 0)
- `crates/dsp/src/plugins/synth.rs:90` choice("osc2_wave", "Osc 2", WAVES, 0)
- `crates/dsp/src/plugins/synth.rs:91` lin("osc2_semitones", "Osc 2 Pitch", -24.0, 24.0, 0.0, Unit::Semitones)
- `crates/dsp/src/plugins/synth.rs:92` lin("osc2_detune", "Osc 2 Detune", -100.0, 100.0, 7.0, Unit::Cents)
- `crates/dsp/src/plugins/synth.rs:93` lin("osc_mix", "Osc Mix", 0.0, 100.0, 50.0, Unit::Percent)
- `crates/dsp/src/plugins/synth.rs:94` log("cutoff", "Cutoff", 20.0, 20000.0, 2000.0, Unit::Hz)
- `crates/dsp/src/plugins/synth.rs:95` lin("resonance", "Resonance", 0.0, 100.0, 20.0, Unit::Percent)
- `crates/dsp/src/plugins/synth.rs:96` lin("filter_env_amount", "Filter Env", -100.0, 100.0, 30.0, Unit::Percent)
- `crates/dsp/src/plugins/synth.rs:97` log("amp_attack", "Amp Attack", 0.5, 5000.0, 5.0, Unit::Ms)
- `crates/dsp/src/plugins/synth.rs:98` log("amp_decay", "Amp Decay", 1.0, 5000.0, 200.0, Unit::Ms)
- `crates/dsp/src/plugins/synth.rs:99` lin("amp_sustain", "Amp Sustain", 0.0, 100.0, 70.0, Unit::Percent)
- `crates/dsp/src/plugins/synth.rs:100` log("amp_release", "Amp Release", 1.0, 10000.0, 300.0, Unit::Ms)
- `crates/dsp/src/plugins/synth.rs:101` log("filter_attack", "Filter Attack", 0.5, 5000.0, 5.0, Unit::Ms)
- `crates/dsp/src/plugins/synth.rs:102` log("filter_decay", "Filter Decay", 1.0, 5000.0, 300.0, Unit::Ms)
- `crates/dsp/src/plugins/synth.rs:103` lin("filter_sustain", "Filter Sustain", 0.0, 100.0, 30.0, Unit::Percent)
- `crates/dsp/src/plugins/synth.rs:104` log("filter_release", "Filter Release", 1.0, 10000.0, 300.0, Unit::Ms)
- `crates/dsp/src/plugins/synth.rs:105` lin("glide", "Glide", 0.0, 1000.0, 0.0, Unit::Ms)
- `crates/dsp/src/plugins/synth.rs:106` lin("velocity", "Velocity Sens", 0.0, 100.0, 70.0, Unit::Percent)
- `crates/dsp/src/plugins/synth.rs:107` lin("level", "Level", -48.0, 6.0, -6.0, Unit::Db)

#### `crates/dsp/src/plugins/utility.rs` (512 lines)
- pub items: `static SHIFT_INFO`@45; `struct TimeShift`@57; `fn new`@73; `static GAIN_INFO`@145; `struct Gain`@157; `fn new`@170; `static TRIM_INFO`@201; `struct Trim`@213; `fn new`@226; `static INVERT_INFO`@256; `struct Invert`@262; `static DC_INFO`@295; `struct DcRemoval`@307; `fn new`@320; `static GEN_INFO`@362; `struct SignalGenerator`@374; `fn new`@390; `static DITHER_INFO`@447; `struct Dither`@460; `fn new`@473
- `crates/dsp/src/plugins/utility.rs:44` lin("delay_ms", "Delay", 0.0, MAX_SHIFT_MS, 0.0, Unit::Ms)
- `crates/dsp/src/plugins/utility.rs:44` lin("delay_samples", "Samples", 0.0, MAX_SHIFT_SAMPLES, 0.0, Unit::None)
- `crates/dsp/src/plugins/utility.rs:144` lin("gain", "Gain", OFF_DB, 24.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/utility.rs:200` lin("gain", "Trim", OFF_DB, 12.0, 0.0, Unit::Db)
- `crates/dsp/src/plugins/utility.rs:200` toggle("invert", "Phase Invert", false)
- `crates/dsp/src/plugins/utility.rs:294` log("cutoff", "Cutoff", 1.0, 40.0, 5.0, Unit::Hz)
- `crates/dsp/src/plugins/utility.rs:358` choice("waveform", "Waveform", WAVE_NAMES, 0)
- `crates/dsp/src/plugins/utility.rs:359` log("freq", "Frequency", 20.0, 20000.0, 1000.0, Unit::Hz)
- `crates/dsp/src/plugins/utility.rs:360` lin("level", "Level", OFF_DB, 0.0, -20.0, Unit::Db)
- `crates/dsp/src/plugins/utility.rs:446` choice("bits", "Bit Depth", &["16", "20", "24"], 0)
- `crates/dsp/src/plugins/utility.rs:446` toggle("noise_shaping", "Noise Shaping", false)

## 3. Engine command catalogue (crates/engine/src/cmd)

243 `cmd!("id", …)` registrations extracted grouped by file. Ids are the automation/CLI/MCP surface (`engine.execute(id, params)` per AGENTS.md layout notes).

- `crates/engine/src/cmd/aaf.rs`: `file.import_aaf`@12
- `crates/engine/src/cmd/audiosuite.rs`: `audiosuite.process`@13
- `crates/engine/src/cmd/auto_rename.rs`: `clip.auto_rename`@13
- `crates/engine/src/cmd/clip.rs`: `clip.edit_lock`@11, `clip.time_lock`@17, `clip.send_to_back`@23, `clip.bring_to_front`@24, `clip.rating`@25, `clip.group`@36, `clip.ungroup`@50, `clip.ungroup_all`@60, `clip.loop`@70, `clip.rename`@79, `clip.gain`@80, `clip.gain_point`@81, `clip.gain_point_remove`@90, `clip.gain_nudge_up`@99, `clip.gain_nudge_down`@100, `clip.gain_render`@101, `clip.gain_bypass`@111, `clip.identify_sync_point`@122, `clip.remove_sync_point`@133, `clip.quantize_to_grid`@134, `clip.color`@135, `clip.elastic_properties`@149, `clip.remove_warp`@158, `clip.place_source`@159, `clip.capture`@199
- `crates/engine/src/cmd/clip_list.rs`: `clip.clear`@12
- `crates/engine/src/cmd/clip_more.rs`: `clip.regroup`@13, `clip.unloop`@22, `clip.effects_set`@31, `clip.effects_bypass`@40, `clip.effects_render`@49, `clip.conform_to_tempo`@58, `clip.remove_pitch_shift`@67
- `crates/engine/src/cmd/edit.rs`: `edit.cut`@19, `edit.paste`@21, `edit.clear`@22, `edit.cut_clip_gain`@23, `edit.clear_clip_gain`@27, `edit.cut_all_automation`@32, `edit.clear_all_automation`@35, `edit.clear_pan_automation`@36, `edit.clear_plugin_automation`@41, `edit.paste_repeat_to_fill`@46, `edit.duplicate`@92, `edit.repeat`@93, `edit.shift`@94, `edit.insert_silence`@95, `edit.separate`@96, `edit.separate_on_grid`@97, `edit.separate_at_transients`@98, `edit.heal`@99, `edit.trim_to_selection`@100, `edit.trim_start_to_insertion`@101, `edit.trim_end_to_insertion`@104, `edit.trim_to_file_boundaries`@107, `edit.trim_to_fill_selection`@108, `edit.mute_clips`@109, `edit.copy_to_new_playlist`@110, `edit.strip_silence`@119, `edit.fades_create`@128, `edit.fades_delete`@137, `edit.fade_to_start`@138, `edit.fade_to_end`@139, `edit.nudge`@140, `edit.move_clips`@173, `edit.trim_clip`@182, `edit.consolidate`@191
- `crates/engine/src/cmd/edit_more.rs`: `edit.cut_pan_automation`@52, `edit.cut_plugin_automation`@61, `edit.paste_clip_gain`@74, `edit.cut_clip_effects`@84, `edit.clear_clip_effects`@93, `edit.paste_clip_effects`@102, `edit.paste_merge_midi`@103, `edit.paste_merge_markers`@112, `edit.paste_to_current_automation`@121, `edit.duplicate_extend`@137, `edit.space_clips`@152, `edit.snap_next`@161, `edit.snap_previous`@170, `edit.copy_to_target_playlist`@179, `edit.copy_to_duplicate_playlist`@188, `edit.move_to_target_playlist`@197, `edit.move_to_new_playlist`@206, `edit.move_to_duplicate_playlist`@215, `edit.tce_to_timeline`@224, `edit.automation_coalesce_volume_to_clip_gain`@233, `edit.automation_coalesce_clip_gain_to_volume`@242, `edit.automation_trim_to_all`@251, `edit.automation_glide_to_all`@260, `edit.automation_glide_pan`@269
- `crates/engine/src/cmd/event.rs`: `event.tempo`@12, `event.tempo_remove`@13, `event.meter`@19, `event.tempo_scale`@20, `event.tempo_constant`@25, `event.insert_time`@26, `event.cut_time`@27, `event.quantize`@28, `event.transpose`@37, `event.change_velocity`@41, `event.change_duration`@50, `event.remove_duplicate_notes`@59, `event.add_key_change`@72, `event.renumber_bars`@81, `event.all_notes_off`@82, `event.midi_note`@86, `markers.add`@87, `markers.delete`@96, `markers.edit`@97
- `crates/engine/src/cmd/event_more.rs`: `event.move_song_start`@36, `event.tempo_linear`@45, `event.tempo_parabolic`@54, `event.tempo_s_curve`@63, `event.tempo_stretch`@72, `event.select_split_notes`@81, `event.step_input`@91, `event.restore_performance`@100, `event.flatten_performance`@109, `event.extract_chords`@120, `event.beat_detective`@129, `event.identify_beat`@138, `event.retrospective_record`@147
- `crates/engine/src/cmd/file.rs`: `file.import_audio`@69, `file.import_midi`@78, `file.import_video`@99, `file.score_setup`@182, `file.import_clip_groups`@215
- `crates/engine/src/cmd/instrument.rs`: `mix.instrument`@12, `mix.instrument_param`@21
- `crates/engine/src/cmd/midi.rs`: `midi.new_clip`@13, `midi.note_add`@22, `midi.note_edit`@23, `midi.note_delete`@24, `midi.notes_move`@25
- `crates/engine/src/cmd/mix.rs`: `mix.volume`@13, `mix.pan`@14, `mix.mute`@15, `mix.solo`@22, `mix.solo_safe`@23, `mix.clear_solos`@34, `mix.clear_mutes`@40, `mix.phase_invert`@66, `mix.trim`@77, `mix.automation_mode`@89, `mix.insert`@98, `mix.insert_remove`@99, `mix.insert_bypass`@100, `mix.insert_param`@101, `mix.insert_params`@102, `mix.insert_move`@111, `mix.send`@112, `mix.send_remove`@121, `mix.send_level`@130, `mix.new_bus`@131, `automation.set_point`@137, `automation.write_range`@146, `automation.clear`@147, `automation.thin`@148, `automation.thin_all`@151, `automation.write_to_current`@152, `automation.write_to_all`@155, `automation.volume_to_clip_gain`@158, `automation.clip_gain_to_volume`@167, `automation.copy_to_send`@176
- `crates/engine/src/cmd/options.rs`: `setup.session`@72
- `crates/engine/src/cmd/room_tone.rs`: `edit.room_tone_set`@24, `edit.room_tone_fill`@33, `edit.room_tone_clear`@42
- `crates/engine/src/cmd/sampler.rs`: `mix.sampler_load`@21, `mix.sampler_clear`@30
- `crates/engine/src/cmd/setup_more.rs`: `options.prepare_dpe_tracks`@36, `setup.io`@65, `setup.current_timecode`@74, `file.import_session_data`@129
- `crates/engine/src/cmd/surround.rs`: `mix.surround_pan`@10, `mix.send_surround_pan`@19, `setup.main_format`@28
- `crates/engine/src/cmd/track.rs`: `track.new`@13, `track.group`@22, `track.ungroup`@23, `track.group_toggle`@24, `track.group_modify`@25, `track.duplicate`@26, `track.split_into_mono`@35, `track.make_inactive`@36, `track.move_to_new_folder`@43, `track.move_to_folder`@52, `track.remove_from_folder`@53, `track.change_width`@54, `track.delete`@63, `track.rename`@64, `track.comments`@65, `track.color`@66, `track.height`@67, `track.height_up`@76, `track.height_down`@79, `track.view`@82, `track.hide`@83, `track.pin`@90, `track.move`@91, `track.freeze`@92, `track.commit`@99, `track.bounce`@100, `track.bypass_inserts`@101, `track.mute_sends`@102, `track.clear_clip_indicators`@128, `track.clear_trim_automation`@129, `track.create_click`@130, `track.playlist_new`@131, `track.playlist_duplicate`@132, `track.playlist_select`@133, `track.playlist_delete_unused`@134, `track.vca`@157, `track.playlist_promote`@176, `track.input`@212, `track.output`@221, `track.timebase`@222, `track.elastic`@229
- `crates/engine/src/cmd/track_more.rs`: `track.object`@22, `track.convert_aux_to_folder`@43, `track.extract_midi`@52, `track.load_preset`@62, `track.bypass_inserts_ae`@71, `track.bypass_inserts_fj`@80, `track.bypass_eq`@89, `track.bypass_dynamics`@98, `track.bypass_reverb`@101, `track.bypass_delay`@104, `track.bypass_modulation`@107, `track.mute_sends_ae`@116, `track.mute_sends_fj`@125, `track.write_midi_rtp`@134, `track.trim_automation_write`@143, `track.coalesce_trim`@152, `track.coalesce_vca`@161, `track.designate_target_playlist`@170, `track.show_target_playlist`@179, `track.toggle_recent_playlist`@188
- `crates/engine/src/cmd/video.rs`: `video.offset`@23

## 4. `use`-statement first segments (dependency shape)

| First segment | Uses | Kind |
|---|---|---|
| `std` | 455 | std |
| `super` | 421 | internal |
| `crate` | 253 | internal |
| `serde_json` | 210 | external-other |
| `soundcraft_model` | 207 | workspace-crate |
| `egui` | 150 | external-other |
| `soundcraft_ui_egui` | 120 | workspace-crate |
| `egui_kittest` | 94 | external-other |
| `soundcraft_time` | 87 | workspace-crate |
| `soundcraft_engine` | 74 | workspace-crate |
| `craft_audio` | 56 | external-craft-libs (source absent) |
| `soundcraft_dsp` | 46 | workspace-crate |
| `clap_sys` | 45 | external-other |
| `craft_aaf` | 30 | external-craft-libs (source absent) |
| `soundcraft_midi` | 24 | workspace-crate |
| `craft_ui` | 20 | external-craft-libs (source absent) |
| `soundcraft_automation` | 16 | workspace-crate |
| `clap` | 14 | external-other |
| `windows_sys` | 14 | external-other |
| `soundcraft_mix` | 13 | workspace-crate |
| `x11rb` | 12 | external-other |
| `vst3` | 11 | external-other |
| `soundcraft_playback` | 10 | workspace-crate |
| `craft_behavior` | 9 | external-craft-libs (source absent) |
| `craft_automation` | 7 | external-craft-libs (source absent) |
| `serde` | 7 | external-other |
| `cpal` | 6 | external-other |
| `craft_control` | 4 | external-craft-libs (source absent) |
| `proptest` | 4 | external-other |
| `soundcraft_interchange` | 4 | workspace-crate |
| `craft_host` | 4 | external-craft-libs (source absent) |
| `objc2` | 3 | external-other |
| `craft_media` | 3 | external-craft-libs (source absent) |
| `midir` | 3 | external-other |
| `callback` | 3 | external-other |
| `craft_keymap` | 3 | external-craft-libs (source absent) |
| `craft_update` | 3 | external-craft-libs (source absent) |
| `sv` | 3 | external-other |
| `sb` | 3 | external-other |
| `clap_complete` | 2 | external-other |
| `app` | 2 | external-other |
| `craft_web_api` | 2 | external-craft-libs (source absent) |
| `craft_nightly` | 2 | external-craft-libs (source absent) |
| `log` | 2 | external-other |
| `objc2_app_kit` | 2 | external-other |

## 5. Unsafe audit

Repository rule (AGENTS.md, Paths): `unsafe` allowed only in `crates/clap-host`, `crates/vst3-host`, `crates/au-host`. Occurrences of the word `unsafe` per crate (includes `unsafe fn/impl/block`; excludes `unsafe_code` lint strings):

| Crate | unsafe occurrences | In allowed set? |
|---|---|---|
| `apps/soundcraft` | 0 | NO — check |
| `apps/soundcraft-cli` | 0 | NO — check |
| `apps/soundcraft-web` | 0 | NO — check |
| `crates/au-host` | 66 | yes |
| `crates/automation` | 0 | NO — check |
| `crates/clap-host` | 303 | yes |
| `crates/dsp` | 0 | NO — check |
| `crates/engine` | 1 | NO — check |
| `crates/interchange` | 0 | NO — check |
| `crates/midi` | 0 | NO — check |
| `crates/mix` | 0 | NO — check |
| `crates/model` | 0 | NO — check |
| `crates/playback` | 1 | NO — check |
| `crates/time` | 0 | NO — check |
| `crates/ui-egui` | 0 | NO — check |
| `crates/video` | 0 | NO — check |
| `crates/vst3-host` | 440 | yes |
| `xtask` | 0 | NO — check |

## 6. Requirement keyword matrix (computed over all .rs files)

Files containing each term (case-insensitive). Zero = the capability does not exist in this tree under that name — see `SOUNDCRAFT_REQUIREMENTS.md` for the build/compose decision per row.

| Term | Files | First files |
|---|---|---|
| `noise_reduction` | 0 |  |
| `denoise` | 0 |  |
| `declick` | 1 | `crates/dsp/src/plugins/auto_pan.rs` |
| `click_removal` | 0 |  |
| `de_esser` | 4 | `crates/dsp/src/plugins.rs`, `crates/dsp/src/plugins/dynamics.rs`, `crates/dsp/tests/it/plugins.rs`, `crates/ui-egui/src/menus.rs` |
| `loudness` | 6 | `crates/automation/tests/it/agent_tasks.rs`, `crates/dsp/src/lib.rs`, `crates/dsp/src/meter.rs`, `crates/dsp/tests/it/offline_meters.rs` |
| `true_peak` | 5 | `crates/dsp/src/meter.rs`, `crates/dsp/tests/it/offline_meters.rs`, `crates/engine/src/cmd/file.rs`, `crates/engine/src/io.rs` |
| `room_tone` | 8 | `crates/engine/src/cmd.rs`, `crates/engine/src/cmd/clip_list.rs`, `crates/engine/src/cmd/file.rs`, `crates/engine/src/cmd/room_tone.rs` |
| `strip_silence` | 19 | `crates/engine/src/cmd.rs`, `crates/engine/src/cmd/edit.rs`, `crates/engine/src/cmd/strip_silence.rs`, `crates/engine/src/io.rs` |
| `normalize` | 39 | `apps/soundcraft-cli/src/args.rs`, `apps/soundcraft-cli/src/convert.rs`, `apps/soundcraft-cli/tests/it/behaviour.rs`, `apps/soundcraft-cli/tests/it/run.rs` |
| `resample` | 20 | `apps/soundcraft-cli/src/args.rs`, `apps/soundcraft-cli/src/convert.rs`, `apps/soundcraft-cli/tests/convert.rs`, `crates/dsp/src/offline.rs` |
| `peaks` | 23 | `crates/clap-host/src/ffi/events.rs`, `crates/dsp/src/osc.rs`, `crates/dsp/src/plugins/eq.rs`, `crates/dsp/src/plugins/harmonic.rs` |
| `decode` | 63 | `apps/soundcraft-cli/src/args.rs`, `apps/soundcraft-cli/src/convert.rs`, `apps/soundcraft-cli/src/error.rs`, `apps/soundcraft-cli/src/session.rs` |
| `encode` | 49 | `apps/soundcraft-cli/src/args.rs`, `apps/soundcraft-cli/src/convert.rs`, `apps/soundcraft-cli/src/error.rs`, `apps/soundcraft-cli/tests/convert.rs` |
| `spectral` | 1 | `crates/dsp/src/offline.rs` |
| `hum` | 22 | `crates/clap-host/src/lib.rs`, `crates/clap-host/src/plugin.rs`, `crates/dsp/src/lib.rs`, `crates/engine/src/cmd.rs` |
| `leveler` | 0 |  |
| `whoosh` | 0 |  |
| `echo_throw` | 0 |  |

## 7. TODO/panic hotspots (top 30 files)

| File | Markers | First |
|---|---|---|
| `crates/ui-egui/src/dialogs.rs` | 15 | `crates/ui-egui/src/dialogs.rs:1166` panic!("unexpected dialog: {other:?}"), |
| `crates/ui-egui/src/edit_window/tests.rs` | 13 | `crates/ui-egui/src/edit_window/tests.rs:46` panic!("missing track view for {name}")); |
| `crates/engine/src/cmd/event_more.rs` | 6 | `crates/engine/src/cmd/event_more.rs:871` panic!(), |
| `apps/soundcraft/src/graphics.rs` | 5 | `apps/soundcraft/src/graphics.rs:40` panic!("default native options must create a wgpu instance"); |
| `crates/engine/src/cmd/track.rs` | 5 | `crates/engine/src/cmd/track.rs:1166` panic!("not a hardware route") }; |
| `crates/ui-egui/tests/mix_instrument_contrast.rs` | 4 | `crates/ui-egui/tests/mix_instrument_contrast.rs:27` panic!("missing painted label {label}")); |
| `crates/engine/src/cmd/track_more.rs` | 3 | `crates/engine/src/cmd/track_more.rs:625` panic!("demo verb is fed by a bus"), |
| `crates/engine/tests/aaf_import.rs` | 3 | `crates/engine/tests/aaf_import.rs:381` panic!("{name} {from}->{to}: reader did not terminate")); |
| `crates/ui-egui/tests/it/marker_dialog.rs` | 3 | `crates/ui-egui/tests/it/marker_dialog.rs:168` panic!("no location named {name}")) |
| `crates/ui-egui/tests/it/pro_tools_keys.rs` | 3 | `crates/ui-egui/tests/it/pro_tools_keys.rs:225` panic!("not a MIDI clip"), |
| `crates/ui-egui/tests/it/waveform.rs` | 3 | `crates/ui-egui/tests/it/waveform.rs:32` panic!("{shapes:?}") }; |
| `crates/engine/src/cmd.rs` | 2 | `crates/engine/src/cmd.rs:62` panic!("probe") |
| `crates/engine/src/io/render.rs` | 2 | `crates/engine/src/io/render.rs:192` panic!("expected a MIDI clip"), |
| `crates/engine/tests/it/session_inspect.rs` | 2 | `crates/engine/tests/it/session_inspect.rs:43` panic!("{key} missing from {v}")); |
| `crates/engine/tests/it/sysex_import.rs` | 2 | `crates/engine/tests/it/sysex_import.rs:105` panic!("expected MIDI"), |
| `crates/mix/src/stream.rs` | 2 | `crates/mix/src/stream.rs:1013` panic!("the stream registry stayed busy"); |
| `crates/mix/src/tests.rs` | 2 | `crates/mix/src/tests.rs:2331` panic!("a MIDI clip") }; |
| `crates/ui-egui/src/dialogs/new_tracks.rs` | 2 | `crates/ui-egui/src/dialogs/new_tracks.rs:399` panic!("missing New Tracks dialog") }; |
| `crates/ui-egui/tests/it/bounce_dialog.rs` | 2 | `crates/ui-egui/tests/it/bounce_dialog.rs:37` panic!("{other:?}"), |
| `crates/ui-egui/tests/it/mix_comments.rs` | 2 | `crates/ui-egui/tests/it/mix_comments.rs:74` panic!("the {track} strip paints no {what}")) |
| `crates/ui-egui/tests/it/save_changes.rs` | 2 | `crates/ui-egui/tests/it/save_changes.rs:81` panic!("expected Save As, got {other:?}"), |
| `crates/ui-egui/tests/it/strip_silence_dialog.rs` | 2 | `crates/ui-egui/tests/it/strip_silence_dialog.rs:140` panic!("Strip Silence is not open") |
| `apps/soundcraft-cli/tests/it/behaviour.rs` | 1 | `apps/soundcraft-cli/tests/it/behaviour.rs:92` panic!("{}", got.stderr)); |
| `apps/soundcraft-cli/tests/it/run.rs` | 1 | `apps/soundcraft-cli/tests/it/run.rs:63` panic!("{}", got.stderr)); |
| `apps/soundcraft/src/launch_args.rs` | 1 | `apps/soundcraft/src/launch_args.rs:119` panic!("{args:?} parsed") }; |
| `apps/soundcraft/src/launch_profile.rs` | 1 | `apps/soundcraft/src/launch_profile.rs:133` panic!("cannot create temp dir: {error}"), |
| `apps/soundcraft/src/logging/tests.rs` | 1 | `apps/soundcraft/src/logging/tests.rs:307` panic!("poison the sink"); |
| `apps/soundcraft/src/nightly_session.rs` | 1 | `apps/soundcraft/src/nightly_session.rs:148` panic!("cannot create owned fixture: {error}"), |
| `apps/soundcraft/src/process_identity.rs` | 1 | `apps/soundcraft/src/process_identity.rs:53` panic!("stable identity must remain implicit")).unwrap(); |
| `crates/automation/tests/it/agent_tasks.rs` | 1 | `crates/automation/tests/it/agent_tasks.rs:24` panic!("no track {name}")) |

## 8. Re-verification recipe

1. Filter `docs/audit-data/soundcraft_file_inventory.csv` by path.
2. Open the cited `path:line` under `Assests/soundcraft-main/soundcraft-main/`.
3. Parameters: search the file for the quoted id — §2.1 rows must match modulo whitespace.
4. Commands: search `cmd!("<id>"` in the named file.
