# Octavius Audio Lab — Complete Project Scope and Development Approach

> **Source change (2026-12-14):** the processing source is now **SoundCraft**
> (Rust crates in `Assests/soundcraft-main/`), replacing Audacity. Sections 3–4
> below are superseded on implementation source by
> `docs/SOUNDCRAFT_REQUIREMENTS.md` (evidence: `docs/SOUNDCRAFT_DEEP_AUDIT.md`).
> Product scope (§5), Basic/Advanced (§6) and strategy (§9) are unchanged.
>
> **Status:** Governing scope (provided 2026-12-14). This document supersedes the
> engine-strategy parts of `docs/PRD.md` — specifically every "dedicated Rust audio
> engine" / "Rust-native DSP" statement (`docs/PRD.md:17`, `docs/PRD.md:364-373`,
> `docs/PRD.md:457`, `docs/PRD.md:464`, `docs/PRD.md:541-556`). Those are replaced by
> §3–§4 below: reuse Audacity's existing C++ implementations; build no new Rust DSP
> engine and rewrite no Audacity algorithm in Rust. The PRD's two-stage model
> (independent standalone first, Octavius Studio integration second), Basic/Advanced
> modes sharing one processing state, and anti-duplication rules remain valid.
> Reference images from the source message are omitted (hotlinked, unverified rights);
> text references and links are preserved.

## 1. Project overview

We are developing **Octavius Audio Lab**, an independent audio-processing application
that will eventually become part of Octavius Studio.

The objective is not to develop an entirely new audio-processing engine or reinvent
existing audio algorithms. Instead, we will use existing open-source
audio-processing technology, primarily from Audacity, and build our own application
and user experience around it.

We will develop the application independently, validate it as a complete standalone
product, and subsequently integrate that exact application into Octavius Studio.

Two references with very different responsibilities:

- **GFXMentor Clean** — reference for visual design, interface organization, user
  experience, controls and simplified audio-cleaning workflows.
  Reference: https://gfxmentor.com/clean/
- **Audacity** — primary reference and potential source of existing
  audio-processing implementations, algorithms, effects and processing functionality.
  Source repository: https://github.com/audacity/audacity

Our own development effort is primarily combining these capabilities into a cohesive
application with a custom interface.

## 2. The role of GFXMentor Clean

Product design and interaction reference. It is **not** our audio-processing engine.
We study its interface and translate its user experience into our own application.

Take inspiration from:

- **Overall interface design:** clean, minimal interface; soft tactile controls;
  neumorphic-inspired buttons and knobs; clearly separated processing panels;
  waveform-centred workspace; warm orange/yellow accents; clear typography and
  visual hierarchy; light and dark themes.
- **Basic Mode:** noise-reduction strength knob, voice preset selector with
  previous/next controls, click removal, de-esser, leveler, loudness targets,
  playback controls, loop, undo/redo, manual cleaning, recording, audio import,
  processed-audio export.
- **Advanced Mode:** waveform/spectrum switching, advanced cleanup controls,
  noise reduction, click removal + sensitivity, voice EQ, EQ preset selector,
  Low Cut, Warmth, Clarity, Air, Saturation + Drive, ten-band graphic EQ,
  custom EQ presets, save settings and reset controls.
- **Interaction design:** rotary knobs, vertical sliders, toggle switches, preset
  dropdowns, numeric parameter displays, frequency graphs, audio meters, zoom
  controls, selection and manual-editing interactions.

Create our own implementation of this experience — do not copy GFXMentor's
underlying code or branding.

Local extraction (screenshots, Basic/Advanced DOM and dropdown behaviour):
`gfxmentor-clean-extraction/EXTRACTION.md`, `basic-full.png`, `advanced-full.png`.

## 3. The role of Audacity

Audio-processing technology reference and implementation source. Audacity already
contains a substantial collection of audio-processing implementations; rather than
developing equivalent algorithms, investigate and reuse/adapt the relevant ones.

Candidate reuse catalogue (investigation list, not a claim every item is embeddable):

| Functional area      | Existing capabilities to investigate            |
| -------------------- | ----------------------------------------------- |
| Noise removal        | Noise Reduction, Noise Gate                     |
| Audio restoration    | Click Removal, Repair, clipping-related tools   |
| Equalization         | Filter Curve EQ, Graphic EQ                     |
| Frequency processing | High-pass, low-pass, notch and other filters    |
| Voice enhancement    | Compressor, EQ, distortion and tonal processing |
| Dynamics             | Compressor, Limiter, Normalize                  |
| Loudness             | Loudness Normalization and measurement          |
| Creative effects     | Reverb, Echo, Delay, Phaser, Tremolo            |
| Editing              | Amplify, Fade, Silence, Reverse                 |
| Analysis             | Spectrum analysis and audio measurements        |
| Time processing      | Change Speed, Change Tempo, time stretching     |

Reuse-first approach:

1. Examine Audacity's source repository.
2. Identify the implementations corresponding to our required features.
3. Understand their dependencies and processing interfaces.
4. Determine whether they can be reused independently.
5. Reuse or adapt the suitable implementations.
6. Develop only the integration code needed to connect them to our application.

Principle: **if a suitable, tested implementation already exists, reuse it instead
of rebuilding it.** Do not rewrite an existing algorithm merely to make it Rust-based.

## 4. What we build ourselves vs. reuse

| Component                       | Development approach                             |
| ------------------------------- | ------------------------------------------------ |
| Application interface           | Build ourselves                                  |
| Basic Mode                      | Build ourselves                                  |
| Advanced Mode                   | Build ourselves                                  |
| Knobs and sliders               | Build ourselves                                  |
| Preset selection interface      | Build ourselves                                  |
| Waveform and spectrum interface | Build ourselves                                  |
| Audio-processing algorithms     | Reuse existing implementations                   |
| Noise reduction                 | Reuse/adapt existing implementation              |
| Equalization                    | Reuse/adapt existing implementation              |
| Compression and limiting        | Reuse/adapt existing implementation              |
| Reverb, delay and other effects | Reuse/adapt existing implementations             |
| Audio measurements              | Reuse suitable existing functionality            |
| Audio processing integration    | Build the necessary connection layer             |
| Custom voice presets            | Configure using existing processing capabilities |
| Custom processing workflows     | Build using existing processing capabilities     |

Explicitly **not** building:

- No new Rust DSP engine. No rewriting Audacity's C++ algorithms in Rust.
- No duplicate algorithms in TypeScript — the browser interface controls the
  processing system; it does not become the audio-processing engine.

Technology stack:

- **Frontend (ours): TypeScript + React** — entire application interface,
  visualizations, controls, presets, state management, user interactions.
  Same React/TypeScript ecosystem as the existing Octavius web application,
  easing future component reuse.
- **Audio processing (existing): Audacity C++ implementations** — reuse/adapt
  relevant code and dependencies, subject to compatibility and licensing.
- **Integration layer (ours, minimal):** bridge between React and processing —
  send parameters, execute operations, receive results, manage audio files.

## 5. Complete functional scope

### A. Audio import and workspace
Import WAV/MP3/other supported formats; extract audio from supported video files;
microphone recording; waveform display; play/pause/stop; loop; zoom in/out/fit;
before/after comparison; undo/redo; export processed audio.

### B. Automatic voice cleanup
Background noise removal; reduction strength; noise profiling; noise gate; hum
removal incl. 50 Hz / 60 Hz; mouth-click removal; click sensitivity; small/large
click detection; de-essing; voice level balancing; breath/pause handling where
supported; manual cleaning; repair of unwanted segments.

### C. Voice enhancement and presets
The ten GFXMentor voice presets as our initial reference — implemented as
combinations of existing processing operations/parameters (Audacity does not
contain these exact presets, and we do not assume it does):

Natural, Flat, Warm, Clear, Radio, Podcast, Deep Voice, Bright/YouTube,
Phone Call, Remove Boom.

### D. Equalization
10-band graphic EQ; parametric EQ; Filter Curve EQ; high-pass; low-pass; notch;
low/high shelves; frequency-response visualization; custom EQ presets;
Warmth/Clarity/Air controls.

### E. Dynamics and loudness
Compressor; limiter; leveler; normalization; loudness normalization; peak control;
RMS and LUFS measurements; true-peak measurement; automatic loudness targets.
Initial targets: **−14 LUFS** (YouTube/Instagram/social), **−16 LUFS** (podcast).

### F. Creative audio effects
Whoosh-in; Echo Throw; Echo; Delay; Reverb; Distortion; Saturation; Phaser;
Tremolo; pitch shifting; time stretching; fade-in/out; crossfades; reversal.
Whoosh-in and Echo Throw deserve particular attention: they are part of the actual
GFXMentor Clean product (word detection, amount, styles — Dramatic/Telephone/
Pitch-drop/Tape — speed, repeats, volume, tone, pitch drop, effect-only/full-mix
export), beyond the four screenshots originally examined.

### G. Audio analysis
Waveform; spectrum; FFT/frequency analysis; VU meter; stereo level meter;
peak measurement; loudness measurement; clipping detection.

### H. Preset and configuration management
Factory presets; custom presets; save/edit/delete presets; restore defaults;
save application settings; import/export preset configurations.

## 6. Basic Mode and Advanced Mode

One application, one underlying processing implementation and shared parameter
state. Basic exposes the operations most users need through simple controls;
Advanced exposes detailed controls, numerical parameters, frequency graphs,
processing options and custom configurations (10-band EQ, detailed noise
controls, effect parameters, processing-chain configuration primarily here).
Basic is simplified access to the same functionality — never a separate engine.

## 7. What we are deliberately avoiding

- New DSP engine in Rust; reimplementing Audacity's effects; a new algorithm per
  control; separate Basic/Advanced engines; rebuilding the entire Audacity app;
  copying Audacity's interface; reproducing GFXMentor branding/website source;
  video-editing features inside Audio Lab; integrating into the video editor
  during initial development.

Objective: reuse the technology, not reproduce the original applications.

## 8. Handling Audacity's code

Licensing is not tracked in this project (owner decision, 2026-12-14). The audit
in `docs/TECHNICAL_REQUIREMENTS.md` records only files, dependencies and
separability.

## 9. Development and integration strategy

- **Stage 1 — Independent development (Octavius Audio Lab):** separate
  application; complete React/TypeScript interface; identify and reuse suitable
  Audacity implementations; connect interface to processing; implement agreed
  features; test audio quality and export; independently usable.
- **Stage 2 — Octavius Studio integration:** bring the *same* Audio Lab into the
  video editor — same React components, same processing implementations; connect
  the editor's audio assets; process selected clips; return processed audio to
  the editor; connect to timeline/export architecture. No second implementation.
  The standalone application is the original product; the editor reuses it.

## 10. Development philosophy (five principles)

1. **Reuse before building** — search existing open-source implementations first.
2. **Interface ownership** — the complete UI, design system and UX are ours,
   in React + TypeScript.
3. **No unnecessary Rust** — no new Rust audio engine; no rewriting existing
   C++ DSP in Rust.
4. **Minimal integration code** — only the communication, configuration and
   application-level connection between our interface and existing processing.
5. **Build independently, integrate later** — finish and validate the standalone
   product before bringing it into Octavius Studio.

## 11. Final definition

We are building our own audio application and interface — using GFXMentor Clean
as the design/functional reference (Basic/Advanced interfaces, knobs, sliders,
voice presets, cleanup workflows, EQ, effects, meters, export) and Audacity as
the primary source of audio-processing technology (reuse/adapt suitable
algorithms rather than reinventing or rewriting them in Rust). We develop our
own interface, feature configuration, presets and integration layer around those
existing implementations; the application is initially standalone and complete,
then integrated unchanged into Octavius Studio.
