# **Octavius Audio Lab — Product Scope, Development Strategy & Integration Plan**

What we are doing is building a **completely independent, standalone professional audio-processing application first, and subsequently integrating that same application into Octavius Studio's video editor.**

We are not developing an audio-effects panel directly inside the existing video editor. We are not modifying the video editor's timeline or playback architecture at this stage. We are manufacturing a separate product that will eventually become a native part of Octavius Studio.

This distinction is fundamental because it changes how we should architect, develop, test and package the entire system.

# **1. What exactly are we building?**

Independent product — Phase 1

# **Octavius Audio Lab**

**A standalone professional audio cleanup, enhancement, restoration and mastering application.**

Independent application, independent development lifecycle, dedicated Rust audio engine and its own user interface.

[iZotope RX 11 Advanced](https://images.openai.com/static-rsc-4/GPbcQXJuTuiObp2d_7FDNXT1_hmLR8FjTCxiXgK0aEVO0CnZhxAvFGYPvoetOwtU0ieAAP4gIf5xANy7d-sa-RYtuyQvO3aVqucDoF4V0lVDWqIaGDVfdIs5h8tNR1aKkBN1EjuI9gn0YYsltWvAs0yDWHauyRo8Q6nToCUJ8bs?purpose=inline)

[thefxchain.com](https://thefxchain.com/products/izotope-rx-11-advanced?utm_source=chatgpt.com)

Future integration — Phase 2

# **Octavius Studio**

The exact Audio Lab product will become an integrated audio-processing workspace inside the video editor.

Same processing capabilities, same interface, same presets, same underlying engine. Not a second implementation.

Think of this as developing a separate application that later becomes a first-party subsystem of a larger application.

The standalone application must be a finished, usable product in its own right. Its existence must not depend on Octavius Studio.

## **2. Why are we following this approach?**

There are several engineering reasons.

**A. Independent development**

We can develop the complete audio-processing system without disturbing the existing video editor.

**B. Independent testing**

We can test audio quality, DSP accuracy, processing speed, memory consumption, file handling and export reliability without the complexity of the video timeline.

**C. Independent interface development**

We can experiment with the GFXMentor-inspired Basic and Advanced interfaces without modifying the existing editor's design system.

**D. Reusability**

Once the standalone application is mature, its components can be embedded in the video editor rather than recreated.

**E. Better fault isolation**

An audio-processing defect should not compromise the video editor's playback, rendering or export pipelines.

**F. Future extensibility**

The audio engine should be capable of supporting additional capabilities beyond the initial GFXMentor Clean and Audacity feature sets.

# **3. Exact product scope**

The application is not merely a voice-cleanup utility.

It is a comprehensive audio workstation focused on six functional domains.

## **Domain 1 — Audio cleanup and restoration**

The primary purpose is to take an imperfect recording and produce clean, intelligible, usable audio.

It should support:

- Background noise reduction.
- Noise profiling and noise removal.
- Noise gate.
- Mouth-click and transient removal.
- De-essing.
- Hum and electrical interference removal.
- Clipping detection and repair.
- Audio repair.
- Spectral repair and editing.
- Silence detection and truncation.
- Manual audio cleanup.

**Expected outcome:** A user should be able to import a poor-quality voice recording, clean it and export a substantially improved recording.

## **Domain 2 — Voice enhancement**

This domain provides the GFXMentor-inspired voice-processing experience.

It should include the ten identified voice presets:

1. Flat
2. Natural
3. Warm
4. Clear
5. Radio
6. Podcast
7. Deep Voice
8. Bright/YouTube
9. Phone Call
10. Remove Boom

It should also include:

- Warmth.
- Clarity.
- Air.
- Voice EQ.
- Saturation.
- De-esser.
- Leveler.
- Low Cut.
- Custom voice presets.

**Expected outcome:** A user should be able to transform an ordinary voice recording into a recording appropriate for YouTube, podcasts, voiceovers, advertisements and other production environments.

## **Domain 3 — Equalization and frequency processing**

The application must provide both simple and sophisticated equalization.

| Feature                | Scope                                        |
| ---------------------- | -------------------------------------------- |
| 10-band EQ             | Ten independently adjustable frequency bands |
| Parametric EQ          | Frequency, gain and Q controls               |
| Graphic EQ             | Fixed-band equalization                      |
| Filter Curve EQ        | Custom frequency-response curves             |
| High-Pass Filter       | Low-frequency removal                        |
| Low-Pass Filter        | High-frequency removal                       |
| Notch Filter           | Narrow-frequency removal                     |
| Shelf Filters          | Low/high-frequency tonal adjustment          |
| Spectrum Visualization | Frequency-domain visualization               |

Users should be able to create, save, modify and reuse EQ presets.

## **Domain 4 — Dynamics and mastering**

This domain controls the loudness, dynamics and consistency of audio.

It should include:

- Compressor.
- Limiter.
- Noise Gate.
- Automatic Leveler.
- Amplification.
- Peak Normalization.
- Loudness Normalization.
- RMS measurement.
- LUFS measurement.
- True-peak measurement.
- Auto Duck.
- Clipping detection.
- Loudness analysis.

The initial reference targets should include:

- −14 LUFS for YouTube/Reels.
- −16 LUFS for podcasts.

These are selectable targets, not mandatory universal mastering standards.

## **Domain 5 — Creative audio effects**

This domain expands the product beyond cleanup.

It should include:

- Whoosh effects.
- Echo Throw.
- Delay.
- Echo.
- Reverb.
- Distortion.
- Saturation.
- Phaser.
- Wahwah.
- Tremolo.
- Pitch shifting.
- Tempo modification.
- Time stretching.
- Fade In / Fade Out.
- Adjustable fades.
- Crossfades.
- Audio reversal.

The GFXMentor-style Whoosh and Echo Throw workflows should be treated as signature capabilities, not ordinary generic effects.

For those workflows, we should eventually support word detection, effect placement, timing, repetitions, pitch, speed, tone, volume and wet/dry control where appropriate.

## **Domain 6 — Audio analysis and editing**

The application must also be a capable manual audio workstation.

- Waveform visualization.
- Spectrogram visualization.
- Spectrum analysis.
- FFT analysis.
- Peak detection.
- Beat detection.
- RMS measurement.
- LUFS measurement.
- Stereo metering.
- VU metering.
- Selection and trimming.
- Manual repair.
- Undo and redo.
- Loop playback.
- Zoom and fit.
- Audio recording.
- Import and export.

# **4. Basic Mode and Advanced Mode are mandatory**

This is one of the most important product decisions.

We should not build two different applications. We should build one application with two different levels of control over the same processing engine.

Mode 1

# **Basic Mode**

**Outcome-oriented audio processing**\
The user selects what they want to achieve rather than configuring individual DSP parameters.

[dxRevive by accentize - Noise Removal / Restoration Plugin VST3 Audio Unit AAX](https://images.openai.com/static-rsc-4/2V5gRXQE0Y08jTihRiIx_uz8PQO9Y1pO6upS45WWzahma4Ec5SQdJtE1VLuscs3u0FJoCyKLvkuPCShmVQzMjR-yi52XWXCQclE_pD7ZBIwC09FG6GUFjvUxLx2QIJTiIMkK7R2updKLMKTMnhb6xhDWw2MOaayMUYTLoU9kPFo?purpose=inline)

[kvraudio.com](https://www.kvraudio.com/product/dxrevive-by-accentize?utm_source=chatgpt.com)

Example controls:

- Noise Strength.
- Voice Preset.
- Click Removal.
- De-esser.
- Leveler.
- Loudness Target.
- Download WAV.

A user should be able to complete an ordinary voice-cleanup workflow without understanding compressors, frequency response or DSP terminology.

Mode 2

# **Advanced Mode**

**Parameter-oriented audio engineering**\
Exposes the underlying processing controls and detailed visualizations.

[Ozone Application - Ozone 8 Documentation](https://images.openai.com/static-rsc-4/XrGMDYVokrGv0U9p7rWw8Z3HNETBIYToQ1YAxDrOzAFlKKRjgtcwCGgXjWj-YXQbgOQdyNntniYOqzXZm-j9MD3LvjpDeqtbG4iYEt2H-cquO5BQ4NPTu3qYL3cunbuaCas8P6rb6fMIFMdGJs-uQvTeKzYjTapRzzLzZdudoGw?purpose=inline)

[s3.amazonaws.com](https://s3.amazonaws.com/izotopedownloads/docs/ozone802/en/ozone-app-overview/index.html?utm_source=chatgpt.com)

Example controls:

- Individual cleanup parameters.
- Click sensitivity and click size.
- EQ frequency-response graph.
- Ten-band EQ.
- Warmth, Clarity and Air.
- Saturation and Drive.
- Compressor and Limiter parameters.
- Advanced spectral processing.
- Custom effect chains.

A user should be able to exercise detailed control over the processing chain, including numerical parameters and presets.

**Critical requirement:** Switching between Basic and Advanced must not destroy or arbitrarily reset the current processing configuration. Both modes must operate on the same underlying parameter state.

# **5. What the application must actually deliver**

We need to define success in terms of complete workflows, not just the number of effects implemented.

These are the minimum end-to-end workflows.

| Workflow       | Expected result                            |
| -------------- | ------------------------------------------ |
| Import audio   | Load and inspect audio files               |
| Record voice   | Capture microphone input                   |
| Clean voice    | Remove noise and unwanted artifacts        |
| Enhance voice  | Apply a voice preset and tonal adjustments |
| Master audio   | Control loudness and dynamics              |
| Edit manually  | Select, trim and repair audio              |
| Apply effects  | Add and customize creative effects         |
| Analyze audio  | Inspect waveform, spectrum and loudness    |
| Manage presets | Save, load, modify and delete presets      |
| Export audio   | Produce a processed, playable output file  |

The product must be non-destructive wherever practical: the original source should remain recoverable, and processing changes should be represented as editable operations rather than permanently overwriting the imported recording.

# **6. What we are NOT building right now**

This boundary is important because otherwise the project can become unnecessarily entangled with the video editor.

Outside current development scope

We are not currently developing:

- Video editing or timeline functionality.
- Video transitions or video effects.
- Video rendering or video export.
- Video caption generation.
- Timeline-linked audio automation.
- Synchronization with video clips.
- Octavius editor UI modifications.
- Direct integration with the existing playback pipeline.
- Dependencies on the existing video editor to launch or operate.

These belong to the future integration stage.

The standalone product can import supported audio and video containers for audio extraction where useful, but it does not become a video editor.

# **7. Technical architecture and development boundaries**

This is where I would be particularly strict.

We already have an established Octavius technology direction: Next.js, TypeScript, React, Tauri and Rust-native processing. We should preserve that direction rather than introduce a completely unrelated stack.

I recommend the following separation:

\#chatgpt-mermaid-\_r_1aa\_{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;fill:rgb(237, 237, 237);}@keyframes edge-animation-frame{from{stroke-dashoffset:0;}}@keyframes dash{to{stroke-dashoffset:0;}}#chatgpt-mermaid-\_r_1aa\_ .edge-animation-slow{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 50s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_1aa\_ .edge-animation-fast{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 20s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_1aa\_ .error-icon{fill:rgb(48, 48, 48);}#chatgpt-mermaid-\_r_1aa\_ .error-text{fill:rgb(237, 237, 237);stroke:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1aa\_ .edge-thickness-normal{stroke-width:1px;}#chatgpt-mermaid-\_r_1aa\_ .edge-thickness-thick{stroke-width:3.5px;}#chatgpt-mermaid-\_r_1aa\_ .edge-pattern-solid{stroke-dasharray:0;}#chatgpt-mermaid-\_r_1aa\_ .edge-thickness-invisible{stroke-width:0;fill:none;}#chatgpt-mermaid-\_r_1aa\_ .edge-pattern-dashed{stroke-dasharray:3;}#chatgpt-mermaid-\_r_1aa\_ .edge-pattern-dotted{stroke-dasharray:2;}#chatgpt-mermaid-\_r_1aa\_ .marker{fill:rgb(175, 175, 175);stroke:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1aa\_ .marker.cross{stroke:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1aa\_ svg{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;}#chatgpt-mermaid-\_r_1aa\_ p{margin:0;}#chatgpt-mermaid-\_r_1aa\_ .label{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";color:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1aa\_ .cluster-label text{fill:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1aa\_ .cluster-label span{color:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1aa\_ .cluster-label span p{background-color:transparent;}#chatgpt-mermaid-\_r_1aa\_ .label text,#chatgpt-mermaid-\_r_1aa\_ span{fill:rgb(237, 237, 237);color:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1aa\_ .node rect,#chatgpt-mermaid-\_r_1aa\_ .node circle,#chatgpt-mermaid-\_r_1aa\_ .node ellipse,#chatgpt-mermaid-\_r_1aa\_ .node polygon,#chatgpt-mermaid-\_r_1aa\_ .node path{fill:rgb(9, 23, 44);stroke:rgb(31, 78, 148);stroke-width:1px;}#chatgpt-mermaid-\_r_1aa\_ .rough-node .label text,#chatgpt-mermaid-\_r_1aa\_ .node .label text,#chatgpt-mermaid-\_r_1aa\_ .image-shape .label,#chatgpt-mermaid-\_r_1aa\_ .icon-shape .label{text-anchor:middle;}#chatgpt-mermaid-\_r_1aa\_ .node .katex path{fill:#000;stroke:#000;stroke-width:1px;}#chatgpt-mermaid-\_r_1aa\_ .rough-node .label,#chatgpt-mermaid-\_r_1aa\_ .node .label,#chatgpt-mermaid-\_r_1aa\_ .image-shape .label,#chatgpt-mermaid-\_r_1aa\_ .icon-shape .label{text-align:center;}#chatgpt-mermaid-\_r_1aa\_ .node.clickable{cursor:pointer;}#chatgpt-mermaid-\_r_1aa\_ .root .anchor path{fill:rgb(175, 175, 175)!important;stroke-width:0;stroke:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1aa\_ .arrowheadPath{fill:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1aa\_ .edgePath .path{stroke:rgb(175, 175, 175);stroke-width:1px;}#chatgpt-mermaid-\_r_1aa\_ .flowchart-link{stroke:rgb(175, 175, 175);fill:none;}#chatgpt-mermaid-\_r_1aa\_ .edgeLabel{background-color:rgb(0, 0, 0);text-align:center;}#chatgpt-mermaid-\_r_1aa\_ .edgeLabel p{background-color:rgb(0, 0, 0);}#chatgpt-mermaid-\_r_1aa\_ .edgeLabel rect{opacity:0.5;background-color:rgb(0, 0, 0);fill:rgb(0, 0, 0);}#chatgpt-mermaid-\_r_1aa\_ .labelBkg{background-color:rgba(0, 0, 0, 0.5);}#chatgpt-mermaid-\_r_1aa\_ .cluster rect{fill:rgb(48, 48, 48);stroke:rgba(255, 255, 255, 0.15);stroke-width:1px;}#chatgpt-mermaid-\_r_1aa\_ .cluster text{fill:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1aa\_ .cluster span{color:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1aa\_ div.mermaidTooltip{position:absolute;text-align:center;max-width:200px;padding:2px;font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:12px;background:rgb(48, 48, 48);border:1px solid rgba(255, 255, 255, 0.15);border-radius:2px;pointer-events:none;z-index:100;}#chatgpt-mermaid-\_r_1aa\_ .flowchartTitleText{text-anchor:middle;font-size:18px;fill:rgb(237, 237, 237);}#chatgpt-mermaid-\_r_1aa\_ rect.text{fill:none;stroke-width:0;}#chatgpt-mermaid-\_r_1aa\_ .icon-shape,#chatgpt-mermaid-\_r_1aa\_ .image-shape{background-color:rgb(0, 0, 0);text-align:center;}#chatgpt-mermaid-\_r_1aa\_ .icon-shape p,#chatgpt-mermaid-\_r_1aa\_ .image-shape p{background-color:rgb(0, 0, 0);padding:2px;}#chatgpt-mermaid-\_r_1aa\_ .icon-shape .label rect,#chatgpt-mermaid-\_r_1aa\_ .image-shape .label rect{opacity:0.5;background-color:rgb(0, 0, 0);fill:rgb(0, 0, 0);}#chatgpt-mermaid-\_r_1aa\_ .label-icon{display:inline-block;height:1em;overflow:visible;vertical-align:-0.125em;}#chatgpt-mermaid-\_r_1aa\_ .node .label-icon path{fill:currentColor;stroke:revert;stroke-width:revert;}#chatgpt-mermaid-\_r_1aa\_ .node .neo-node{stroke:rgb(31, 78, 148);}#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].node rect,#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].cluster rect,#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].node polygon{stroke:url(#chatgpt-mermaid-\_r_1aa\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].swimlane.cluster rect{filter:none;}#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].node path{stroke:url(#chatgpt-mermaid-\_r_1aa\_-gradient);stroke-width:1px;}#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].node .outer-path{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].node .neo-line path{stroke:rgb(31, 78, 148);filter:none;}#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].node circle{stroke:url(#chatgpt-mermaid-\_r_1aa\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].node circle .state-start{fill:#000000;}#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].icon-shape .icon{fill:url(#chatgpt-mermaid-\_r_1aa\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1aa\_ [data-look="neo"].icon-shape .icon-neo path{stroke:url(#chatgpt-mermaid-\_r_1aa\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_1aa\_ .node text{font-size:14px;font-weight:600;letter-spacing:normal;fill:rgb(153, 206, 255);}#chatgpt-mermaid-\_r_1aa\_ .edgeLabels text{font-size:13px;font-weight:600;letter-spacing:-0.08px;fill:rgb(153, 206, 255);}#chatgpt-mermaid-\_r_1aa\_ .node tspan[font-weight="normal"],#chatgpt-mermaid-\_r_1aa\_ .edgeLabels tspan[font-weight="normal"]{font-weight:600;}#chatgpt-mermaid-\_r_1aa\_ .edgeLabel .label rect{opacity:1;rx:13px;ry:13px;fill:rgb(0, 14, 26);stroke:rgb(26, 62, 95);stroke-width:1px;}#chatgpt-mermaid-\_r_1aa\_ .node rect,#chatgpt-mermaid-\_r_1aa\_ .node circle,#chatgpt-mermaid-\_r_1aa\_ .node ellipse,#chatgpt-mermaid-\_r_1aa\_ .node polygon,#chatgpt-mermaid-\_r_1aa\_ .node path{fill:rgb(0, 40, 77);stroke:rgba(255, 255, 255, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_1aa\_ .node rect{rx:16px;ry:16px;}#chatgpt-mermaid-\_r_1aa\_ .mermaid-decision .label-container{fill:rgb(0, 14, 26);stroke:rgb(26, 62, 95);stroke-dasharray:2,2;}#chatgpt-mermaid-\_r_1aa\_ .edgePaths .flowchart-link{stroke:rgb(175, 175, 175);stroke-width:1px;stroke-linecap:round;stroke-linejoin:round;}#chatgpt-mermaid-\_r_1aa\_ .marker{fill:rgb(175, 175, 175);stroke:rgb(175, 175, 175);}#chatgpt-mermaid-\_r_1aa\_ :root{--mermaid-font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";}PHASE 2 — OCTAVIUS INTEGRATIONPHASE 1 — STANDALONE AUDIO LABOctavius Studio Video EditorIntegrated Audio LabWorkspaceAudio Lab UINext.js + React + TypeScriptStandalone Desktop ShellTauriAudio Engine InterfaceRust Audio CoreDSP Processing ModulesAudio Analysis EnginePreset & ConfigurationManagerAudio Import / Recording /ExportReuse same engineReuse same UI components

### **Suggested project organization**

This is a proposed structure, not a claim about existing repository paths.

```
octavius-audio-lab/
│
├── apps/
│   ├── standalone/
│   │   ├── desktop/
│   │   └── ui/
│   │
│   └── future-integration/
│       └── integration-contract.md
│
├── packages/
│   ├── audio-ui/
│   ├── audio-presets/
│   ├── audio-protocol/
│   └── audio-components/
│
├── rust/
│   ├── audio-core/
│   ├── audio-dsp/
│   ├── audio-restoration/
│   ├── audio-effects/
│   ├── audio-analysis/
│   ├── audio-io/
│   ├── audio-engine/
│   └── audio-presets/
│
├── specifications/
│   ├── PRODUCT_SCOPE.md
│   ├── FEATURE_CATALOGUE.md
│   ├── PARAMETER_SCHEMA.json
│   ├── DSP_ARCHITECTURE.md
│   ├── UI_SPECIFICATION.md
│   ├── LICENCE_AUDIT.md
│   └── INTEGRATION_CONTRACT.md
│
└── tests/
    ├── dsp/
    ├── audio-quality/
    ├── performance/
    └── integration/
```

The key architectural principle is that the standalone desktop application is only one host for the audio engine. The future video editor is another host.

We should not build a separate audio engine for each host.

# **8. Future integration into Octavius Studio**

This is the second stage, and it should happen only after the standalone application has been independently validated.

The integration should look like this:

# **Octavius Studio**

Future product architecture

**Video Editor**

**Timeline**

**Video Preview**

**Captions**

**Editing Tools**

Open integrated audio workspace

## **Octavius Audio Lab**

Same product

Cleanup

Voice Enhancement

EQ

Mastering

Effects

Analysis

Same UI package, Rust engine, processing algorithms, presets and parameter definitions.

### **How it should behave inside the editor**

When the user selects an audio clip in the video timeline and opens Audio Lab:

1. The editor passes the selected audio source or an appropriate audio representation to Audio Lab.
2. Audio Lab opens with the relevant source loaded.
3. The user can access the same Basic and Advanced modes.
4. They can apply cleanup, enhancement, EQ, mastering and effects.
5. They can preview the processed result.
6. They can commit the processed audio as a new audio asset or non-destructive processing configuration.
7. The video editor receives the result and updates its media/timeline representation.

There must be no requirement to export a WAV manually, re-import it and manually synchronize it every time.

For the eventual integration, we need a proper contract covering:

- Source asset identity.
- Sample rate and channel layout.
- Timebase and clip duration.
- Processing configuration.
- Rendered output references.
- Non-destructive edit state.
- Versioning and undo/redo ownership.
- Progress and cancellation.
- Audio synchronization and latency.

The standalone application should already expose these capabilities through a stable engine interface.

**One important distinction:** We reuse the exact product and its components, but the desktop shell may differ. We should not force the standalone window-management code into the editor. The UI and engine should be host-independent, with lightweight adapters for each environment.

# **9. Development phases and completion gates**

I would establish five phases.

1. **Phase 0 — Product specification and architecture**

   First priority
   - Finalize product scope.
   - Complete GFXMentor Clean reference audit.
   - Catalogue Audacity capabilities.
   - Audit licences of individual implementations and dependencies.
   - Define all parameter schemas.
   - Define the Rust engine architecture.
   - Define standalone UI and engine communication.
   - Establish audio-quality benchmarks.

   **Exit condition:** An implementation-ready technical specification.
2. **Phase 1 — Standalone application foundation**
   - Create independent project.
   - Establish Rust audio engine.
   - Implement media import and playback.
   - Establish waveform and spectrum rendering.
   - Build Basic and Advanced UI.
   - Implement preset/configuration management.
   - Establish native processing and export.

   **Exit condition:** A working standalone application with a functional end-to-end processing pipeline.
3. **Phase 2 — Complete audio-processing capabilities**
   - Implement restoration.
   - Implement voice enhancement.
   - Implement EQ.
   - Implement dynamics.
   - Implement creative effects.
   - Implement analysis tools.
   - Complete presets and parameter controls.

   **Exit condition:** All agreed features work, are tested and have validated processing results.
4. **Phase 3 — Standalone product validation**
   - Audio-quality testing.
   - Performance and memory testing.
   - Long-recording stability.
   - Export verification.
   - Regression testing.
   - Basic/Advanced state consistency.
   - Cross-platform compatibility where targeted.

   **Exit condition:** The standalone application is stable and independently usable.
5. **Phase 4 — Octavius Studio integration**
   - Package reusable UI components.
   - Integrate the same Rust engine.
   - Implement editor-to-Audio-Lab communication.
   - Connect selected timeline audio.
   - Implement preview and commit workflows.
   - Connect rendering/export.
   - Verify synchronization and undo/redo boundaries.

   **Exit condition:** The standalone product's capabilities are available inside the video editor without maintaining a second implementation.

# **10. What makes this project appropriate and technically worthwhile?**

I consider this a sound architectural decision, provided we enforce a few conditions.

| Consideration                                        | Assessment                                                  |
| ---------------------------------------------------- | ----------------------------------------------------------- |
| Independent development                              | Highly appropriate                                          |
| Rust-native DSP                                      | Appropriate for the existing engineering direction          |
| Reusing UI components                                | Essential                                                   |
| Reusing the same processing engine                   | Essential                                                   |
| Basic/Advanced architecture                          | Appropriate                                                 |
| Audacity as a capability reference                   | Appropriate                                                 |
| Blindly copying Audacity GPL code                    | Not appropriate without accepting the licensing obligations |
| Duplicating the engine during integration            | Not appropriate                                             |
| Integrating before standalone validation             | Not recommended                                             |
| Maintaining two independent applications permanently | Unnecessary                                                 |

There are three engineering risks we must explicitly manage.

**1. Real-time versus offline processing**

Some algorithms can run in real time, while others need lookahead, longer analysis windows or offline processing. The application must support both rather than promising that every effect works identically in live preview.

**2. Audio quality**

We cannot judge success by whether a button produces sound. We need objective and subjective validation: noise reduction artefacts, transient preservation, frequency response, loudness accuracy, clipping, latency and output integrity.

**3. Integration independence**

The Audio Lab must not assume that Octavius Studio exists. It should have its own media lifecycle, state management, presets, file handling and export functionality.

# **11. Final project definition**

This is the definition I would freeze as the product's governing statement.

Proposed product charter

# **Octavius Audio Lab**

**Product category:** Standalone professional audio processing and restoration software.

**Primary objective:** Develop a comprehensive, Rust-powered audio application that combines accessible voice-cleanup workflows inspired by GFXMentor Clean with the broader audio-processing capabilities of Audacity and additional original Octavius capabilities.

**Development model:** Independent development, independent testing, independent packaging and independent operation.

**Technology:** Rust-native audio processing engine, TypeScript/React interface and a standalone desktop shell.

**User experience:** Basic Mode for simplified workflows and Advanced Mode for detailed audio engineering.

**Core capabilities:** Audio restoration, voice enhancement, equalization, dynamics processing, creative effects, mastering, audio analysis, recording, editing and export.

**Future destination:** Integration of the exact same Audio Lab product into Octavius Studio as a native audio-processing workspace.

**Non-negotiable architectural requirement:** The standalone application and the integrated application must share the same processing engine, feature definitions, presets and reusable interface components. No duplicate implementation.

## **12. Definition of done**

Before integration is authorized, all of these must be true:

- The application launches independently.
- Audio can be imported and recorded.
- Basic and Advanced modes work.
- All agreed processing features are implemented.
- All exposed numerical controls have documented parameter definitions.
- Presets can be saved, loaded, modified and deleted.
- Processing can be previewed and exported.
- Original source audio remains recoverable.
- Audio output passes quality and correctness tests.
- Processing performance and memory usage are measured.
- The UI and engine have a documented integration contract.
- The application works without Octavius Studio installed.

**The last point is particularly important:** We should be able to hand someone the standalone Audio Lab application and have them use it without knowing that Octavius Studio even exists.

That is the product we are manufacturing first. Once it is finished, we bring that same product into Octavius Studio.

**No direct video-editor integration work should begin until the standalone product has passed its validation gate.**