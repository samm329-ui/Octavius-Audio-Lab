# Octavius Audio Lab — Audacity Deep Audit (file-by-file, line-referenced)

Source: `Assests/audacity-master/audacity-master/` (Audacity 4.1.0). Companion: `AUDACITY_AUDIT.md` (subsystem narrative). Machine-readable evidence for every claim in this document: `docs/audit-data/file_inventory.csv` (one row per file in the tree).

## 0. Method and strict rules applied

1. Every file in the tree was visited by script (no sampling). Counts below are computed, not estimated.
2. For every `.cpp/.h/.mm/.inl/.hpp/.c/.qml/.ny` file the script extracted, with line numbers: `#include` directives, `class`/`struct` definitions with base lists, `EffectParameter` declarations with their full `{...}` blocks, and `TODO/FIXME/HACK/XXX` markers.
3. Every `#include` was resolved against a basename index of the whole tree and classified: resolved-in-tree / external-wx / external-qt / external-std / UNRESOLVED (see §4).
4. No semantic claim is made from heuristics alone: function-level behaviour quoted in `AUDACITY_AUDIT.md` is the narrative layer; this document is the evidence layer. Where the two disagree, §6 lists the correction.
5. Honest limit: ~721389 lines across 3966 source files were machine-extracted exhaustively; they were not hand-read line by line by a human. Any statement below can be re-checked at the cited `path:line` in under a minute.

## 1. Totals (computed over the whole tree)

- Source files parsed (cpp/h/mm/inl/hpp/c/qml/ny): **3966**; total lines: **721389**; class/struct definitions extracted: **5921**; `EffectParameter` declarations: **112**; TODO/FIXME/HACK/XXX markers: **426**.

| Extension | Files | Lines |
|---|---|---|
| `.c` | 16 | 6100 |
| `.cpp` | 1677 | 456265 |
| `.h` | 1827 | 190518 |
| `.inl` | 14 | 3054 |
| `.mm` | 11 | 2452 |
| `.ny` | 28 | 3491 |
| `.qml` | 393 | 59509 |

### 1.1 Largest source files

| File | Lines |
|---|---|
| `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-9.0.0-single-header.h` | 5360 |
| `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-8.0.0-single-header.h` | 5289 |
| `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-4.2.4-single-header.h` | 5219 |
| `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-3.4.8-single-header.h` | 5150 |
| `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-7.0.0-single-header.h` | 5098 |
| `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-6.0.0-single-header.h` | 4953 |
| `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-2.3.6-single-header.h` | 4870 |
| `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-5.0.1-single-header.h` | 4618 |
| `au3/libraries/au3-theme/ThemeAsCeeCode.h` | 4421 |
| `au3/libraries/au3-wave-track/WaveTrack.cpp` | 3776 |
| `au3/libraries/au3-audio-io/AudioIO.cpp` | 3656 |
| `au3/libraries/au3-string-utils/3party/fast_float.h` | 3086 |
| `au3/libraries/au3-project-file-io/ProjectFileIO.cpp` | 2912 |
| `au3/src/AdornedRulerPanel.cpp` | 2910 |
| `au3/libraries/au3-nyquist-effects/NyquistBase.cpp` | 2791 |
| `au3/src/AudacityApp.cpp` | 2730 |
| `au3/libraries/au3-shuttlegui/ShuttleGui.cpp` | 2674 |
| `au3/src/tracks/labeltrack/ui/LabelTrackView.cpp` | 2383 |
| `src/trackedit/internal/trackeditactionscontroller.cpp` | 2268 |
| `au3/src/widgets/KeyView.cpp` | 2159 |
| `src/trackedit/internal/au3/au3tracksinteraction.cpp` | 2114 |
| `src/trackedit/tests/au3clipsinteraction_tests.cpp` | 2108 |
| `src/trackedit/tests/au3tracksinteraction_tests.cpp` | 2103 |
| `au3/src/widgets/MeterPanel.cpp` | 2080 |
| `au3/libraries/au3-wave-track/WaveClip.cpp` | 2046 |

### 1.2 Per-area totals (au3 libraries broken out per library)

| Area | Files | Lines | Classes | EffectParams | Unresolved includes |
|---|---|---|---|---|---|
| `au3/crashreporter` | 2 | 523 | 1 | 0 | 7 |
| `au3/include` | 1 | 66 | 0 | 0 | 0 |
| `au3/libraries/au3-audacity-application-logic` | 3 | 275 | 4 | 0 | 0 |
| `au3/libraries/au3-audio-devices` | 11 | 3165 | 26 | 0 | 14 |
| `au3/libraries/au3-audio-graph` | 10 | 686 | 11 | 0 | 0 |
| `au3/libraries/au3-audio-io` | 15 | 5961 | 54 | 0 | 7 |
| `au3/libraries/au3-audio-unit` | 10 | 2950 | 29 | 0 | 5 |
| `au3/libraries/au3-basic-ui` | 3 | 725 | 9 | 0 | 8 |
| `au3/libraries/au3-breakpad-configurer` | 6 | 496 | 3 | 0 | 4 |
| `au3/libraries/au3-builtin-effects` | 54 | 10142 | 74 | 62 | 7 |
| `au3/libraries/au3-channel` | 2 | 671 | 10 | 0 | 0 |
| `au3/libraries/au3-clip-processing` | 44 | 2526 | 41 | 0 | 3 |
| `au3/libraries/au3-cloud-audiocom` | 41 | 12121 | 109 | 0 | 16 |
| `au3/libraries/au3-command-parameters` | 6 | 1099 | 9 | 0 | 0 |
| `au3/libraries/au3-components` | 11 | 1964 | 28 | 0 | 1 |
| `au3/libraries/au3-concurrency` | 3 | 137 | 5 | 0 | 0 |
| `au3/libraries/au3-crashpad-configurer` | 3 | 140 | 1 | 0 | 3 |
| `au3/libraries/au3-crypto` | 3 | 288 | 1 | 0 | 1 |
| `au3/libraries/au3-dynamic-range-processor` | 23 | 2141 | 22 | 0 | 3 |
| `au3/libraries/au3-effects` | 22 | 3381 | 53 | 0 | 0 |
| `au3/libraries/au3-exceptions` | 6 | 550 | 5 | 0 | 0 |
| `au3/libraries/au3-export-ui` | 2 | 36 | 2 | 0 | 0 |
| `au3/libraries/au3-fft` | 12 | 2815 | 15 | 0 | 6 |
| `au3/libraries/au3-file-formats` | 5 | 723 | 8 | 0 | 2 |
| `au3/libraries/au3-files` | 15 | 2261 | 21 | 0 | 11 |
| `au3/libraries/au3-graphics` | 6 | 970 | 8 | 0 | 0 |
| `au3/libraries/au3-import-export` | 32 | 3597 | 94 | 0 | 5 |
| `au3/libraries/au3-ipc` | 10 | 759 | 14 | 0 | 8 |
| `au3/libraries/au3-label-track` | 4 | 1821 | 17 | 0 | 1 |
| `au3/libraries/au3-ladspa` | 7 | 2011 | 6 | 0 | 1 |
| `au3/libraries/au3-lv2` | 24 | 3938 | 42 | 0 | 32 |
| `au3/libraries/au3-math` | 24 | 3733 | 16 | 0 | 17 |
| `au3/libraries/au3-menus` | 13 | 3995 | 69 | 0 | 0 |
| `au3/libraries/au3-mixer` | 20 | 4493 | 50 | 0 | 3 |
| `au3/libraries/au3-module-manager` | 20 | 4014 | 38 | 0 | 0 |
| `au3/libraries/au3-musehub` | 7 | 403 | 3 | 0 | 4 |
| `au3/libraries/au3-network-manager` | 28 | 4364 | 52 | 0 | 2 |
| `au3/libraries/au3-note-track` | 5 | 2700 | 20 | 0 | 14 |
| `au3/libraries/au3-numeric-formats` | 23 | 3375 | 39 | 0 | 1 |
| `au3/libraries/au3-nyquist-effects` | 4 | 3465 | 19 | 0 | 1 |
| `au3/libraries/au3-playable-track` | 2 | 275 | 3 | 0 | 0 |
| `au3/libraries/au3-preference-pages` | 4 | 482 | 18 | 0 | 0 |
| `au3/libraries/au3-preferences` | 7 | 1897 | 31 | 0 | 2 |
| `au3/libraries/au3-project` | 6 | 885 | 18 | 0 | 0 |
| `au3/libraries/au3-project-file-io` | 11 | 6377 | 41 | 0 | 7 |
| `au3/libraries/au3-project-history` | 4 | 840 | 12 | 0 | 0 |
| `au3/libraries/au3-project-rate` | 6 | 217 | 3 | 0 | 0 |
| `au3/libraries/au3-realtime-effects` | 8 | 2329 | 34 | 0 | 0 |
| `au3/libraries/au3-registries` | 7 | 2779 | 51 | 0 | 4 |
| `au3/libraries/au3-sample-track` | 2 | 134 | 3 | 0 | 0 |
| `au3/libraries/au3-screen-geometry` | 2 | 310 | 3 | 0 | 0 |
| `au3/libraries/au3-sentry-reporting` | 7 | 769 | 8 | 0 | 3 |
| `au3/libraries/au3-shuttlegui` | 4 | 3601 | 41 | 0 | 2 |
| `au3/libraries/au3-snapping` | 10 | 1379 | 24 | 0 | 1 |
| `au3/libraries/au3-sqlite-helpers` | 19 | 2569 | 30 | 0 | 7 |
| `au3/libraries/au3-string-utils` | 21 | 5711 | 17 | 0 | 8 |
| `au3/libraries/au3-strings` | 13 | 1829 | 19 | 0 | 3 |
| `au3/libraries/au3-tags` | 2 | 697 | 11 | 0 | 0 |
| `au3/libraries/au3-theme` | 4 | 5054 | 3 | 0 | 2 |
| `au3/libraries/au3-theme-resources` | 6 | 129 | 0 | 0 | 8 |
| `au3/libraries/au3-time-and-pitch` | 41 | 3974 | 33 | 0 | 10 |
| `au3/libraries/au3-time-frequency-selection` | 6 | 1189 | 13 | 0 | 1 |
| `au3/libraries/au3-time-track` | 2 | 533 | 5 | 0 | 0 |
| `au3/libraries/au3-track` | 12 | 3599 | 44 | 0 | 2 |
| `au3/libraries/au3-track-selection` | 2 | 284 | 6 | 0 | 0 |
| `au3/libraries/au3-transactions` | 2 | 129 | 5 | 0 | 0 |
| `au3/libraries/au3-url-schemes` | 4 | 279 | 3 | 0 | 1 |
| `au3/libraries/au3-utility` | 48 | 5673 | 119 | 0 | 8 |
| `au3/libraries/au3-uuid` | 2 | 359 | 1 | 0 | 0 |
| `au3/libraries/au3-viewport` | 2 | 1024 | 6 | 0 | 0 |
| `au3/libraries/au3-vst` | 9 | 3781 | 24 | 0 | 5 |
| `au3/libraries/au3-vst3` | 21 | 5496 | 55 | 0 | 45 |
| `au3/libraries/au3-wave-track` | 20 | 12119 | 78 | 0 | 7 |
| `au3/libraries/au3-wave-track-fft` | 2 | 130 | 3 | 0 | 0 |
| `au3/libraries/au3-wave-track-paint` | 13 | 2801 | 37 | 0 | 1 |
| `au3/libraries/au3-wave-track-settings` | 2 | 352 | 6 | 0 | 0 |
| `au3/libraries/au3-wx-init` | 34 | 6218 | 51 | 0 | 9 |
| `au3/libraries/au3-wx-wrappers` | 20 | 4359 | 26 | 0 | 6 |
| `au3/libraries/au3-xml` | 10 | 2138 | 18 | 0 | 2 |
| `au3/linux` | 1 | 62 | 1 | 0 | 4 |
| `au3/mac` | 1 | 56 | 0 | 0 | 3 |
| `au3/modules` | 172 | 69438 | 370 | 0 | 111 |
| `au3/src` | 739 | 175114 | 1864 | 0 | 382 |
| `au3/tests` | 14 | 864 | 11 | 0 | 7 |
| `buildscripts` | 1 | 62 | 1 | 0 | 4 |
| `share` | 28 | 3491 | 0 | 0 | 0 |
| `src` | 2058 | 275402 | 1742 | 50 | 2324 |
| `thirdparty` | 15 | 4720 | 1 | 0 | 61 |

## 2. Include classification (whole tree)

| Class | Count |
|---|---|
| UNRESOLVED | 3227 |
| external-other | 152 |
| external-qt | 710 |
| external-std | 2584 |
| external-wx | 1733 |
| resolved-in-tree | 11779 |

## 3. Effects deep-dive — every AU4 builtin_collection folder

For each folder: files, classes defined (path:line), and every `EffectParameter` declaration extracted verbatim (condensed whitespace), with path:line. This is the parameter source of truth for the TRD preset/schema work.

### 3.amplify
- `src/effects/builtin_collection/amplify/AmplifyView.qml` — 94 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/amplify/amplifyeffect.cpp` — 238 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/amplify/amplifyeffect.h` — 93 lines, 2 classes, 2 params, 0 unresolved includes
  - class `AmplifyEffect` : public StatefulPerTrackEffect — `src/effects/builtin_collection/amplify/amplifyeffect.h:11`
  - class `BUILTIN_EFFECTS_API` — `src/effects/builtin_collection/amplify/amplifyeffect.h:66`
  - param `Ratio` = {&AmplifyEffect::mRatio, L"Ratio", 0.9f, 0.003162f, 316.227766f, 1.0f} — `src/effects/builtin_collection/amplify/amplifyeffect.h:86`
  - param `Clipping` = {&AmplifyEffect::mCanClip, L"AllowClipping", false, false, true, 1} — `src/effects/builtin_collection/amplify/amplifyeffect.h:89`
- `src/effects/builtin_collection/amplify/amplifyviewmodel.cpp` — 152 lines, 0 classes, 0 params, 2 unresolved includes
- `src/effects/builtin_collection/amplify/amplifyviewmodel.h` — 78 lines, 3 classes, 0 params, 0 unresolved includes
  - class `AmplifyEffect` — `src/effects/builtin_collection/amplify/amplifyviewmodel.h:9`
  - class `AmplifyViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/amplify/amplifyviewmodel.h:10`
  - class `AmplifyViewModelFactory` : public EffectViewModelFactory<AmplifyViewModel> — `src/effects/builtin_collection/amplify/amplifyviewmodel.h:75`

### 3.autoduck
- `src/effects/builtin_collection/autoduck/AutoDuckGraph.qml` — 277 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/autoduck/AutoDuckView.qml` — 375 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/autoduck/autoduckeffect.cpp` — 427 lines, 1 classes, 0 params, 0 unresolved includes
  - class `AutoDuckRegion` — `src/effects/builtin_collection/autoduck/autoduckeffect.cpp:54`
- `src/effects/builtin_collection/autoduck/autoduckeffect.h` — 111 lines, 4 classes, 7 params, 0 unresolved includes
  - class `WaveChannel` — `src/effects/builtin_collection/autoduck/autoduckeffect.h:24`
  - class `WaveTrack` — `src/effects/builtin_collection/autoduck/autoduckeffect.h:25`
  - class `AutoDuckEffect` : public StatefulEffect — `src/effects/builtin_collection/autoduck/autoduckeffect.h:28`
  - class `ControlTrackCandidate` — `src/effects/builtin_collection/autoduck/autoduckeffect.h:59`
  - param `DuckAmountDb` = {&AutoDuckEffect::mDuckAmountDb, L"DuckAmountDb", -12.0, -24.0, 0.0, 1} — `src/effects/builtin_collection/autoduck/autoduckeffect.h:89`
  - param `InnerFadeDownLen` = {&AutoDuckEffect::mInnerFadeDownLen, L"InnerFadeDownLen", 0.0, 0.0, 3.0, 1} — `src/effects/builtin_collection/autoduck/autoduckeffect.h:92`
  - param `InnerFadeUpLen` = {&AutoDuckEffect::mInnerFadeUpLen, L"InnerFadeUpLen", 0.0, 0.0, 3.0, 1} — `src/effects/builtin_collection/autoduck/autoduckeffect.h:95`
  - param `OuterFadeDownLen` = {&AutoDuckEffect::mOuterFadeDownLen, L"OuterFadeDownLen", 0.5, 0.0, 3.0, 1} — `src/effects/builtin_collection/autoduck/autoduckeffect.h:98`
  - param `OuterFadeUpLen` = {&AutoDuckEffect::mOuterFadeUpLen, L"OuterFadeUpLen", 0.5, 0.0, 3.0, 1} — `src/effects/builtin_collection/autoduck/autoduckeffect.h:101`
  - param `ThresholdDb` = {&AutoDuckEffect::mThresholdDb, L"ThresholdDb", -30.0, -100.0, 0.0, 1} — `src/effects/builtin_collection/autoduck/autoduckeffect.h:104`
  - param `MaximumPause` = {&AutoDuckEffect::mMaximumPause, L"MaximumPause", 1.0, 0.0, DBL_MAX, 1} — `src/effects/builtin_collection/autoduck/autoduckeffect.h:107`
- `src/effects/builtin_collection/autoduck/autoduckviewmodel.cpp` — 203 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/autoduck/autoduckviewmodel.h` — 87 lines, 3 classes, 0 params, 0 unresolved includes
  - class `AutoDuckEffect` — `src/effects/builtin_collection/autoduck/autoduckviewmodel.h:12`
  - class `AutoDuckViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/autoduck/autoduckviewmodel.h:17`
  - class `AutoDuckViewModelFactory` : public EffectViewModelFactory<AutoDuckViewModel> — `src/effects/builtin_collection/autoduck/autoduckviewmodel.h:84`

### 3.basstreble
- `src/effects/builtin_collection/basstreble/BassTrebleView.qml` — 188 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/basstreble/basstrebleeffect.cpp` — 23 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/basstreble/basstrebleeffect.h` — 24 lines, 1 classes, 0 params, 0 unresolved includes
  - class `BassTrebleEffect` : public BassTrebleBase — `src/effects/builtin_collection/basstreble/basstrebleeffect.h:9`
- `src/effects/builtin_collection/basstreble/basstrebleviewmodel.cpp` — 192 lines, 0 classes, 0 params, 2 unresolved includes
- `src/effects/builtin_collection/basstreble/basstrebleviewmodel.h` — 49 lines, 4 classes, 0 params, 0 unresolved includes
  - class `BassTrebleSettings` — `src/effects/builtin_collection/basstreble/basstrebleviewmodel.h:5`
  - class `BassTrebleEffect` — `src/effects/builtin_collection/basstreble/basstrebleviewmodel.h:8`
  - class `BassTrebleViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/basstreble/basstrebleviewmodel.h:9`
  - class `BassTrebleViewModelFactory` : public EffectViewModelFactory<BassTrebleViewModel> — `src/effects/builtin_collection/basstreble/basstrebleviewmodel.h:46`

### 3.builtineffectscollectionmodule.cpp
- `src/effects/builtin_collection/builtineffectscollectionmodule.cpp` — 88 lines, 0 classes, 0 params, 0 unresolved includes

### 3.builtineffectscollectionmodule.h
- `src/effects/builtin_collection/builtineffectscollectionmodule.h` — 42 lines, 3 classes, 0 params, 1 unresolved includes
  - class `BuiltinCollectionLoader` — `src/effects/builtin_collection/builtineffectscollectionmodule.h:12`
  - class `BuiltinEffectsCollectionModule` : public muse::modularity::IModuleSetup — `src/effects/builtin_collection/builtineffectscollectionmodule.h:14`
  - class `BuiltinEffectsCollectionContext` : public muse::modularity::IContextSetup — `src/effects/builtin_collection/builtineffectscollectionmodule.h:33`

### 3.changepitch
- `src/effects/builtin_collection/changepitch/ChangePitchView.qml` — 460 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/changepitch/changepitcheffect.cpp` — 24 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/changepitch/changepitcheffect.h` — 53 lines, 1 classes, 0 params, 0 unresolved includes
  - class `ChangePitchEffect` : public ChangePitchBase — `src/effects/builtin_collection/changepitch/changepitcheffect.h:9`
- `src/effects/builtin_collection/changepitch/changepitchviewmodel.cpp` — 729 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/changepitch/changepitchviewmodel.h` — 146 lines, 3 classes, 0 params, 0 unresolved includes
  - class `ChangePitchEffect` — `src/effects/builtin_collection/changepitch/changepitchviewmodel.h:9`
  - class `ChangePitchViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/changepitch/changepitchviewmodel.h:10`
  - class `ChangePitchViewModelFactory` : public EffectViewModelFactory<ChangePitchViewModel> — `src/effects/builtin_collection/changepitch/changepitchviewmodel.h:143`

### 3.clickremoval
- `src/effects/builtin_collection/clickremoval/ClickRemovalView.qml` — 74 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/clickremoval/clickremovaleffect.cpp` — 264 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/clickremoval/clickremovaleffect.h` — 76 lines, 3 classes, 2 params, 0 unresolved includes
  - class `Envelope` — `src/effects/builtin_collection/clickremoval/clickremovaleffect.h:19`
  - class `WaveChannel` — `src/effects/builtin_collection/clickremoval/clickremovaleffect.h:20`
  - class `ClickRemovalEffect` : public StatefulEffect — `src/effects/builtin_collection/clickremoval/clickremovaleffect.h:23`
  - param `Threshold` = {&ClickRemovalEffect::mThresholdLevel, L"Threshold", 200, 0, 900, 10} — `src/effects/builtin_collection/clickremoval/clickremovaleffect.h:69`
  - param `Width` = {&ClickRemovalEffect::mClickWidth, L"Width", 20, 0, 40, 10} — `src/effects/builtin_collection/clickremoval/clickremovaleffect.h:72`
- `src/effects/builtin_collection/clickremoval/clickremovalviewmodel.cpp` — 106 lines, 0 classes, 0 params, 2 unresolved includes
- `src/effects/builtin_collection/clickremoval/clickremovalviewmodel.h` — 62 lines, 3 classes, 0 params, 0 unresolved includes
  - class `ClickRemovalEffect` — `src/effects/builtin_collection/clickremoval/clickremovalviewmodel.h:9`
  - class `ClickRemovalViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/clickremoval/clickremovalviewmodel.h:10`
  - class `ClickRemovalViewModelFactory` : public EffectViewModelFactory<ClickRemovalViewModel> — `src/effects/builtin_collection/clickremoval/clickremovalviewmodel.h:59`

### 3.common
- `src/effects/builtin_collection/common/builtineffectsettingmodel.cpp` — 52 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/common/builtineffectsettingmodel.h` — 85 lines, 2 classes, 0 params, 2 unresolved includes
  - class `BuiltinEffectSettingModel` : public QObject, public muse::async::Asyncable, public muse::Contextable, — `src/effects/builtin_collection/common/builtineffectsettingmodel.h:15`
  - class `AbstractSettingSpecModelFactory` : public QObject — `src/effects/builtin_collection/common/builtineffectsettingmodel.h:65`
- `src/effects/builtin_collection/common/generatoreffect.cpp` — 59 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/common/generatoreffect.h` — 31 lines, 2 classes, 0 params, 0 unresolved includes
  - class `EffectSettings` — `src/effects/builtin_collection/common/generatoreffect.h:8`
  - class `GeneratorEffect` — `src/effects/builtin_collection/common/generatoreffect.h:11`
- `src/effects/builtin_collection/common/generatoreffectmodel.cpp` — 111 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/common/generatoreffectmodel.h` — 73 lines, 3 classes, 0 params, 0 unresolved includes
  - class `GeneratorEffect` — `src/effects/builtin_collection/common/generatoreffectmodel.h:12`
  - class `ToneEffect` — `src/effects/builtin_collection/common/generatoreffectmodel.h:13`
  - class `GeneratorEffectModel` : public BuiltinEffectModel — `src/effects/builtin_collection/common/generatoreffectmodel.h:15`
- `src/effects/builtin_collection/common/measureunits.h` — 135 lines, 1 classes, 0 params, 1 unresolved includes
  - class `Unit` — `src/effects/builtin_collection/common/measureunits.h:15`
- `src/effects/builtin_collection/common/params.h` — 26 lines, 1 classes, 0 params, 1 unresolved includes
  - class `Param` — `src/effects/builtin_collection/common/params.h:14`
- `src/effects/builtin_collection/common/settingaccess.h` — 57 lines, 1 classes, 0 params, 0 unresolved includes
  - class `SettingAccess` — `src/effects/builtin_collection/common/settingaccess.h:16`
- `src/effects/builtin_collection/common/settingspecmodel.h` — 104 lines, 3 classes, 0 params, 2 unresolved includes
  - class `SettingSpec` — `src/effects/builtin_collection/common/settingspecmodel.h:23`
  - class `SettingSpecModel` : public BuiltinEffectSettingModel — `src/effects/builtin_collection/common/settingspecmodel.h:38`
  - class `SettingSpecModelFactory` : public AbstractSettingSpecModelFactory — `src/effects/builtin_collection/common/settingspecmodel.h:80`
- `src/effects/builtin_collection/common/valuewarper/valuewarper.cpp` — 166 lines, 1 classes, 0 params, 2 unresolved includes
  - class `PassthroughTransformer` : public IValueTransformer — `src/effects/builtin_collection/common/valuewarper/valuewarper.cpp:14`
- `src/effects/builtin_collection/common/valuewarper/valuewarper.h` — 69 lines, 1 classes, 0 params, 0 unresolved includes
  - class `ValueWarper` : public QObject, public QQmlParserStatus — `src/effects/builtin_collection/common/valuewarper/valuewarper.h:18`
- `src/effects/builtin_collection/common/valuewarper/valuewarpertypes.h` — 17 lines, 1 classes, 0 params, 0 unresolved includes
  - class `IValueTransformer` — `src/effects/builtin_collection/common/valuewarper/valuewarpertypes.h:9`
- `src/effects/builtin_collection/common/valuewarper/warpingtransformer.cpp` — 72 lines, 2 classes, 0 params, 1 unresolved includes
  - class `Normalized` — `src/effects/builtin_collection/common/valuewarper/warpingtransformer.cpp:13`
  - class `Expanded` — `src/effects/builtin_collection/common/valuewarper/warpingtransformer.cpp:19`
- `src/effects/builtin_collection/common/valuewarper/warpingtransformer.h` — 23 lines, 1 classes, 0 params, 0 unresolved includes
  - class `WarpingTransformer` : public IValueTransformer — `src/effects/builtin_collection/common/valuewarper/warpingtransformer.h:9`

### 3.distortion
- `src/effects/builtin_collection/distortion/DistortionView.qml` — 145 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/distortion/distortioneffect.cpp` — 21 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/distortion/distortioneffect.h` — 39 lines, 1 classes, 0 params, 0 unresolved includes
  - class `DistortionEffect` : public DistortionBase — `src/effects/builtin_collection/distortion/distortioneffect.h:9`
- `src/effects/builtin_collection/distortion/distortionsettingspecs.cpp` — 115 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/distortion/distortionsettingspecs.h` — 19 lines, 1 classes, 0 params, 0 unresolved includes
  - class `DistortionSettingSpecs` — `src/effects/builtin_collection/distortion/distortionsettingspecs.h:12`
- `src/effects/builtin_collection/distortion/distortionviewmodel.cpp` — 100 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/distortion/distortionviewmodel.h` — 54 lines, 2 classes, 0 params, 0 unresolved includes
  - class `DistortionViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/distortion/distortionviewmodel.h:14`
  - class `DistortionViewModelFactory` : public EffectViewModelFactory<DistortionViewModel> — `src/effects/builtin_collection/distortion/distortionviewmodel.h:51`

### 3.dtmfgen
- `src/effects/builtin_collection/dtmfgen/DtmfView.qml` — 269 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dtmfgen/dtmfgenerator.cpp` — 450 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dtmfgen/dtmfgenerator.h` — 133 lines, 3 classes, 3 params, 0 unresolved includes
  - class `DtmfSettings` — `src/effects/builtin_collection/dtmfgen/dtmfgenerator.h:10`
  - class `DtmfGenerator` : public GeneratorEffect, public EffectWithSettings<DtmfSettings, PerTrackEffect> — `src/effects/builtin_collection/dtmfgen/dtmfgenerator.h:43`
  - class `Instance` : PerTrackEffect::Instance, EffectInstanceWithBlockSize — `src/effects/builtin_collection/dtmfgen/dtmfgenerator.h:68`
  - param `Sequence` = {&DtmfSettings::dtmfSequence, L"Sequence", DtmfSettings::DefaultSequence, "", "", ""} — `src/effects/builtin_collection/dtmfgen/dtmfgenerator.h:114`
  - param `DutyCycle` = {&DtmfSettings::dtmfDutyCycle, L"Duty Cycle", DtmfSettings::DefaultDutyCycle, DtmfSettings::DutyCycleMin, DtmfSettings::DutyCycleMax, 10.0} — `src/effects/builtin_collection/dtmfgen/dtmfgenerator.h:120`
  - param `Amplitude` = {&DtmfSettings::dtmfAmplitude, L"Amplitude", DtmfSettings::DefaultAmplitude, DtmfSettings::AmplitudeMin, DtmfSettings::AmplitudeMax, 1} — `src/effects/builtin_collection/dtmfgen/dtmfgenerator.h:126`
- `src/effects/builtin_collection/dtmfgen/dtmfviewmodel.cpp` — 122 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dtmfgen/dtmfviewmodel.h` — 54 lines, 2 classes, 0 params, 0 unresolved includes
  - class `DtmfViewModel` : public GeneratorEffectModel — `src/effects/builtin_collection/dtmfgen/dtmfviewmodel.h:9`
  - class `DtmfViewModelFactory` : public EffectViewModelFactory<DtmfViewModel> — `src/effects/builtin_collection/dtmfgen/dtmfviewmodel.h:51`

### 3.dynamics
- `src/effects/builtin_collection/dynamics/compressor/CompressionCurve.qml` — 42 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/compressor/CompressionCurvePainter.qml` — 37 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/compressor/CompressorView.qml` — 174 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/compressor/compressoreffect.cpp` — 97 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/compressor/compressoreffect.h` — 50 lines, 1 classes, 0 params, 0 unresolved includes
  - class `CompressorEffect` : public EffectWithSettings<CompressorSettings, PerTrackEffect> — `src/effects/builtin_collection/dynamics/compressor/compressoreffect.h:12`
- `src/effects/builtin_collection/dynamics/compressor/compressorsettingspecs.cpp` — 58 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/compressor/compressorsettingspecs.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `CompressorSettingSpecs` — `src/effects/builtin_collection/dynamics/compressor/compressorsettingspecs.h:12`
- `src/effects/builtin_collection/dynamics/compressor/compressorviewmodel.cpp` — 32 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/compressor/compressorviewmodel.h` — 28 lines, 2 classes, 0 params, 0 unresolved includes
  - class `CompressorViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/dynamics/compressor/compressorviewmodel.h:9`
  - class `CompressorViewModelFactory` : public EffectViewModelFactory<CompressorViewModel> — `src/effects/builtin_collection/dynamics/compressor/compressorviewmodel.h:25`
- `src/effects/builtin_collection/dynamics/dynamicseffectsmacros.h` — 17 lines, 0 classes, 1 params, 0 unresolved includes
  - param `paramName` = {\ &settingsName::paramName, \ WIDEN(#paramName), \ paramDefault, \ paramMin, \ paramMax, \ paramStep \} — `src/effects/builtin_collection/dynamics/dynamicseffectsmacros.h:8`
- `src/effects/builtin_collection/dynamics/limiter/LimiterView.qml` — 163 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/limiter/limitereffect.cpp` — 90 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/limiter/limitereffect.h` — 50 lines, 1 classes, 0 params, 0 unresolved includes
  - class `LimiterEffect` : public EffectWithSettings<LimiterSettings, PerTrackEffect> — `src/effects/builtin_collection/dynamics/limiter/limitereffect.h:14`
- `src/effects/builtin_collection/dynamics/limiter/limitersettingspecs.cpp` — 50 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/limiter/limitersettingspecs.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `LimiterSettingSpecs` — `src/effects/builtin_collection/dynamics/limiter/limitersettingspecs.h:12`
- `src/effects/builtin_collection/dynamics/limiter/limiterviewmodel.cpp` — 17 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/limiter/limiterviewmodel.h` — 23 lines, 2 classes, 0 params, 0 unresolved includes
  - class `LimiterViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/dynamics/limiter/limiterviewmodel.h:9`
  - class `LimiterViewModelFactory` : public EffectViewModelFactory<LimiterViewModel> — `src/effects/builtin_collection/dynamics/limiter/limiterviewmodel.h:20`
- `src/effects/builtin_collection/dynamics/timeline/ClipIndicator.qml` — 75 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/DynamicsPanel.qml` — 345 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/abstractdynamicseffectinstancemodel.cpp` — 36 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/abstractdynamicseffectinstancemodel.h` — 41 lines, 2 classes, 0 params, 1 unresolved includes
  - class `CompressorInstance` — `src/effects/builtin_collection/dynamics/timeline/abstractdynamicseffectinstancemodel.h:11`
  - class `AbstractDynamicsEffectInstanceModel` : public QObject, public muse::Contextable — `src/effects/builtin_collection/dynamics/timeline/abstractdynamicseffectinstancemodel.h:14`
- `src/effects/builtin_collection/dynamics/timeline/dynamicsplaystatemodel.cpp` — 33 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/dynamicsplaystatemodel.h` — 32 lines, 1 classes, 0 params, 2 unresolved includes
  - class `DynamicsPlayStateModel` : public QObject, public muse::async::Asyncable, public muse::Contextable — `src/effects/builtin_collection/dynamics/timeline/dynamicsplaystatemodel.h:15`
- `src/effects/builtin_collection/dynamics/timeline/dynamicstimeline.cpp` — 311 lines, 0 classes, 0 params, 2 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/dynamicstimeline.h` — 129 lines, 2 classes, 0 params, 2 unresolved includes
  - class `DynamicsTimeline` : public QQuickItem — `src/effects/builtin_collection/dynamics/timeline/dynamicstimeline.h:24`
  - class `SequenceData` — `src/effects/builtin_collection/dynamics/timeline/dynamicstimeline.h:83`
- `src/effects/builtin_collection/dynamics/timeline/dynamicstimelinetypes.h` — 14 lines, 1 classes, 0 params, 0 unresolved includes
  - class `DynamicsSample` — `src/effects/builtin_collection/dynamics/timeline/dynamicstimelinetypes.h:7`
- `src/effects/builtin_collection/dynamics/timeline/meters/DynamicsMeter.qml` — 60 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/meters/abstractdbmetermodel.cpp` — 80 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/meters/abstractdbmetermodel.h` — 49 lines, 1 classes, 0 params, 0 unresolved includes
  - class `AbstractDbMeterModel` : public AbstractDynamicsEffectInstanceModel — `src/effects/builtin_collection/dynamics/timeline/meters/abstractdbmetermodel.h:13`
- `src/effects/builtin_collection/dynamics/timeline/meters/compressiondbmetermodel.cpp` — 25 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/meters/compressiondbmetermodel.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `CompressionDbMeterModel` : public AbstractDbMeterModel — `src/effects/builtin_collection/dynamics/timeline/meters/compressiondbmetermodel.h:9`
- `src/effects/builtin_collection/dynamics/timeline/meters/outputdbmetermodel.cpp` — 39 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/meters/outputdbmetermodel.h` — 28 lines, 1 classes, 0 params, 0 unresolved includes
  - class `OutputDbMeterModel` : public AbstractDbMeterModel — `src/effects/builtin_collection/dynamics/timeline/meters/outputdbmetermodel.h:9`
- `src/effects/builtin_collection/dynamics/timeline/painters/abstractsequencepainter.cpp` — 10 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/painters/abstractsequencepainter.h` — 33 lines, 2 classes, 0 params, 0 unresolved includes
  - class `SequenceSample` — `src/effects/builtin_collection/dynamics/timeline/painters/abstractsequencepainter.h:11`
  - class `AbstractSequencePainter` — `src/effects/builtin_collection/dynamics/timeline/painters/abstractsequencepainter.h:18`
- `src/effects/builtin_collection/dynamics/timeline/painters/areasequencepainter.cpp` — 73 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/painters/areasequencepainter.h` — 22 lines, 1 classes, 0 params, 0 unresolved includes
  - class `AreaSequencePainter` : public AbstractSequencePainter — `src/effects/builtin_collection/dynamics/timeline/painters/areasequencepainter.h:9`
- `src/effects/builtin_collection/dynamics/timeline/painters/linesequencepainter.cpp` — 47 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/painters/linesequencepainter.h` — 21 lines, 1 classes, 0 params, 0 unresolved includes
  - class `LineSequencePainter` : public AbstractSequencePainter — `src/effects/builtin_collection/dynamics/timeline/painters/linesequencepainter.h:9`
- `src/effects/builtin_collection/dynamics/timeline/stopwatch.cpp` — 74 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/stopwatch.h` — 51 lines, 1 classes, 0 params, 0 unresolved includes
  - class `Stopwatch` : public QObject — `src/effects/builtin_collection/dynamics/timeline/stopwatch.h:14`
- `src/effects/builtin_collection/dynamics/timeline/timelinesourcemodel.cpp` — 128 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/dynamics/timeline/timelinesourcemodel.h` — 52 lines, 2 classes, 0 params, 0 unresolved includes
  - class `QTimer` — `src/effects/builtin_collection/dynamics/timeline/timelinesourcemodel.h:15`
  - class `TimelineSourceModel` : public AbstractDynamicsEffectInstanceModel — `src/effects/builtin_collection/dynamics/timeline/timelinesourcemodel.h:18`

### 3.echo
- `src/effects/builtin_collection/echo/EchoView.qml` — 88 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/echo/echoeffect.cpp` — 21 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/echo/echoeffect.h` — 22 lines, 1 classes, 0 params, 0 unresolved includes
  - class `EchoEffect` : public EchoBase — `src/effects/builtin_collection/echo/echoeffect.h:9`
- `src/effects/builtin_collection/echo/echosettingspecs.cpp` — 25 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/echo/echosettingspecs.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `EchoSettingSpecs` — `src/effects/builtin_collection/echo/echosettingspecs.h:12`

### 3.equalization_common
- `src/effects/builtin_collection/equalization_common/equalizationenvelopeutils.cpp` — 85 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/equalization_common/equalizationenvelopeutils.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `EqualizationFilter` — `src/effects/builtin_collection/equalization_common/equalizationenvelopeutils.h:6`

### 3.fade
- `src/effects/builtin_collection/fade/fadeeffect.cpp` — 97 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/fade/fadeeffect.h` — 55 lines, 3 classes, 0 params, 0 unresolved includes
  - class `FadeEffectBase` : public StatefulPerTrackEffect — `src/effects/builtin_collection/fade/fadeeffect.h:6`
  - class `FadeInEffect` : public FadeEffectBase — `src/effects/builtin_collection/fade/fadeeffect.h:32`
  - class `FadeOutEffect` : public FadeEffectBase — `src/effects/builtin_collection/fade/fadeeffect.h:44`

### 3.filtercurveeq
- `src/effects/builtin_collection/filtercurveeq/FilterCurveEqTooltip.qml` — 96 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/filtercurveeq/FilterCurveEqView.qml` — 326 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/filtercurveeq/filtercurveeq.cpp` — 25 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/filtercurveeq/filtercurveeq.h` — 20 lines, 1 classes, 0 params, 0 unresolved includes
  - class `FilterCurveEq` : public EqualizationBase — `src/effects/builtin_collection/filtercurveeq/filtercurveeq.h:9`
- `src/effects/builtin_collection/filtercurveeq/filtercurveeqviewmodel.cpp` — 292 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/filtercurveeq/filtercurveeqviewmodel.h` — 89 lines, 4 classes, 0 params, 0 unresolved includes
  - class `FilterCurveEq` — `src/effects/builtin_collection/filtercurveeq/filtercurveeqviewmodel.h:13`
  - class `FilterCurveEqViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/filtercurveeq/filtercurveeqviewmodel.h:15`
  - class `LabelAndPos` — `src/effects/builtin_collection/filtercurveeq/filtercurveeqviewmodel.h:71`
  - class `FilterCurveEqViewModelFactory` : public EffectViewModelFactory<FilterCurveEqViewModel> — `src/effects/builtin_collection/filtercurveeq/filtercurveeqviewmodel.h:86`
- `src/effects/builtin_collection/filtercurveeq/filtercurvemodel.cpp` — 166 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/filtercurveeq/filtercurvemodel.h` — 51 lines, 2 classes, 0 params, 0 unresolved includes
  - class `FilterCurveEq` — `src/effects/builtin_collection/filtercurveeq/filtercurvemodel.h:13`
  - class `FilterCurveModel` : public QObject — `src/effects/builtin_collection/filtercurveeq/filtercurvemodel.h:15`

### 3.graphiceq
- `src/effects/builtin_collection/graphiceq/GraphicEqBoard.qml` — 216 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/graphiceq/GraphicEqFader.qml` — 145 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/graphiceq/GraphicEqFaderHandle.qml` — 21 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/graphiceq/GraphicEqGridLines.qml` — 63 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/graphiceq/GraphicEqView.qml` — 103 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/graphiceq/equalizationbandsliders.cpp` — 468 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/graphiceq/equalizationbandsliders.h` — 65 lines, 1 classes, 0 params, 0 unresolved includes
  - class `EqualizationBandSliders` — `src/effects/builtin_collection/graphiceq/equalizationbandsliders.h:25`
- `src/effects/builtin_collection/graphiceq/graphiceq.cpp` — 25 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/graphiceq/graphiceq.h` — 20 lines, 1 classes, 0 params, 0 unresolved includes
  - class `GraphicEq` : public EqualizationBase — `src/effects/builtin_collection/graphiceq/graphiceq.h:9`
- `src/effects/builtin_collection/graphiceq/graphiceqbandsmodel.cpp` — 148 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/graphiceq/graphiceqbandsmodel.h` — 45 lines, 2 classes, 0 params, 0 unresolved includes
  - class `GraphicEq` — `src/effects/builtin_collection/graphiceq/graphiceqbandsmodel.h:11`
  - class `GraphicEqBandsModel` : public QAbstractListModel — `src/effects/builtin_collection/graphiceq/graphiceqbandsmodel.h:13`
- `src/effects/builtin_collection/graphiceq/graphiceqviewmodel.cpp` — 37 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/graphiceq/graphiceqviewmodel.h` — 38 lines, 4 classes, 0 params, 0 unresolved includes
  - class `GraphicEq` — `src/effects/builtin_collection/graphiceq/graphiceqviewmodel.h:10`
  - class `GraphicEqBandsModel` — `src/effects/builtin_collection/graphiceq/graphiceqviewmodel.h:11`
  - class `GraphicEqViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/graphiceq/graphiceqviewmodel.h:12`
  - class `GraphicEqViewModelFactory` : public EffectViewModelFactory<GraphicEqViewModel> — `src/effects/builtin_collection/graphiceq/graphiceqviewmodel.h:35`

### 3.internal
- `src/effects/builtin_collection/internal/builtincollectionloader.cpp` — 233 lines, 0 classes, 0 params, 2 unresolved includes
- `src/effects/builtin_collection/internal/builtincollectionloader.h` — 21 lines, 1 classes, 0 params, 1 unresolved includes
  - class `BuiltinCollectionLoader` : public muse::Contextable — `src/effects/builtin_collection/internal/builtincollectionloader.h:10`
- `src/effects/builtin_collection/internal/builtinviewlauncher.cpp` — 16 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/internal/builtinviewlauncher.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `BuiltinViewLauncher` : public AbstractViewLauncher — `src/effects/builtin_collection/internal/builtinviewlauncher.h:9`

### 3.invert
- `src/effects/builtin_collection/invert/inverteffect.cpp` — 69 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/invert/inverteffect.h` — 41 lines, 1 classes, 0 params, 0 unresolved includes
  - class `InvertEffect` : public StatefulPerTrackEffect — `src/effects/builtin_collection/invert/inverteffect.h:17`

### 3.legacycompressor
- `src/effects/builtin_collection/legacycompressor/LegacyCompressorView.qml` — 190 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/legacycompressor/legacycompressoreffect.cpp` — 24 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/legacycompressor/legacycompressoreffect.h` — 28 lines, 1 classes, 0 params, 0 unresolved includes
  - class `LegacyCompressorEffect` : public LegacyCompressorBase — `src/effects/builtin_collection/legacycompressor/legacycompressoreffect.h:12`
- `src/effects/builtin_collection/legacycompressor/legacycompressorsettingspecs.cpp` — 45 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/legacycompressor/legacycompressorsettingspecs.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `LegacyCompressorSettingSpecs` — `src/effects/builtin_collection/legacycompressor/legacycompressorsettingspecs.h:12`
- `src/effects/builtin_collection/legacycompressor/legacycompressorviewmodel.cpp` — 38 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/legacycompressor/legacycompressorviewmodel.h` — 28 lines, 2 classes, 0 params, 0 unresolved includes
  - class `LegacyCompressorViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/legacycompressor/legacycompressorviewmodel.h:9`
  - class `LegacyCompressorViewModelFactory` : public EffectViewModelFactory<LegacyCompressorViewModel> — `src/effects/builtin_collection/legacycompressor/legacycompressorviewmodel.h:25`

### 3.loudness
- `src/effects/builtin_collection/loudness/NormalizeLoudnessView.qml` — 129 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/loudness/normalizeloudnesseffect.cpp` — 402 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h` — 119 lines, 3 classes, 5 params, 0 unresolved includes
  - class `WaveChannel` — `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h:19`
  - class `EBUR128` — `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h:20`
  - class `NormalizeLoudnessEffect` : public StatefulEffect — `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h:25`
  - param `StereoInd` = {&NormalizeLoudnessEffect::mStereoInd, L"StereoIndependent", false, false, true, 1} — `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h:100`
  - param `LUFSLevel` = {&NormalizeLoudnessEffect::mLUFSLevel, L"LUFSLevel", -23.0, -145.0, 0.0, 1} — `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h:103`
  - param `RMSLevel` = {&NormalizeLoudnessEffect::mRMSLevel, L"RMSLevel", -20.0, -145.0, 0.0, 1} — `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h:106`
  - param `DualMono` = {&NormalizeLoudnessEffect::mDualMono, L"DualMono", true, false, true, 1} — `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h:109`
  - param `NormalizeTo` = {&NormalizeLoudnessEffect::mNormalizeTo, L"NormalizeTo", (int)kLoudness, 0, nAlgos - 1, 1} — `src/effects/builtin_collection/loudness/normalizeloudnesseffect.h:112`
- `src/effects/builtin_collection/loudness/normalizeloudnessviewmodel.cpp` — 152 lines, 0 classes, 0 params, 2 unresolved includes
- `src/effects/builtin_collection/loudness/normalizeloudnessviewmodel.h` — 79 lines, 3 classes, 0 params, 0 unresolved includes
  - class `NormalizeLoudnessEffect` — `src/effects/builtin_collection/loudness/normalizeloudnessviewmodel.h:9`
  - class `NormalizeLoudnessViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/loudness/normalizeloudnessviewmodel.h:10`
  - class `NormalizeLoudnessViewModelFactory` : public EffectViewModelFactory<NormalizeLoudnessViewModel> — `src/effects/builtin_collection/loudness/normalizeloudnessviewmodel.h:76`

### 3.noisegen
- `src/effects/builtin_collection/noisegen/NoiseView.qml` — 116 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/noisegen/noisegenerator.cpp` — 176 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/noisegen/noisegenerator.h` — 94 lines, 3 classes, 1 params, 1 unresolved includes
  - class `NoiseSettings` — `src/effects/builtin_collection/noisegen/noisegenerator.h:10`
  - class `NoiseGenerator` : public GeneratorEffect, public EffectWithSettings <NoiseSettings, PerTrackEffect> — `src/effects/builtin_collection/noisegen/noisegenerator.h:41`
  - class `Instance` : public PerTrackEffect::Instance, public EffectInstanceWithBlockSize — `src/effects/builtin_collection/noisegen/noisegenerator.h:61`
  - param `Amp` = {&NoiseSettings::amplitude, L"Amplitude", 0.8, 0.0, 1.0, 1} — `src/effects/builtin_collection/noisegen/noisegenerator.h:90`
- `src/effects/builtin_collection/noisegen/noiseviewmodel.cpp` — 97 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/noisegen/noiseviewmodel.h` — 44 lines, 3 classes, 0 params, 0 unresolved includes
  - class `NoiseGenerator` — `src/effects/builtin_collection/noisegen/noiseviewmodel.h:9`
  - class `NoiseViewModel` : public GeneratorEffectModel — `src/effects/builtin_collection/noisegen/noiseviewmodel.h:11`
  - class `NoiseViewModelFactory` : public EffectViewModelFactory<NoiseViewModel> — `src/effects/builtin_collection/noisegen/noiseviewmodel.h:41`

### 3.noisereduction
- `src/effects/builtin_collection/noisereduction/NoiseReductionSlider.qml` — 69 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/noisereduction/NoiseReductionView.qml` — 296 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/noisereduction/noisereductioneffect.cpp` — 834 lines, 3 classes, 0 params, 0 unresolved includes
  - class `MyTransformer` : TrackSpectrumTransformer — `src/effects/builtin_collection/noisereduction/noisereductioneffect.cpp:100`
  - class `MyWindow` : public Window — `src/effects/builtin_collection/noisereduction/noisereductioneffect.cpp:115`
  - class `NoiseReductionEffect` : :Worker final — `src/effects/builtin_collection/noisereduction/noisereductioneffect.cpp:147`
- `src/effects/builtin_collection/noisereduction/noisereductioneffect.h` — 222 lines, 4 classes, 4 params, 0 unresolved includes
  - class `NoiseReductionSettings` — `src/effects/builtin_collection/noisereduction/noisereductioneffect.h:74`
  - class `NoiseReductionEffect` : public EffectWithSettings<NoiseReductionSettings, StatefulEffect> — `src/effects/builtin_collection/noisereduction/noisereductioneffect.h:133`
  - class `Statistics` — `src/effects/builtin_collection/noisereduction/noisereductioneffect.h:193`
  - class `Worker` — `src/effects/builtin_collection/noisereduction/noisereductioneffect.h:217`
  - param `sensitivity` = {&NoiseReductionSettings::mNewSensitivity, L"Sensitivity", NoiseReductionSettings::sensitivityDefault, 0.01, 24.0, 1.0} — `src/effects/builtin_collection/noisereduction/noisereductioneffect.h:162`
  - param `frequencySmoothingBands` = {&NoiseReductionSettings::mFreqSmoothingBands, L"Frequency Smoothing Bands", NoiseReductionSettings::freqSmoothingBandsDefault, 0, 12, 1} — `src/effects/builtin_collection/noisereduction/noisereductioneffect.h:170`
  - param `noiseGain` = {&NoiseReductionSettings::mNoiseGain, L"Noise Gain", NoiseReductionSettings::noiseGainDefault, 0, 48, 1} — `src/effects/builtin_collection/noisereduction/noisereductioneffect.h:178`
  - param `noiseReductionChoice` = {&NoiseReductionSettings::mNoiseReductionChoice, L"Noise Reduction Choice", NoiseReductionSettings::noiseReductionChoiceDefault, 0, NRC_COUNT - 1} — `src/effects/builtin_collection/noisereduction/noisereductioneffect.h:186`
- `src/effects/builtin_collection/noisereduction/noisereductionviewmodel.cpp` — 153 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/noisereduction/noisereductionviewmodel.h` — 78 lines, 3 classes, 0 params, 1 unresolved includes
  - class `NoiseReductionEffect` — `src/effects/builtin_collection/noisereduction/noisereductionviewmodel.h:13`
  - class `NoiseReductionViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/noisereduction/noisereductionviewmodel.h:15`
  - class `NoiseReductionViewModelFactory` : public EffectViewModelFactory<NoiseReductionViewModel> — `src/effects/builtin_collection/noisereduction/noisereductionviewmodel.h:75`

### 3.normalize
- `src/effects/builtin_collection/normalize/NormalizeView.qml` — 108 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/normalize/normalizeeffect.cpp` — 395 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/normalize/normalizeeffect.h` — 90 lines, 2 classes, 4 params, 0 unresolved includes
  - class `WaveChannel` — `src/effects/builtin_collection/normalize/normalizeeffect.h:16`
  - class `NormalizeEffect` : public StatefulEffect — `src/effects/builtin_collection/normalize/normalizeeffect.h:19`
  - param `PeakLevel` = {&NormalizeEffect::mPeakLevel, L"PeakLevel", -1.0, -145.0, 0.0, 1} — `src/effects/builtin_collection/normalize/normalizeeffect.h:77`
  - param `RemoveDC` = {&NormalizeEffect::mDC, L"RemoveDcOffset", true, false, true, 1} — `src/effects/builtin_collection/normalize/normalizeeffect.h:80`
  - param `ApplyVolume` = {&NormalizeEffect::mGain, L"ApplyVolume", true, false, true, 1} — `src/effects/builtin_collection/normalize/normalizeeffect.h:83`
  - param `StereoInd` = {&NormalizeEffect::mStereoInd, L"StereoIndependent", false, false, true, 1} — `src/effects/builtin_collection/normalize/normalizeeffect.h:86`
- `src/effects/builtin_collection/normalize/normalizeviewmodel.cpp` — 96 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/normalize/normalizeviewmodel.h` — 49 lines, 3 classes, 0 params, 0 unresolved includes
  - class `NormalizeEffect` — `src/effects/builtin_collection/normalize/normalizeviewmodel.h:10`
  - class `NormalizeViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/normalize/normalizeviewmodel.h:11`
  - class `NormalizeViewModelFactory` : public EffectViewModelFactory<NormalizeViewModel> — `src/effects/builtin_collection/normalize/normalizeviewmodel.h:46`

### 3.paulstretch
- `src/effects/builtin_collection/paulstretch/PaulstretchView.qml` — 97 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/paulstretch/paulstretcheffect.cpp` — 479 lines, 1 classes, 0 params, 0 unresolved includes
  - class `PaulStretch` — `src/effects/builtin_collection/paulstretch/paulstretcheffect.cpp:41`
- `src/effects/builtin_collection/paulstretch/paulstretcheffect.h` — 77 lines, 2 classes, 2 params, 0 unresolved includes
  - class `WaveChannel` — `src/effects/builtin_collection/paulstretch/paulstretcheffect.h:19`
  - class `PaulstretchEffect` : public StatefulEffect — `src/effects/builtin_collection/paulstretch/paulstretcheffect.h:22`
  - param `Amount` = {&PaulstretchEffect::mAmount, L"Stretch Factor", 10.0, 1.0, 1e20, 1} — `src/effects/builtin_collection/paulstretch/paulstretcheffect.h:67`
  - param `Time` = {&PaulstretchEffect::mTime_resolution, L"Time Resolution", 0.25, 0.00099, 1e20, // Things go berserk beyond this point - should still be enough to go crazy :D 1} — `src/effects/builtin_collection/paulstretch/paulstretcheffect.h:70`
- `src/effects/builtin_collection/paulstretch/paulstretchviewmodel.cpp` — 113 lines, 0 classes, 0 params, 3 unresolved includes
- `src/effects/builtin_collection/paulstretch/paulstretchviewmodel.h` — 64 lines, 3 classes, 0 params, 0 unresolved includes
  - class `PaulstretchEffect` — `src/effects/builtin_collection/paulstretch/paulstretchviewmodel.h:9`
  - class `PaulstretchViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/paulstretch/paulstretchviewmodel.h:10`
  - class `PaulstretchViewModelFactory` : public EffectViewModelFactory<PaulstretchViewModel> — `src/effects/builtin_collection/paulstretch/paulstretchviewmodel.h:61`

### 3.phaser
- `src/effects/builtin_collection/phaser/PhaserView.qml` — 133 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/phaser/phasereffect.cpp` — 21 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/phaser/phasereffect.h` — 25 lines, 1 classes, 0 params, 0 unresolved includes
  - class `PhaserEffect` : public PhaserBase — `src/effects/builtin_collection/phaser/phasereffect.h:9`
- `src/effects/builtin_collection/phaser/phasersettingspecs.cpp` — 48 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/phaser/phasersettingspecs.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `PhaserSettingSpecs` — `src/effects/builtin_collection/phaser/phasersettingspecs.h:12`

### 3.qml
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/BigParameterKnob.qml` — 183 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/DynamicsEffectBase.qml` — 21 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/ParameterKnob.qml` — 116 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/SettingKnob.qml` — 86 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/qml/Audacity/BuiltinEffectsCollection/SliderWithTextInput.qml` — 85 lines, 0 classes, 0 params, 0 unresolved includes

### 3.removedcoffset
- `src/effects/builtin_collection/removedcoffset/removedcoffseteffect.cpp` — 217 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/removedcoffset/removedcoffseteffect.h` — 55 lines, 2 classes, 0 params, 0 unresolved includes
  - class `WaveChannel` — `src/effects/builtin_collection/removedcoffset/removedcoffseteffect.h:15`
  - class `RemoveDCOffsetEffect` : public StatefulEffect — `src/effects/builtin_collection/removedcoffset/removedcoffseteffect.h:18`

### 3.repair
- `src/effects/builtin_collection/repair/repaireffect.cpp` — 144 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/repair/repaireffect.h` — 45 lines, 2 classes, 0 params, 0 unresolved includes
  - class `WaveChannel` — `src/effects/builtin_collection/repair/repaireffect.h:14`
  - class `BUILTIN_EFFECTS_API` — `src/effects/builtin_collection/repair/repaireffect.h:16`

### 3.reverb
- `src/effects/builtin_collection/reverb/ReverbView.qml` — 173 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/reverb/reverbeffect.cpp` — 411 lines, 2 classes, 0 params, 2 unresolved includes
  - class `Reverb_priv_t` — `src/effects/builtin_collection/reverb/reverbeffect.cpp:11`
  - class `Reverb_priv_ex` : Reverb_priv_t — `src/effects/builtin_collection/reverb/reverbeffect.cpp:18`
- `src/effects/builtin_collection/reverb/reverbeffect.h` — 200 lines, 5 classes, 10 params, 0 unresolved includes
  - class `ReverbSettings` — `src/effects/builtin_collection/reverb/reverbeffect.h:7`
  - class `Reverb_priv_ex` — `src/effects/builtin_collection/reverb/reverbeffect.h:37`
  - class `ReverbState` — `src/effects/builtin_collection/reverb/reverbeffect.h:39`
  - class `ReverbEffect` : public EffectWithSettings<ReverbSettings, PerTrackEffect> — `src/effects/builtin_collection/reverb/reverbeffect.h:45`
  - class `Instance` : public PerTrackEffect::Instance, public EffectInstanceWithBlockSize — `src/effects/builtin_collection/reverb/reverbeffect.h:70`
  - param `RoomSize` = {&ReverbSettings::mRoomSize, L"RoomSize", ReverbSettings::roomSizeDefault, 0, 100, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:117`
  - param `PreDelay` = {&ReverbSettings::mPreDelay, L"Delay", ReverbSettings::preDelayDefault, 0, 200, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:125`
  - param `Reverberance` = {&ReverbSettings::mReverberance, L"Reverberance", ReverbSettings::reverberanceDefault, 0, 100, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:133`
  - param `HfDamping` = {&ReverbSettings::mHfDamping, L"HfDamping", ReverbSettings::hfDampingDefault, 0, 100, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:142`
  - param `ToneLow` = {&ReverbSettings::mToneLow, L"ToneLow", ReverbSettings::toneLowDefault, 0, 100, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:151`
  - param `ToneHigh` = {&ReverbSettings::mToneHigh, L"ToneHigh", ReverbSettings::toneHighDefault, 0, 100, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:159`
  - param `WetGain` = {&ReverbSettings::mWetGain, L"WetGain", ReverbSettings::wetGainDefault, -20, 10, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:167`
  - param `DryGain` = {&ReverbSettings::mDryGain, L"DryGain", ReverbSettings::dryGainDefault, -20, 10, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:175`
  - param `StereoWidth` = {&ReverbSettings::mStereoWidth, L"StereoWidth", ReverbSettings::stereoWidthDefault, 0, 100, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:183`
  - param `WetOnly` = {&ReverbSettings::mWetOnly, L"WetOnly", ReverbSettings::wetOnlyDefault, false, true, 1} — `src/effects/builtin_collection/reverb/reverbeffect.h:192`
- `src/effects/builtin_collection/reverb/reverbsettingspecs.cpp` — 56 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/reverb/reverbsettingspecs.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `ReverbSettingSpecs` — `src/effects/builtin_collection/reverb/reverbsettingspecs.h:12`

### 3.reverse
- `src/effects/builtin_collection/reverse/reverseeffect.cpp` — 86 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/reverse/reverseeffect.h` — 26 lines, 1 classes, 0 params, 0 unresolved includes
  - class `ReverseEffect` : public StatefulEffect — `src/effects/builtin_collection/reverse/reverseeffect.h:6`

### 3.silencegen
- `src/effects/builtin_collection/silencegen/SilenceView.qml` — 67 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/silencegen/silencegenerator.cpp` — 8 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/silencegen/silencegenerator.h` — 12 lines, 1 classes, 0 params, 0 unresolved includes
  - class `SilenceGenerator` : public SilenceBase, public GeneratorEffect — `src/effects/builtin_collection/silencegen/silencegenerator.h:7`
- `src/effects/builtin_collection/silencegen/silenceviewmodel.h` — 28 lines, 2 classes, 0 params, 0 unresolved includes
  - class `SilenceViewModel` : public GeneratorEffectModel — `src/effects/builtin_collection/silencegen/silenceviewmodel.h:11`
  - class `SilenceViewModelFactory` : public EffectViewModelFactory<SilenceViewModel> — `src/effects/builtin_collection/silencegen/silenceviewmodel.h:25`

### 3.slidingstretch
- `src/effects/builtin_collection/slidingstretch/SlidingStretchCard.qml` — 70 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/slidingstretch/SlidingStretchPitchControls.qml` — 111 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/slidingstretch/SlidingStretchTempoControls.qml` — 52 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/slidingstretch/SlidingStretchView.qml` — 89 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.cpp` — 144 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h` — 136 lines, 2 classes, 6 params, 0 unresolved includes
  - class `SlidingStretchEffectParams` — `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h:20`
  - class `SlidingStretchEffect` : public EffectWithSettings<SlidingStretchEffectParams, SBSMSBase> — `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h:45`
  - param `RatePercentStart` = {&SlidingStretchEffectParams::m_RatePercentChangeStart, L"RatePercentChangeStart", 0.0, -90.0, 500, 1} — `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h:85`
  - param `RatePercentEnd` = {&SlidingStretchEffectParams::m_RatePercentChangeEnd, L"RatePercentChangeEnd", 0.0, -90.0, 500, 1} — `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h:93`
  - param `HalfStepsStart` = {&SlidingStretchEffectParams::m_PitchHalfStepsStart, L"PitchHalfStepsStart", 0.0, -12.0, 12.0, 1, 2 // Step is one but we leave the possibility of showing cent values.} — `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h:101`
  - param `HalfStepsEnd` = {&SlidingStretchEffectParams::m_PitchHalfStepsEnd, L"PitchHalfStepsEnd", 0.0, -12.0, 12.0, 1, 2} — `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h:110`
  - param `PitchPercentStart` = {&SlidingStretchEffectParams::m_PitchPercentChangeStart, L"PitchPercentChangeStart", 0.0, -50.0, 100.0, 1} — `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h:119`
  - param `PitchPercentEnd` = {&SlidingStretchEffectParams::m_PitchPercentChangeEnd, L"PitchPercentChangeEnd", 0.0, -50.0, 100.0, 1} — `src/effects/builtin_collection/slidingstretch/slidingstretcheffect.h:127`
- `src/effects/builtin_collection/slidingstretch/slidingstretchsettingspecs.cpp` — 40 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/slidingstretch/slidingstretchsettingspecs.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `SlidingStretchSettingSpecs` — `src/effects/builtin_collection/slidingstretch/slidingstretchsettingspecs.h:12`
- `src/effects/builtin_collection/slidingstretch/slidingstretchviewmodel.cpp` — 27 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/slidingstretch/slidingstretchviewmodel.h` — 26 lines, 2 classes, 0 params, 0 unresolved includes
  - class `SlidingStretchViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/slidingstretch/slidingstretchviewmodel.h:9`
  - class `SlidingStretchViewModelFactory` : public EffectViewModelFactory<SlidingStretchViewModel> — `src/effects/builtin_collection/slidingstretch/slidingstretchviewmodel.h:23`

### 3.tests
- `src/effects/builtin_collection/tests/DynamicRangeProcessorHistory_tests.cpp` — 70 lines, 0 classes, 0 params, 2 unresolved includes
- `src/effects/builtin_collection/tests/environment.cpp` — 6 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/tests/settingaccess_tests.cpp` — 101 lines, 1 classes, 3 params, 1 unresolved includes
  - class `TestSettings` — `src/effects/builtin_collection/tests/settingaccess_tests.cpp:12`
  - param `Gain` = {&TestSettings::gain, L"Gain", 1.5, 0.1, 10.0, 0.01, 2} — `src/effects/builtin_collection/tests/settingaccess_tests.cpp:19`
  - param `Stages` = {&TestSettings::stages, L"Stages", 2, 2, 24, 2} — `src/effects/builtin_collection/tests/settingaccess_tests.cpp:20`
  - param `WetOnly` = {&TestSettings::wetOnly, L"WetOnly", false, false, true, 1} — `src/effects/builtin_collection/tests/settingaccess_tests.cpp:21`

### 3.tonegen
- `src/effects/builtin_collection/tonegen/ChirpView.qml` — 321 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/tonegen/ToneView.qml` — 152 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/tonegen/chirpeffect.cpp` — 19 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/tonegen/chirpeffect.h` — 20 lines, 1 classes, 0 params, 0 unresolved includes
  - class `ChirpEffect` : public ToneEffect — `src/effects/builtin_collection/tonegen/chirpeffect.h:11`
- `src/effects/builtin_collection/tonegen/toneeffect.cpp` — 167 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/tonegen/toneeffect.h` — 96 lines, 2 classes, 0 params, 0 unresolved includes
  - class `EffectSettings` — `src/effects/builtin_collection/tonegen/toneeffect.h:9`
  - class `ToneEffect` : public ::ToneGenBase, public GeneratorEffect — `src/effects/builtin_collection/tonegen/toneeffect.h:12`
- `src/effects/builtin_collection/tonegen/toneviewmodel.cpp` — 164 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/tonegen/toneviewmodel.h` — 56 lines, 3 classes, 0 params, 0 unresolved includes
  - class `ToneEffect` — `src/effects/builtin_collection/tonegen/toneviewmodel.h:9`
  - class `ToneViewModel` : public GeneratorEffectModel — `src/effects/builtin_collection/tonegen/toneviewmodel.h:10`
  - class `ToneViewModelFactory` : public EffectViewModelFactory<ToneViewModel> — `src/effects/builtin_collection/tonegen/toneviewmodel.h:53`

### 3.truncatesilence
- `src/effects/builtin_collection/truncatesilence/TruncateSilenceView.qml` — 272 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/truncatesilence/truncatesilenceeffect.cpp` — 24 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/truncatesilence/truncatesilenceeffect.h` — 42 lines, 1 classes, 0 params, 0 unresolved includes
  - class `TruncateSilenceEffect` : public TruncSilenceBase — `src/effects/builtin_collection/truncatesilence/truncatesilenceeffect.h:9`
- `src/effects/builtin_collection/truncatesilence/truncatesilenceviewmodel.cpp` — 312 lines, 0 classes, 0 params, 2 unresolved includes
- `src/effects/builtin_collection/truncatesilence/truncatesilenceviewmodel.h` — 101 lines, 3 classes, 0 params, 0 unresolved includes
  - class `TruncateSilenceEffect` — `src/effects/builtin_collection/truncatesilence/truncatesilenceviewmodel.h:9`
  - class `TruncateSilenceViewModel` : public BuiltinEffectModel — `src/effects/builtin_collection/truncatesilence/truncatesilenceviewmodel.h:10`
  - class `TruncateSilenceViewModelFactory` : public EffectViewModelFactory<TruncateSilenceViewModel> — `src/effects/builtin_collection/truncatesilence/truncatesilenceviewmodel.h:98`

### 3.wahwah
- `src/effects/builtin_collection/wahwah/WahWahView.qml` — 126 lines, 0 classes, 0 params, 0 unresolved includes
- `src/effects/builtin_collection/wahwah/wahwaheffect.cpp` — 20 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/wahwah/wahwaheffect.h` — 24 lines, 1 classes, 0 params, 0 unresolved includes
  - class `WahWahEffect` : public WahWahBase — `src/effects/builtin_collection/wahwah/wahwaheffect.h:9`
- `src/effects/builtin_collection/wahwah/wahwahsettingspecs.cpp` — 41 lines, 0 classes, 0 params, 1 unresolved includes
- `src/effects/builtin_collection/wahwah/wahwahsettingspecs.h` — 18 lines, 1 classes, 0 params, 0 unresolved includes
  - class `WahWahSettingSpecs` — `src/effects/builtin_collection/wahwah/wahwahsettingspecs.h:12`

## 4. Unresolved includes (header not present anywhere in this tree)

Grouped by header. These are the imports a build would fail on first — including legacy `*Base.h` headers referenced by `au3/src/effects/*` wrappers whose base files exist only as the AU4 cores in §3 (or not at all in this snapshot).

| Header | References | First locations |
|---|---|---|
| `framework/global/modularity/ioc.h` | 186 | `src/app/guiapp.cpp:10`; `src/app/guiapp.h:11`; `src/app/testflowrunner.h:7` |
| `modularity/ioc.h` | 132 | `src/app/pluginregistrationapp.cpp:9`; `src/appshell/internal/appshellconfiguration.h:26`; `src/appshell/internal/platform/win/winframelesswindowcontroller.cpp:24` |
| `framework/global/async/asyncable.h` | 105 | `src/app/guiapp.h:9`; `src/app/testflowrunner.h:5`; `src/appshell/internal/applicationactioncontroller.h:28` |
| `gtest/gtest.h` | 105 | `src/appshell/tests/factoryreset_actioncontroller_tests.cpp:4`; `src/au3audio/tests/au3audiodrivercontroller_tests.cpp:7`; `src/au3audio/tests/au3audioio_tests.cpp:9` |
| `framework/global/log.h` | 96 | `src/appshell/internal/appshellcommandsstate.cpp:5`; `src/appshell/internal/appshellconfiguration.cpp:28`; `src/appshell/internal/startupscenario.cpp:26` |
| `log.h` | 84 | `src/app/commandlineparser.cpp:16`; `src/app/guiapp.cpp:25`; `src/app/main.cpp:13` |
| `gmock/gmock.h` | 77 | `src/appshell/tests/factoryreset_actioncontroller_tests.cpp:5`; `src/appshell/tests/mocks/appshellconfigurationmock.h:5`; `src/au3audio/tests/au3audiodrivercontroller_tests.cpp:5` |
| `framework/global/translation.h` | 64 | `src/appshell/internal/applicationactioncontroller.cpp:36`; `src/appshell/qml/Audacity/AppShell/aboutmodel.cpp:10`; `src/appshell/qml/Audacity/AppShell/autorecoverymodel.cpp:7` |
| `AllThemeResources.h` | 63 | `au3/libraries/au3-theme/ImageManipulation.cpp:28`; `au3/src/AboutDialog.cpp:42`; `au3/src/AdornedRulerPanel.cpp:28` |
| `AColor.h` | 57 | `au3/src/AdornedRulerPanel.cpp:26`; `au3/src/AudacityApp.cpp:68`; `au3/src/AudacityHeaders.h:40` |
| `framework/interactive/iinteractive.h` | 53 | `src/appshell/internal/startupscenario.h:31`; `src/appshell/qml/Audacity/AppShell/autorecoverymodel.h:11`; `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/firstlaunchsetupmodel.h:31` |
| `Theme.h` | 51 | `au3/libraries/au3-theme/ImageManipulation.cpp:30`; `au3/src/AboutDialog.cpp:44`; `au3/src/AudacityApp.cpp:100` |
| `math.h` | 44 | `au3/libraries/au3-audio-io/AudioIO.cpp:74`; `au3/libraries/au3-builtin-effects/ToneGenBase.cpp:24`; `au3/libraries/au3-fft/FFT.cpp:49` |
| `framework/global/modularity/imoduleinterface.h` | 44 | `src/appshell/iapplicationactioncontroller.h:29`; `src/au3audio/isystemaudiodeviceslistener.h:7`; `src/au3cloud/iau3audiocomservice.h:9` |
| `async/asyncable.h` | 42 | `src/appshell/internal/appshellconfiguration.h:24`; `src/appshell/internal/sessionsmanager.h:24`; `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/clipvisualizationpagemodel.h:7` |
| `modularity/imoduleinterface.h` | 41 | `src/appshell/iappshellconfiguration.h:28`; `src/appshell/internal/iappmenumodelhook.h:24`; `src/appshell/internal/isessionsmanager.h:24` |
| `stdlib.h` | 37 | `au3/libraries/au3-audio-devices/DeviceChange.cpp:156`; `au3/libraries/au3-audio-io/AudioIO.cpp:75`; `au3/libraries/au3-basic-ui/BasicUI.cpp:28` |
| `framework/global/io/path.h` | 35 | `src/appshell/iappshellconfiguration.h:26`; `src/au3cloud/cloudtypes.h:7`; `src/au3cloud/iau3audiocomservice.h:13` |
| `framework/rcommand/icommanddispatcher.h` | 33 | `src/app/guiapp.cpp:12`; `src/appshell/internal/applicationactioncontroller.h:33`; `src/appshell/internal/startupscenario.h:32` |
| `modularity/imodulesetup.h` | 32 | `src/appshell/appshellmodule.h:29`; `src/au3cloud/au3cloudmodule.h:5`; `src/audio/audiomodule.h:7` |
| `translation.h` | 32 | `src/appshell/internal/splashscreen/loadingscreenview.cpp:29`; `src/appshell/internal/splashscreen/newinstanceloadingscreenview.cpp:28`; `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/themespagemodel.h:32` |
| `framework/rcommand/icommandsregister.h` | 31 | `src/appshell/appshellmodule.cpp:31`; `src/appshell/internal/appshellcommandsstate.h:10`; `src/appshell/qml/Audacity/AppShell/welcomedialogmodel.h:34` |
| `framework/global/async/notification.h` | 29 | `src/appshell/iappshellconfiguration.h:27`; `src/au3audio/internal/au3audioiolistener.h:10`; `src/au3audio/isystemaudiodeviceslistener.h:5` |
| `catch2/catch.hpp` | 26 | `au3/libraries/au3-clip-processing/tests/AudioSegmentSampleViewTest.cpp:12`; `au3/libraries/au3-clip-processing/tests/ClipTimeAndPitchSourceTest.cpp:14`; `au3/libraries/au3-clip-processing/tests/PlayableSequenceIntegrationTest.cpp:18` |
| `SyncLock.h` | 26 | `au3/src/CommonCommandFlags.cpp:22`; `au3/src/menus/ClipMenus.cpp:3`; `au3/src/menus/EditMenus.cpp:15` |
| `framework/global/realfn.h` | 25 | `au3/libraries/au3-wave-track/WaveClip.cpp:31`; `src/au3audio/internal/au3audiodrivercontroller.cpp:15`; `src/au3audio/internal/au3audioengine.cpp:7` |
| `windows.h` | 24 | `au3/libraries/au3-audio-devices/DeviceManager.cpp:17`; `au3/libraries/au3-files/FileNames.cpp:49`; `au3/libraries/au3-files/PlatformCompatibility.cpp:19` |
| `stdio.h` | 21 | `au3/libraries/au3-basic-ui/BasicUI.cpp:29`; `au3/linux/findlib.c:12`; `au3/mac/Wrapper.c:25` |
| `framework/global/types/number.h` | 21 | `src/effects/builtin_collection/basstreble/basstrebleeffect.cpp:2`; `src/effects/builtin_collection/common/params.h:7`; `src/effects/builtin_collection/common/settingspecmodel.h:11` |
| `framework/global/types/ret.h` | 20 | `src/appshell/iappshellconfiguration.h:24`; `src/au3cloud/au3clouderrors.h:6`; `src/au3cloud/internal/au3audiocomservice.cpp:19` |
| `framework/global/types/retval.h` | 20 | `src/au3cloud/iau3audiocomservice.h:15`; `src/au3cloud/iauthorization.h:10`; `src/au3cloud/view/accountmodel.cpp:9` |
| `global/async/asyncable.h` | 20 | `src/audio/internal/audiometer.h:6`; `src/effects/builtin/qml/Audacity/BuiltinEffects/builtineffectviewloader.h:10`; `src/effects/builtin_collection/dynamics/timeline/dynamicsplaystatemodel.h:8` |
| `portaudio.h` | 19 | `au3/libraries/au3-audio-devices/AudioIOBase.cpp:22`; `au3/libraries/au3-audio-devices/DeviceManager.cpp:14`; `au3/libraries/au3-audio-io/AudioIO.cpp:87` |
| `framework/global/io/ifilesystem.h` | 19 | `src/appshell/qml/Audacity/AppShell/aboutmodel.h:14`; `src/au3cloud/internal/au3audiocomservice.h:18`; `src/au3cloud/internal/downloadmanager.h:14` |
| `global/translation.h` | 19 | `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/clipvisualizationpagemodel.cpp:2`; `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/firstlaunchsetupmodel.cpp:23`; `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/workspacelayoutpagemodel.cpp:2` |
| `framework/global/async/async.h` | 18 | `src/app/guiapp.cpp:8`; `src/appshell/internal/applicationactioncontroller.cpp:33`; `src/appshell/qml/Audacity/AppShell/autorecoverymodel.cpp:5` |
| `float.h` | 17 | `au3/libraries/au3-builtin-effects/ToneGenBase.h:16`; `au3/libraries/au3-label-track/LabelTrack.cpp:35`; `au3/libraries/au3-mixer/Envelope.cpp:31` |
| `sndfile.h` | 17 | `au3/libraries/au3-file-formats/FileFormats.h:18`; `au3/libraries/au3-file-formats/GetAcidizerTags.h:19`; `au3/libraries/au3-import-export/riff-test-util/RiffTestUtil.cpp:17` |
| `global/log.h` | 17 | `src/audio/internal/audiometer.cpp:10`; `src/effects/builtin_collection/amplify/amplifyviewmodel.cpp:7`; `src/effects/builtin_collection/clickremoval/clickremovalviewmodel.cpp:6` |
| `stdint.h` | 16 | `au3/libraries/au3-time-and-pitch/StaffPad/FourierTransform_pffft.h:5`; `au3/libraries/au3-vst/aeffectx.h:237`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-2.3.6-single-header.h:6` |
| `framework/rcommand/commandtypes.h` | 16 | `src/appshell/appshellcommands.h:7`; `src/au3cloud/cloudcommands.h:5`; `src/effects/effects_base/effectscommands.h:10` |
| `framework/global/containers.h` | 16 | `src/appshell/qml/Audacity/AppShell/appmenumodel.cpp:23`; `src/au3audio/internal/au3audiodrivercontroller.cpp:11`; `src/au3wrap/internal/domaccessor.cpp:2` |
| `framework/global/defer.h` | 15 | `src/app/winleaktracker.cpp:5`; `src/appshell/internal/applicationactioncontroller.cpp:35`; `src/au3audio/internal/au3audiodrivercontroller.cpp:13` |
| `framework/rcommand/commandable.h` | 15 | `src/appshell/internal/applicationactioncontroller.h:32`; `src/au3cloud/internal/au3cloudactionscontroller.h:14`; `src/effects/effects_base/internal/effectsactionscontroller.h:12` |
| `global/modularity/ioc.h` | 15 | `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitview.h:8`; `src/effects/builtin_collection/dynamics/timeline/abstractdynamicseffectinstancemodel.h:7`; `src/effects/builtin_collection/dynamics/timeline/dynamicsplaystatemodel.h:10` |
| `io/path.h` | 15 | `src/importexport/export/iffmpegoptionsaccessor.h:5`; `src/importexport/import/iimporter.h:2`; `src/importexport/import/internal/au3/tempodetection.h:16` |
| `unistd.h` | 14 | `au3/libraries/au3-audio-devices/DeviceChange.cpp:158`; `au3/libraries/au3-basic-ui/BasicUI.cpp:24`; `au3/libraries/au3-files/PlatformCompatibility.cpp:22` |
| `rapidjson/document.h` | 14 | `au3/libraries/au3-cloud-audiocom/OAuthService.cpp:19`; `au3/libraries/au3-cloud-audiocom/ServiceConfig.cpp:18`; `au3/libraries/au3-cloud-audiocom/sync/CloudSyncDTO.cpp:16` |
| `sqlite3.h` | 14 | `au3/libraries/au3-project-file-io/DBConnection.cpp:13`; `au3/libraries/au3-project-file-io/ProjectFileIO.cpp:15`; `au3/libraries/au3-project-file-io/SqliteSampleBlock.cpp:12` |
| `framework/interactive/iinteractiveuriregister.h` | 14 | `src/appshell/appshellmodule.cpp:29`; `src/effects/effects_base/effectsmodule.cpp:10`; `src/importexport/export/exportermodule.cpp:6` |
| `SelectionState.h` | 13 | `au3/src/export/ExportAudioDialog.cpp:27`; `au3/src/menus/NavigationMenus.cpp:9`; `au3/src/ProjectFileManager.cpp:43` |
| `framework/rcommand/imodulecommandsregister.h` | 13 | `src/appshell/internal/appshellcommandsregister.h:5`; `src/au3cloud/internal/cloudcommandsregister.h:5`; `src/effects/effects_base/internal/effectscommandsregister.h:8` |
| `ui/iuiconfiguration.h` | 13 | `src/appshell/internal/splashscreen/loadingscreenview.h:29`; `src/appshell/internal/splashscreen/newinstanceloadingscreenview.h:29`; `src/appshell/qml/Audacity/AppShell/appmenumodel.h:39` |
| `uicomponents/qml/Muse/UiComponents/abstractmenumodel.h` | 13 | `src/appshell/qml/Audacity/AppShell/appmenumodel.h:33`; `src/appshell/qml/Audacity/AppShell/PublishPage/publishtoolbarmodel.h:26`; `src/projectscene/view/timeline/timelinecontextmenumodel.h:11` |
| `errno.h` | 12 | `au3/libraries/au3-basic-ui/BasicUI.cpp:30`; `au3/libraries/au3-breakpad-configurer/internal/unix/CrashReportContext.cpp:15`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/FFmpegTypes.h:14` |
| `framework/interactive/iplatforminteractive.h` | 12 | `src/appshell/internal/applicationactioncontroller.h:34`; `src/appshell/qml/Audacity/AppShell/welcomedialogmodel.h:35`; `src/au3cloud/internal/au3cloudactionscontroller.h:12` |
| `framework/rcommand/imodulecommandsstate.h` | 12 | `src/appshell/internal/appshellcommandsstate.h:11`; `src/au3cloud/internal/cloudcommandsstate.h:10`; `src/effects/effects_base/internal/effectscommandsstate.h:11` |
| `framework/global/settings.h` | 12 | `src/appshell/internal/appshellconfiguration.cpp:26`; `src/appshell/internal/startupscenario.cpp:28`; `src/au3audio/internal/au3audiodrivercontroller.cpp:16` |
| `framework/global/types/val.h` | 12 | `src/effects/effects_base/internal/missingeffectchecker.cpp:8`; `src/extensions/extensionpreferences.h:9`; `src/importexport/export/iexporter.h:15` |
| `framework/global/iapplication.h` | 11 | `src/app/commandlineparser.h:12`; `src/appshell/qml/Audacity/AppShell/aboutmodel.h:12`; `src/au3audio/internal/au3audiodrivercontroller.h:9` |
| `framework/rcommand/icommandsstate.h` | 11 | `src/appshell/appshellmodule.cpp:32`; `src/au3cloud/au3cloudmodule.cpp:12`; `src/effects/effects_base/effectsmodule.cpp:14` |
| `framework/ui/view/iconcodes.h` | 11 | `src/appshell/internal/appshellcommandsregister.cpp:5`; `src/effects/effects_base/internal/effectscommandsregister.cpp:5`; `src/musehub/internal/musehubcommandsregister.cpp:5` |
| `global/tests/mocks/applicationmock.h` | 11 | `src/appshell/tests/factoryreset_actioncontroller_tests.cpp:6`; `src/au3audio/tests/au3audiodrivercontroller_tests.cpp:10`; `src/macromanager/tests/macrorunner_tests.cpp:12` |
| `global/types/number.h` | 11 | `src/effects/builtin/qml/Audacity/BuiltinEffects/builtineffectviewloader.cpp:30`; `src/effects/builtin_collection/autoduck/autoduckviewmodel.cpp:7`; `src/effects/builtin_collection/common/valuewarper/valuewarper.cpp:8` |
| `uicomponents/qml/Muse/UiComponents/toolbaritem.h` | 11 | `src/playback/view/toolbars/playbacktoolbarbpmitem.h:8`; `src/playback/view/toolbars/playbacktoolbarcontrolitem.h:10`; `src/playback/view/toolbars/playbacktoolbarlevelitem.h:12` |
| `global/iglobalconfiguration.h` | 10 | `src/appshell/qml/Audacity/AppShell/appmenumodel.h:42`; `src/effects/effects_base/internal/effectsconfiguration.h:9`; `src/effects/effects_base/tests/pluginmigration_tests.cpp:9` |
| `global/types/ret.h` | 10 | `src/au3wrap/iau3project.h:13`; `src/effects/effects_base/ieffectpresetsprovider.h:7`; `src/effects/effects_base/ieffectviewlauncher.h:7` |
| `global/async/notification.h` | 10 | `src/au3wrap/iau3project.h:14`; `src/effects/effects_base/ieffectinstancesregister.h:7`; `src/effects/effects_base/ieffectsmenuprovider.h:9` |
| `global/types/string.h` | 10 | `src/effects/builtin/ibuiltineffectsviewregister.h:5`; `src/importexport/import/internal/au3/au3importer.cpp:5`; `src/project/iaudacityproject.h:6` |
| `async/notification.h` | 10 | `src/effects/effects_base/internal/realtimeeffectrestorer.h:9`; `src/effects/effects_base/irealtimeeffectservice.h:5`; `src/importexport/export/iexportconfiguration.h:5` |
| `global/realfn.h` | 10 | `src/projectscene/view/playcursor/playcursorcontroller.cpp:27`; `src/projectscene/view/playcursor/playpositionactioncontroller.cpp:24`; `src/projectscene/view/tracksitemsview/au3/wavepainterutils.cpp:2` |
| `stddef.h` | 9 | `au3/libraries/au3-basic-ui/BasicUI.cpp:26`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-2.3.6-single-header.h:9`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-3.4.8-single-header.h:14` |
| `dlfcn.h` | 9 | `au3/libraries/au3-files/FileNames.cpp:45`; `au3/libraries/au3-files/PathList.cpp:19`; `au3/libraries/au3-ladspa/LadspaEffectsModule.cpp:19` |
| `au3-theme/Theme.h` | 9 | `au3/libraries/au3-shuttlegui/ShuttleGui.cpp:101`; `au3/libraries/au3-theme-resources/ClassicThemeAsCeeCode.cpp:12`; `au3/libraries/au3-theme-resources/DarkThemeAsCeeCode.cpp:12` |
| `gtk/gtk.h` | 9 | `au3/libraries/au3-wx-wrappers/FileDialog/gtk/FileDialogPrivate.cpp:11`; `au3/src/AudacityApp.cpp:49`; `au3/src/effects/lv2/LV2Editor.cpp:49` |
| `global/iapplication.h` | 9 | `src/app/appfactory.h:7`; `src/appshell/internal/splashscreen/loadingscreenview.h:30`; `src/effects/effects_base/internal/au3/au3audiopluginmetareader.h:4` |
| `rcommand/icommanddispatcher.h` | 9 | `src/appshell/internal/sessionsmanager.h:29`; `src/playback/view/toolbars/playbacktoolbarspeeditem.h:8`; `src/playback/view/toolbars/playbacktoolbartimeitem.h:10` |
| `testing/environment.h` | 9 | `src/au3audio/tests/environment.cpp:4`; `src/effects/builtin_collection/tests/environment.cpp:4`; `src/effects/effects_base/tests/environment.cpp:4` |
| `global/containers.h` | 9 | `src/effects/effects_base/internal/effectpresetsprovider.cpp:5`; `src/projectscene/view/timeline/snaptimeformatter.cpp:5`; `src/projectscene/view/tracksitemsview/trackclipslistmodel.cpp:12` |
| `stdarg.h` | 8 | `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-2.3.6-single-header.h:11`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-3.4.8-single-header.h:5`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-4.2.4-single-header.h:12` |
| `inttypes.h` | 8 | `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-2.3.6-single-header.h:12`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-3.4.8-single-header.h:10`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-4.2.4-single-header.h:9` |
| `../../../../../images/Cursors.h` | 8 | `au3/src/tracks/playabletrack/notetrack/ui/NoteTrackVZoomHandle.cpp:25`; `au3/src/tracks/playabletrack/notetrack/ui/StretchHandle.cpp:26`; `au3/src/tracks/playabletrack/wavetrack/ui/CutlineHandle.cpp:26` |
| `muse_framework_config.h` | 8 | `src/app/appfactory.cpp:8`; `src/app/commandlineparser.cpp:14`; `src/app/guiapp.h:15` |
| `global/io/path.h` | 8 | `src/app/cmdoptions.h:11`; `src/appshell/internal/isessionsmanager.h:26`; `src/au3wrap/iau3project.h:11` |
| `types/ret.h` | 8 | `src/app/pluginregistrationapp.cpp:11`; `src/effects/effects_base/effecterrors.h:8`; `src/importexport/export/iexporter.h:21` |
| `global/async/async.h` | 8 | `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/firstlaunchsetupmodel.cpp:25`; `src/projectscene/tests/trackitemsmovecontroller_tests.cpp:8`; `src/projectscene/view/tracksitemsview/trackclipslistmodel.cpp:11` |
| `framework/ui/iuiconfiguration.h` | 8 | `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/firstlaunchsetupmodel.h:32`; `src/appshell/qml/Audacity/AppShell/projectpagemodel.h:11`; `src/appshell/qml/Audacity/AppShell/welcomedialogmodel.h:36` |
| `framework/global/progress.h` | 8 | `src/au3cloud/iau3audiocomservice.h:12`; `src/au3cloud/internal/au3audiocomservice.cpp:21`; `src/effects/effects_base/internal/au3/au3audiopluginscanner.cpp:19` |
| `framework/global/types/ratio.h` | 8 | `src/effects/effects_base/effectstypes.h:13`; `src/playback/internal/au3/au3audiooutput.cpp:8`; `src/playback/internal/meters/linearmeter.cpp:6` |
| `Windows.h` | 7 | `au3/libraries/au3-audio-devices/DeviceChange.cpp:28`; `au3/libraries/au3-vst/VSTEffectsModule.cpp:19`; `au3/src/effects/VST/VSTControlMSW.h:13` |
| `rapidjson/writer.h` | 7 | `au3/libraries/au3-cloud-audiocom/OAuthService.cpp:21`; `au3/libraries/au3-cloud-audiocom/ServiceConfig.cpp:21`; `au3/libraries/au3-cloud-audiocom/sync/CloudSyncDTO.cpp:20` |
| `time.h` | 7 | `au3/libraries/au3-note-track/MIDIPlay.cpp:453`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-2.3.6-single-header.h:5`; `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/impl/ffmpeg-3.4.8-single-header.h:11` |
| `SpectrogramSettings.h` | 7 | `au3/src/commands/SetTrackInfoCommand.cpp:49`; `au3/src/prefs/SpectrumPrefs.h:27`; `au3/src/tracks/playabletrack/wavetrack/ui/SpectrumView.cpp:37` |
| `../../../images/Cursors.h` | 7 | `au3/src/tracks/ui/AffordanceHandle.cpp:20`; `au3/src/tracks/ui/BrushHandle.cpp:36`; `au3/src/tracks/ui/EnvelopeHandle.cpp:30` |
| `framework/global/types/uri.h` | 7 | `src/appshell/internal/startupscenario.cpp:29`; `src/au3cloud/internal/au3cloudservice.cpp:12`; `src/effects/effects_base/internal/missingeffectchecker.cpp:7` |
| `framework/global/iglobalconfiguration.h` | 7 | `src/appshell/qml/Audacity/AppShell/aboutmodel.h:11`; `src/effects/effects_base/internal/effectpresetsscenario.h:11`; `src/effects/effects_base/internal/effectsutils.cpp:8` |
| `framework/global/modularity/imodulesetup.h` | 7 | `src/au3audio/au3audiomodule.h:7`; `src/au3wrap/au3wrapmodule.h:5`; `src/automation/automationmodule.h:5` |
| `framework/global/types/string.h` | 7 | `src/au3wrap/internal/wxtypes_convert.h:5`; `src/audio/iaudioengine.h:14`; `src/effects/effects_base/effectstypes.h:11` |
| `framework/audioplugins/iaudiopluginmetareaderregister.h` | 7 | `src/effects/audio_unit/audiouniteffectsmodule.cpp:7`; `src/effects/builtin/builtineffectsmodule.cpp:15`; `src/effects/effects_base/internal/effectsprovider.h:10` |
| `AudioToolbox/AudioUnitUtilities.h` | 6 | `au3/libraries/au3-audio-unit/AudioUnitEffectsModule.h:15`; `au3/libraries/au3-audio-unit/AudioUnitInstance.cpp:15`; `au3/src/effects/audiounits/AudioUnitEditor.h:16` |
| `au3-theme/AllThemeResources.h` | 6 | `au3/libraries/au3-shuttlegui/ShuttleGui.cpp:119`; `au3/libraries/au3-wx-init/ErrorDialog.cpp:30`; `au3/libraries/au3-wx-init/ErrorReportDialog.cpp:30` |
| `id3tag.h` | 6 | `au3/modules/import-export/mod-cl/ExportCL.cpp:52`; `au3/modules/import-export/mod-flac/ImportFLAC.cpp:112`; `au3/modules/import-export/mod-mp2/ExportMP2.cpp:41` |
| `framework/multiwindows/imultiwindowsprovider.h` | 6 | `src/app/guiapp.h:12`; `src/appshell/internal/startupscenario.h:33`; `src/macromanager/qml/Audacity/MacroManager/runonfilesmodel.h:13` |
| `framework/audioplugins/iregisteraudiopluginsscenario.h` | 6 | `src/app/pluginregistrationapp.cpp:10`; `src/effects/effects_base/ieffectsprovider.h:6`; `src/effects/effects_base/internal/effectsproviderinitializer.h:10` |
| `framework/global/async/promise.h` | 6 | `src/au3cloud/iau3audiocomservice.h:11`; `src/au3cloud/internal/au3audiocomservice.h:15`; `src/macromanager/imacrorunner.h:12` |
| `framework/audioplugins/iaudiopluginsscannerregister.h` | 6 | `src/effects/audio_unit/audiouniteffectsmodule.cpp:5`; `src/effects/builtin/builtineffectsmodule.cpp:13`; `src/effects/extensions/extensioneffectsmodule.cpp:10` |
| `global/modularity/imoduleinterface.h` | 6 | `src/effects/effects_base/ieffectloadersregister.h:5`; `src/effects/effects_base/ieffectviewlaunchregister.h:7`; `src/effects/effects_base/irealtimeeffectservice.h:8` |
| `global/settings.h` | 6 | `src/effects/effects_base/internal/effectsconfiguration.cpp:5`; `src/importexport/export/internal/exportconfiguration.cpp:6`; `src/importexport/import/internal/importerconfiguration.cpp:6` |
| `framework/uicomponents/qml/Muse/UiComponents/menuitem.h` | 6 | `src/effects/effects_base/internal/effectsutils.h:9`; `src/effects/effects_base/view/effectsviewutils.h:9`; `src/effects/effects_base/view/pluginmanagertableviewmodel.cpp:15` |
| `framework/uicomponents/qml/Muse/UiComponents/abstractmenumodel.h` | 6 | `src/effects/effects_base/view/effectsavecontextmenu.h:5`; `src/effects/effects_base/view/presetscontextmenumodel.h:5`; `src/project/view/cloudaudiofilecontextmenumodel.h:5` |
| `ui/view/iconcodes.h` | 6 | `src/preferences/qml/Audacity/Preferences/preferencepageitem.h:28`; `src/preferences/qml/Audacity/Preferences/preferencesmodel.cpp:29`; `src/preferences/qml/Audacity/Preferences/preferencesmodel.h:31` |
| `suil/suil.h` | 5 | `au3/libraries/au3-lv2/LV2UIFeaturesList.h:6`; `src/effects/lv2/view/externalidleui.h:8`; `src/effects/lv2/view/lv2idleuifactory.h:5` |
| `pluginterfaces/vst/ivsteditcontroller.h` | 5 | `au3/libraries/au3-vst3/AudacityVst3HostApplication.cpp:5`; `au3/libraries/au3-vst3/VST3ParameterExtraction.cpp:18`; `au3/libraries/au3-vst3/VST3Utils.cpp:18` |
| `public.sdk/source/vst/hosting/module.h` | 5 | `au3/libraries/au3-vst3/module_linux.cpp:36`; `au3/libraries/au3-vst3/module_win32.cpp:39`; `au3/libraries/au3-vst3/VST3EffectBase.cpp:16` |
| `WaveClipUIUtilities.h` | 5 | `au3/src/tracks/playabletrack/wavetrack/ui/ClipPitchAndSpeedButtonHandle.cpp:25`; `au3/src/tracks/playabletrack/wavetrack/ui/PitchAndSpeedDialog.cpp:25`; `au3/src/tracks/playabletrack/wavetrack/ui/WaveChannelView.cpp:51` |
| `framework/ui/imainwindow.h` | 5 | `src/app/guiapp.cpp:11`; `src/appshell/internal/applicationactioncontroller.h:35`; `src/appshell/internal/appshellcommandsstate.h:12` |
| `framework/ui/inavigationcontroller.h` | 5 | `src/appshell/internal/applicationactioncontroller.h:36`; `src/context/internal/appshortcutsscopes.h:10`; `src/projectscene/internal/projectsceneactionscontroller.h:13` |
| `iglobalconfiguration.h` | 5 | `src/appshell/internal/appshellconfiguration.h:28`; `src/appshell/qml/Audacity/AppShell/maintoolbarmodel.h:32`; `src/au3wrap/au3wrapmodule.h:7` |
| `ui/inavigationcontroller.h` | 5 | `src/appshell/qml/Audacity/AppShell/appmenumodel.h:38`; `src/context/internal/uicontextresolver.h:33`; `src/projectscene/view/tracksitemsview/trackclipslistmodel.h:16` |
| `workspace/iworkspacemanager.h` | 5 | `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/workspacelayoutpagemodel.h:13`; `src/importexport/import/internal/au3/tempodetection.h:11`; `src/preferences/qml/Audacity/Preferences/editpreferencesmodel.h:12` |
| `framework/ui/iuistate.h` | 5 | `src/appshell/qml/Audacity/AppShell/projectpagemodel.h:12`; `src/playback/internal/playbackuistate.h:10`; `src/projectscene/internal/projectsceneuistate.h:10` |
| `interactive/tests/mocks/interactivemock.h` | 5 | `src/appshell/tests/factoryreset_actioncontroller_tests.cpp:8`; `src/record/tests/recordcontroller_tests.cpp:13`; `src/trackedit/tests/au3clipsinteraction_tests.cpp:34` |
| `rcommand/tests/mocks/commanddispatchermock.h` | 5 | `src/appshell/tests/factoryreset_actioncontroller_tests.cpp:9`; `src/macromanager/tests/macroscommandscontroller_tests.cpp:17`; `src/projectscene/tests/playcursorcontroller_tests.cpp:22` |
| `framework/global/runtime.h` | 5 | `src/au3cloud/internal/au3audiocomservice.cpp:18`; `src/au3cloud/internal/downloadmanager.cpp:11`; `src/au3wrap/internal/au3basicui.cpp:4` |
| `framework/audioplugins/iknownaudiopluginsregister.h` | 5 | `src/effects/effects_base/internal/au3effectloader.h:9`; `src/effects/effects_base/internal/effectsprovider.h:12`; `src/effects/effects_base/view/pluginmanagertableviewmodel.h:7` |
| `framework/shortcuts_v2/icommandshortcutsregister.h` | 5 | `src/effects/effects_base/internal/effectsactionscontroller.h:14`; `src/extensions/audacityextensionsmodule.h:12`; `src/macromanager/internal/macroscommandscontroller.h:14` |
| `global/tests/mocks/globalconfigurationmock.h` | 5 | `src/effects/effects_base/tests/pluginmigration_tests.cpp:10`; `src/macromanager/tests/macrorunner_tests.cpp:13`; `src/macromanager/tests/macroscommandscontroller_tests.cpp:16` |
| `framework/global/serialization/json.h` | 5 | `src/effects/extensions/internal/extensioneffect.cpp:24`; `src/macromanager/internal/macroserialization.h:5`; `src/macromanager/internal/macrosrepository.cpp:12` |
| `global/defer.h` | 5 | `src/effects/lv2/view/lv2viewmodel.cpp:26`; `src/projectscene/tests/findguideline_tests.cpp:8`; `src/projectscene/view/trackspanel/realtimeeffectlistitemmenumodel.cpp:8` |
| `defer.h` | 5 | `src/project/internal/projectautosaver.cpp:25`; `src/projectscene/view/tracksitemsview/tracklabelslayoutmanager.cpp:16`; `src/trackedit/internal/au3/au3clipsinteraction.cpp:35` |
| `mmdeviceapi.h` | 4 | `au3/libraries/au3-audio-devices/DeviceChange.cpp:31`; `src/au3audio/internal/platform/windows/windowssystemaudiodeviceslistener.cpp:6`; `thirdparty/portmixer/src/px_win_endpoint.c:44` |
| `locale.h` | 4 | `au3/libraries/au3-audio-devices/DeviceChange.cpp:157`; `au3/libraries/au3-components/EffectAutomationParameters.h:45`; `au3/libraries/au3-strings/Internat.cpp:27` |
| `fcntl.h` | 4 | `au3/libraries/au3-basic-ui/BasicUI.cpp:25`; `au3/libraries/au3-ipc/internal/ipc-types.h:26`; `au3/libraries/au3-project-file-io/ProjectFileIO.cpp:23` |
| `SoundTouch.h` | 4 | `au3/libraries/au3-builtin-effects/ChangePitchBase.cpp:27`; `au3/libraries/au3-builtin-effects/ChangeTempoBase.cpp:5`; `au3/libraries/au3-builtin-effects/ChangeTempoBase.cpp:23` |
| `wavpack/wavpack.h` | 4 | `au3/libraries/au3-cloud-audiocom/sync/WavPackCompressor.cpp:17`; `au3/modules/import-export/mod-wavpack/ExportWavPack.cpp:20`; `au3/modules/import-export/mod-wavpack/ExportWavPack.cpp:33` |
| `lilv/lilv.h` | 4 | `au3/libraries/au3-lv2/LoadLV2.h:16`; `au3/libraries/au3-lv2/LV2PluginId.h:5`; `au3/libraries/au3-lv2/LV2Utils.h:18` |
| `lv2/ui/ui.h` | 4 | `au3/libraries/au3-lv2/lv2_external_ui.h:20`; `src/effects/lv2/internal/lv2uiselect.cpp:9`; `src/effects/lv2/view/lv2viewmodel.cpp:23` |
| `portmidi.h` | 4 | `au3/libraries/au3-note-track/MIDIPlay.cpp:362`; `au3/libraries/au3-note-track/NoteTrack.cpp:32`; `au3/libraries/au3-note-track/NoteTrack.cpp:889` |
| `shlobj.h` | 4 | `au3/libraries/au3-vst3/module_win32.cpp:42`; `au3/libraries/au3-vst3/VST3Utils.cpp:27`; `au3/libraries/au3-wx-wrappers/FileDialog/win/FileDialogPrivate.cpp:53` |
| `pluginterfaces/base/smartpointer.h` | 4 | `au3/libraries/au3-vst3/VST3Wrapper.h:2`; `au3/src/effects/VST3/internal/x11/SocketWindow.h:18`; `au3/src/effects/VST3/VST3Editor.h:2` |
| `sys/stat.h` | 4 | `au3/modules/scripting/mod-script-pipe/PipeServer.cpp:111`; `au3/src/AudacityApp.cpp:57`; `src/project/tests/testtools.h:15` |
| `pluginterfaces/gui/iplugview.h` | 4 | `au3/src/effects/VST3/internal/PlugFrame.h:16`; `au3/src/effects/VST3/internal/x11/PlugFrame.h:16`; `au3/src/effects/VST3/internal/x11/RunLoop.h:20` |
| `framework/ui/navigationcommands.h` | 4 | `src/appshell/internal/applicationactioncontroller.cpp:23`; `src/appshell/qml/Audacity/AppShell/navigableappmenumodel.cpp:23`; `src/trackedit/internal/tracknavigationcontroller.cpp:6` |
| `io/ifilesystem.h` | 4 | `src/appshell/internal/appshellconfiguration.h:29`; `src/project/internal/audacityproject.h:10`; `src/project/internal/projectconfiguration.h:6` |
| `framework/global/types/secs.h` | 4 | `src/audio/audiotypes.h:10`; `src/playback/playbacktypes.h:7`; `src/record/irecordcontroller.h:12` |
| `framework/extensions/extensionstypes.h` | 4 | `src/context/internal/uicontextresolver.cpp:23`; `src/effects/extensions/internal/extensioneffectsrepository.h:7`; `src/effects/extensions/internal/extensioneffecttypes.h:14` |
| `uicomponents/qml/Muse/UiComponents/menuitem.h` | 4 | `src/effects/effects_base/ieffectsmenuprovider.h:10`; `src/effects/effects_base/view/dropdownoptionsmodel.h:5`; `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewtrackcell.h:11` |
| `global/serialization/json.h` | 4 | `src/effects/effects_base/internal/effectconfigsettings.cpp:5`; `src/effects/effects_base/internal/knownaudiopluginsconfigurator.cpp:5`; `src/effects/effects_base/tests/pluginmigration_tests.cpp:6` |
| `global/io/fileinfo.h` | 4 | `src/effects/effects_base/internal/effectpresetsscenario.cpp:7`; `src/project/tests/audacityproject_tests.cpp:27`; `src/project/tests/realtimeeffectspersistence_tests.cpp:16` |
| `framework/extensions/iextensionsprovider.h` | 4 | `src/effects/extensions/extensioneffectsmodule.cpp:12`; `src/effects/extensions/internal/extensioneffectruntime.cpp:10`; `src/extensions/audacityextensionsmodule.h:7` |
| `framework/toast/itoastservice.h` | 4 | `src/macromanager/internal/macrorunner.h:14`; `src/playback/internal/playbackcontroller.h:12`; `src/project/internal/projectactionscontroller.h:19` |
| `framework/global/types/datetime.h` | 4 | `src/macromanager/macromanagertypes.h:11`; `src/project/view/cloudaudiofilesmodel.cpp:8`; `src/project/view/cloudprojectsmodel.cpp:7` |
| `global/types/retval.h` | 4 | `src/project/iaudacityproject.h:9`; `src/project/internal/iopensaveprojectscenario.h:27`; `src/projectscene/iprojectviewstate.h:6` |
| `global/progress.h` | 4 | `src/trackedit/iclipsinteraction.h:10`; `src/trackedit/ilabelsinteraction.h:7`; `src/trackedit/itrackeditinteraction.h:9` |
| `CoreAudio/CoreAudio.h` | 3 | `au3/libraries/au3-audio-devices/DeviceChange.cpp:255`; `src/au3audio/internal/platform/macos/macossystemaudiodeviceslistener.cpp:6`; `thirdparty/portmixer/src/px_mac_coreaudio.c:40` |
| `pa_win_wasapi.h` | 3 | `au3/libraries/au3-audio-devices/DeviceManager.cpp:19`; `au3/libraries/au3-audio-io/AudioIO.cpp:90`; `thirdparty/portmixer/src/px_win_wasapi.c:44` |
| `dispatch/dispatch.h` | 3 | `au3/libraries/au3-audio-unit/AudioUnitInstance.cpp:17`; `au3/libraries/au3-audio-unit/AudioUnitWrapper.cpp:20`; `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitviewmodel.cpp:15` |
| `AudioUnit/AudioUnit.h` | 3 | `au3/libraries/au3-audio-unit/AudioUnitUtils.h:15`; `au3/src/effects/audiounits/AUControl.h:22`; `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitcontrol.h:10` |
| `lv2/worker/worker.h` | 3 | `au3/libraries/au3-lv2/LV2FeaturesList.cpp:27`; `au3/libraries/au3-lv2/LV2InstanceFeaturesList.h:21`; `au3/libraries/au3-lv2/LV2Wrapper.h:27` |
| `lv2/options/options.h` | 3 | `au3/libraries/au3-lv2/LV2InstanceFeaturesList.h:20`; `au3/libraries/au3-lv2/LV2Symbols.cpp:17`; `au3/libraries/au3-lv2/LV2Wrapper.h:25` |
| `emmintrin.h` | 3 | `au3/libraries/au3-math/float_cast.h:115`; `au3/libraries/au3-time-and-pitch/StaffPad/SimdComplexConversions_sse2.h:7`; `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes_sse2.h:14` |
| `shlwapi.h` | 3 | `au3/libraries/au3-musehub/platform/windows/MuseHubRegistration.cpp:7`; `au3/libraries/au3-vst/VSTEffectsModule.cpp:20`; `au3/libraries/au3-vst/VSTWrapper.cpp:23` |
| `sys/time.h` | 3 | `au3/libraries/au3-note-track/MIDIPlay.cpp:464`; `src/effects/nyquist/libnyquist/nyx.c:1660`; `thirdparty/portmixer/src/px_mac_coreaudio.c:42` |
| `allegro.h` | 3 | `au3/libraries/au3-note-track/WrapAllegro.h:10`; `au3/libraries/au3-note-track/WrapAllegro.h:16`; `au3/libraries/au3-note-track/WrapAllegro.h:19` |
| `pluginterfaces/vst/ivstaudioprocessor.h` | 3 | `au3/libraries/au3-vst3/AudacityVst3HostApplication.cpp:2`; `au3/libraries/au3-vst3/VST3Utils.h:14`; `au3/libraries/au3-vst3/VST3Wrapper.h:4` |
| `public.sdk/source/vst/utility/stringconvert.h` | 3 | `au3/libraries/au3-vst3/AudacityVst3HostApplication.cpp:7`; `au3/libraries/au3-vst3/module_linux.cpp:39`; `au3/libraries/au3-vst3/module_win32.cpp:38` |
| `pluginterfaces/vst/ivstunits.h` | 3 | `au3/libraries/au3-vst3/AudacityVst3HostApplication.cpp:12`; `au3/libraries/au3-vst3/VST3ParameterExtraction.cpp:20`; `au3/libraries/au3-vst3/VST3Utils.cpp:21` |
| `pluginterfaces/vst/ivstparameterchanges.h` | 3 | `au3/libraries/au3-vst3/VST3Utils.cpp:20`; `au3/libraries/au3-vst3/VST3Wrapper.cpp:13`; `au3/libraries/au3-vst3/VST3Wrapper.h:5` |
| `tchar.h` | 3 | `au3/modules/scripting/mod-script-pipe/PipeServer.cpp:6`; `thirdparty/portmixer/src/px_win_common.c:40`; `thirdparty/portmixer/src/px_win_endpoint.c:42` |
| `../images/Arrow.xpm` | 3 | `au3/src/BatchProcessDialog.cpp:54`; `au3/src/HistoryWindow.cpp:35`; `au3/src/SpectralDataDialog.cpp:36` |
| `../images/Empty9x16.xpm` | 3 | `au3/src/BatchProcessDialog.cpp:55`; `au3/src/HistoryWindow.cpp:36`; `au3/src/SpectralDataDialog.cpp:38` |
| `DirManager.h` | 3 | `au3/src/Dependencies.cpp:51`; `au3/src/ProjectFSCK.cpp:18`; `au3/tests/SequenceTest.cpp:2` |
| `AudioUnit/AudioUnitProperties.h` | 3 | `au3/src/effects/audiounits/AUControl.mm:25`; `au3/src/effects/audiounits/AudioUnitEffect.h:24`; `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitcontrol.mm:6` |
| `Cocoa/Cocoa.h` | 3 | `au3/src/effects/EffectUI.mm:18`; `src/appshell/internal/platform/macos/macosappmenumodelhook.mm:24`; `src/project/internal/platform/macos/macosrecentfilescontroller.mm:22` |
| `gdk/gdkx.h` | 3 | `au3/src/effects/VST3/internal/x11/RunLoop.h:18`; `au3/src/effects/VST3/internal/x11/SocketWindow.cpp:17`; `au3/src/effects/VST/VSTControlGTK.cpp:17` |
| `diagnostics/idiagnosticsconfiguration.h` | 3 | `src/app/cmdoptions.h:15`; `src/app/pluginregistrationapp.h:10`; `src/preferences/qml/Audacity/Preferences/usageinfopreferencesmodel.h:10` |
| `iapplication.h` | 3 | `src/appshell/internal/applicationactioncontroller.h:40`; `src/appshell/internal/appshellconfiguration.h:31`; `src/uicomponents/uicomponentsmodule.cpp:4` |
| `multiwindows/imultiwindowsprovider.h` | 3 | `src/appshell/internal/applicationactioncontroller.h:49`; `src/appshell/internal/sessionsmanager.h:32`; `src/project/internal/projectactionscontroller.h:32` |
| `framework/uicomponents/qml/Muse/UiComponents/internal/tableviewcell.h` | 3 | `src/appshell/qml/Audacity/AppShell/autorecoverymodel.cpp:9`; `src/effects/effects_base/view/pluginmanagertableviewmodel.cpp:14`; `src/uicomponents/qml/Audacity/UiComponents/tablesortfilterproxymodel.cpp:8` |
| `uicomponents/qml/Muse/UiComponents/abstracttableviewmodel.h` | 3 | `src/appshell/qml/Audacity/AppShell/DevTools/Table/tabletestsmodel.h:7`; `src/importexport/export/view/channelmappingtableviewmodel.h:6`; `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewmodel.h:19` |
| `framework/global/io/dir.h` | 3 | `src/au3cloud/internal/au3cloudconfiguration.cpp:5`; `src/au3cloud/internal/cloudprojectsprovider.cpp:5`; `src/effects/effects_base/internal/au3/au3audiopluginscanner.cpp:16` |
| `framework/global/types/bytearray.h` | 3 | `src/au3cloud/internal/downloadmanager.cpp:12`; `src/projectrecovery/internal/binaryxml.h:11`; `src/projectrecovery/internal/database.h:13` |
| `framework/global/api/apiobject.h` | 3 | `src/extensions/api/audiotransformapi.h:10`; `src/extensions/api/nativeapi.h:9`; `src/extensions/api/preferencesapi.h:9` |
| `framework/rcommand/typedcommand.h` | 3 | `src/importexport/export/exportcommands.h:13`; `src/playback/playbackcommands.h:7`; `src/trackedit/trackeditcommands.h:12` |
| `types/val.h` | 3 | `src/importexport/export/exportutils.h:9`; `src/importexport/export/iexportconfiguration.h:13`; `src/projectscene/view/common/trackviewstatemodel.h:17` |
| `framework/global/io/fileinfo.h` | 3 | `src/importexport/export/view/exportpreferencesmodel.cpp:8`; `src/project/internal/audacityproject.cpp:4`; `src/project/view/recentprojectsmodel.cpp:26` |
| `framework/rcommand/tests/mocks/commanddispatchermock.h` | 3 | `src/playback/tests/playbackcontroller_tests.cpp:6`; `src/trackedit/tests/trackeditactionscontroller_tests.cpp:16`; `src/trackedit/tests/tracknavigationcontroller_tests.cpp:14` |
| `containers.h` | 3 | `src/preferences/qml/Audacity/Preferences/commonaudioapiconfigurationmodel.cpp:26`; `src/trackedit/internal/au3/au3trackeditclipboard.cpp:13`; `src/uicomponents/types/numerictypes.h:7` |
| `realfn.h` | 3 | `src/preferences/qml/Audacity/Preferences/commonaudioapiconfigurationmodel.cpp:29`; `src/projectscene/view/tracksitemsview/viewtrackitem.cpp:4`; `src/shared/types/decibel.h:7` |
| `framework/global/dataformatter.h` | 3 | `src/project/view/cloudaudiofilesmodel.cpp:7`; `src/project/view/cloudprojectsmodel.cpp:5`; `src/project/view/recentprojectsmodel.cpp:25` |
| `uicomponents/qml/Muse/UiComponents/abstracttoolbarmodel.h` | 3 | `src/projectscene/view/toolbars/projecttoolbarmodel.h:5`; `src/projectscene/view/toolbars/undoredotoolbarmodel.h:5`; `src/projectscene/view/toolbars/workspacestoolbarmodel.h:10` |
| `libudev.h` | 2 | `au3/libraries/au3-audio-devices/DeviceChange.cpp:154`; `src/au3audio/internal/platform/linux/linuxsystemaudiodeviceslistener.cpp:6` |
| `pa_linux_alsa.h` | 2 | `au3/libraries/au3-audio-io/AudioIO.cpp:199`; `thirdparty/portmixer/src/px_linux_alsa.c:44` |
| `sys/resource.h` | 2 | `au3/libraries/au3-basic-ui/BasicUI.cpp:23`; `thirdparty/portmixer/src/px_mac_coreaudio.c:43` |
| `rapidjson/stringbuffer.h` | 2 | `au3/libraries/au3-cloud-audiocom/ServiceConfig.cpp:20`; `au3/libraries/au3-cloud-audiocom/sync/CloudSyncDTO.cpp:19` |
| `pffft.h` | 2 | `au3/libraries/au3-fft/PowerSpectrumGetter.cpp:14`; `au3/libraries/au3-time-and-pitch/StaffPad/FourierTransform_pffft.cpp:2` |
| `lv2/buf-size/buf-size.h` | 2 | `au3/libraries/au3-lv2/LV2FeaturesList.cpp:25`; `au3/libraries/au3-lv2/LV2Symbols.cpp:14` |
| `lv2/log/log.h` | 2 | `au3/libraries/au3-lv2/LV2FeaturesList.h:16`; `au3/libraries/au3-lv2/LV2Symbols.cpp:15` |
| `curl/curl.h` | 2 | `au3/libraries/au3-network-manager/curl/CurlHandleManager.h:17`; `au3/libraries/au3-network-manager/curl/CurlStringList.cpp:12` |
| `Client.h` | 2 | `au3/libraries/au3-registries/AttachedVirtualFunction.h:94`; `au3/libraries/au3-registries/AttachedVirtualFunction.h:121` |
| `intrin.h` | 2 | `au3/libraries/au3-string-utils/3party/fast_float.h:129`; `au3/libraries/au3-string-utils/ToChars.cpp:20` |
| `xmmintrin.h` | 2 | `au3/libraries/au3-time-and-pitch/StaffPad/SimdComplexConversions_sse2.h:9`; `au3/src/SseMathFuncs.h:90` |
| `pluginterfaces/vst/ivstcomponent.h` | 2 | `au3/libraries/au3-vst3/AudacityVst3HostApplication.cpp:4`; `au3/libraries/au3-vst3/VST3ParameterExtraction.cpp:21` |
| `public.sdk/source/vst/utility/optional.h` | 2 | `au3/libraries/au3-vst3/module_linux.cpp:38`; `au3/libraries/au3-vst3/module_win32.cpp:36` |
| `experimental/filesystem` | 2 | `au3/libraries/au3-vst3/module_linux.cpp:57`; `au3/libraries/au3-vst3/module_win32.cpp:65` |
| `public.sdk/source/vst/utility/uid.h` | 2 | `au3/libraries/au3-vst3/VST3Instance.cpp:2`; `au3/libraries/au3-vst3/VST3Instance.h:2` |
| `AppKit/AppKit.h` | 2 | `au3/libraries/au3-wx-wrappers/FileDialog/mac/FileDialogPrivate.mm:38`; `au3/src/KeyboardCapture.cpp:16` |
| `link.h` | 2 | `au3/linux/findlib.c:8`; `buildscripts/packaging/Linux+BSD/portable/findlib.c:8` |
| `libgen.h` | 2 | `au3/linux/findlib.c:10`; `buildscripts/packaging/Linux+BSD/portable/findlib.c:10` |
| `mpg123.h` | 2 | `au3/modules/import-export/mod-mpg123/ImportMP3_MPG123.cpp:25`; `au3/tests/Mp3FileReader.cpp:13` |
| `opus/opus.h` | 2 | `au3/modules/import-export/mod-opus/ExportOpus.cpp:29`; `au3/modules/import-export/mod-opus/ImportOpus.cpp:31` |
| `../images/AudacityLogo.xpm` | 2 | `au3/modules/nyquist/mod-nyq-bench/NyqBench.cpp:34`; `au3/src/MixerBoard.cpp:59` |
| `../images/Cursors.h` | 2 | `au3/src/AdornedRulerPanel.cpp:33`; `au3/src/TrackPanel.cpp:92` |
| `crtdbg.h` | 2 | `au3/src/AudacityHeaders.h:64`; `src/app/winleaktracker.cpp:9` |
| `blockfile/SimpleBlockFile.h` | 2 | `au3/src/Dependencies.cpp:49`; `au3/tests/SimpleBlockFileTest.cpp:6` |
| `Carbon/Carbon.h` | 2 | `au3/src/effects/audiounits/AUControl.h:14`; `au3/src/effects/VST/VSTControlOSX.h:15` |
| `AudioUnit/AudioComponent.h` | 2 | `au3/src/effects/audiounits/AUControl.h:20`; `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitcontrol.h:9` |
| `AudioUnit/AUCocoaUIView.h` | 2 | `au3/src/effects/audiounits/AUControl.mm:26`; `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitcontrol.mm:10` |
| `CoreAudioKit/CoreAudioKit.h` | 2 | `au3/src/effects/audiounits/AUControl.mm:27`; `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitcontrol.mm:8` |
| `audioreader.h` | 2 | `au3/src/effects/ScoreAlignDialog.cpp:42`; `au3/src/menus/TrackMenus.cpp:40` |
| `scorealign.h` | 2 | `au3/src/effects/ScoreAlignDialog.cpp:43`; `au3/src/menus/TrackMenus.cpp:41` |
| `scorealign-glue.h` | 2 | `au3/src/effects/ScoreAlignDialog.cpp:44`; `au3/src/menus/TrackMenus.cpp:42` |
| `vamp-hostsdk/PluginLoader.h` | 2 | `au3/src/effects/vamp/LoadVamp.h:18`; `au3/src/effects/vamp/VampEffect.h:15` |
| `gdk/gdk.h` | 2 | `au3/src/effects/VST3/internal/x11/RunLoop.h:19`; `au3/src/effects/VST3/internal/x11/SocketWindow.cpp:14` |
| `Meter.h` | 2 | `au3/src/ProjectAudioManager.cpp:24`; `au3/src/widgets/MeterPanelBase.cpp:12` |
| `../../../../images/Cursors.h` | 2 | `au3/src/tracks/labeltrack/ui/LabelGlyphHandle.cpp:23`; `au3/src/tracks/labeltrack/ui/LabelTextHandle.cpp:23` |
| `framework/multiwindows/singleinstance.h` | 2 | `src/app/guiapp.h:13`; `src/app/main.cpp:14` |
| `framework/global/iapplicationeventcontroller.h` | 2 | `src/appshell/appshellmodule.cpp:26`; `src/appshell/internal/applicationactioncontroller.h:31` |
| `framework/dockwindow/idockwindowprovider.h` | 2 | `src/appshell/internal/appshellcommandsstate.h:13`; `src/appshell/qml/Audacity/AppShell/projectpagemodel.h:10` |
| `ui/imainwindow.h` | 2 | `src/appshell/internal/platform/win/winframelesswindowcontroller.h:32`; `src/appshell/qml/Audacity/AppShell/appmenumodel.h:37` |
| `global/io/ifilesystem.h` | 2 | `src/appshell/internal/sessionsmanager.h:28`; `src/project/internal/projectautosaver.h:29` |
| `framework/dockwindow/dockcommands.h` | 2 | `src/appshell/qml/Audacity/AppShell/appmenumodel.cpp:27`; `src/appshell/qml/Audacity/AppShell/projectpagemodel.cpp:8` |
| `framework/extensions/extensionscommands.h` | 2 | `src/appshell/qml/Audacity/AppShell/appmenumodel.cpp:28`; `src/extensions/audacityextensionsmodule.cpp:5` |
| `workspace/qml/Muse/Workspace/workspacesmenumodel.h` | 2 | `src/appshell/qml/Audacity/AppShell/appmenumodel.cpp:45`; `src/projectscene/view/toolbars/workspacestoolbarmodel.cpp:11` |
| `update/iupdateconfiguration.h` | 2 | `src/appshell/qml/Audacity/AppShell/appmenumodel.h:55`; `src/preferences/qml/Audacity/Preferences/updatepreferencesmodel.h:29` |
| `framework/uicomponents/qml/Muse/UiComponents/internal/tableviewheader.h` | 2 | `src/appshell/qml/Audacity/AppShell/autorecoverymodel.cpp:10`; `src/effects/effects_base/view/pluginmanagertableviewverticalheader.h:7` |
| `framework/uicomponents/qml/Muse/UiComponents/abstracttableviewmodel.h` | 2 | `src/appshell/qml/Audacity/AppShell/autorecoverymodel.h:12`; `src/effects/effects_base/view/pluginmanagertableviewmodel.h:12` |
| `ui/internal/themeconverter.h` | 2 | `src/appshell/qml/Audacity/AppShell/FirstLaunchSetup/themespagemodel.cpp:23`; `src/preferences/qml/Audacity/Preferences/appearancepreferencesmodel.cpp:24` |
| `objbase.h` | 2 | `src/au3audio/internal/platform/windows/windowssystemaudiodeviceslistener.cpp:8`; `thirdparty/portmixer/src/px_win_ds.c:44` |
| `framework/cloud/icloudconfiguration.h` | 2 | `src/au3cloud/internal/au3cloudconfiguration.h:7`; `src/au3cloud/internal/downloadmanager.h:17` |
| `thirdparty/kors_logger/src/log_base.h` | 2 | `src/au3cloud/internal/downloadmanager.cpp:15`; `src/trackedit/internal/au3/au3tracksinteraction.cpp:33` |
| `framework/network/inetworkmanagercreator.h` | 2 | `src/au3cloud/internal/downloadmanager.h:18`; `src/usageinfo/internal/usageinfoservice.h:10` |
| `framework/ui/tests/mocks/navigationmocks.h` | 2 | `src/context/tests/appshortcutsscopes_tests.cpp:9`; `src/trackedit/tests/tracknavigationcontroller_tests.cpp:13` |
| `types/number.h` | 2 | `src/effects/builtin_collection/filtercurveeq/filtercurveeqviewmodel.cpp:17`; `src/spectrogram/view/spectrogramviewservice.cpp:7` |
| `framework/audioplugins/iaudiopluginmetareader.h` | 2 | `src/effects/effects_base/internal/au3/au3audiopluginmetareader.h:2`; `src/effects/extensions/internal/extensioneffectsmetareader.h:9` |
| `framework/audioplugins/iaudiopluginsscanner.h` | 2 | `src/effects/effects_base/internal/au3/au3audiopluginscanner.h:7`; `src/effects/extensions/internal/extensioneffectsscanner.h:9` |
| `global/io/file.h` | 2 | `src/effects/effects_base/internal/effectconfigsettings.cpp:7`; `src/effects/effects_base/internal/effectpresetsprovider.cpp:7` |
| `ui/qml/Muse/Ui/navigationpanel.h` | 2 | `src/effects/effects_base/view/realtimeeffectviewerdialogmodel.h:16`; `src/trackedit/view/tracknavigationmodel.h:7` |
| `framework/extensions/extensionbundle.h` | 2 | `src/effects/extensions/internal/extensioneffectsrepository.cpp:12`; `src/extensions/api/nativeapi.cpp:14` |
| `framework/extensions/iextensionsregister.h` | 2 | `src/effects/extensions/internal/extensioneffectsrepository.h:9`; `src/effects/extensions/internal/extensioneffectsscanner.h:10` |
| `stdbool.h` | 2 | `src/effects/nyquist/libnyquist/nyx.c:18`; `src/extensions/native/nativeextension.h:6` |
| `framework/global/api/iapiregister.h` | 2 | `src/extensions/audacityextensionsmodule.cpp:7`; `src/trackedit/trackeditmodule.cpp:29` |
| `framework/rcommand/enumcontract.h` | 2 | `src/importexport/export/exportcommands.h:12`; `src/trackedit/trackeditcommands.h:11` |
| `interactive/iinteractive.h` | 2 | `src/importexport/import/internal/au3/tempodetection.h:10`; `src/project/internal/opensaveprojectscenario.cpp:26` |
| `framework/cloud/musescorecom/imusescorecomservice.h` | 2 | `src/project/internal/opensaveprojectscenario.h:32`; `src/project/view/projectspagemodel.h:31` |
| `framework/cloud/audiocom/iaudiocomservice.h` | 2 | `src/project/internal/opensaveprojectscenario.h:34`; `src/project/view/projectspagemodel.h:32` |
| `uicomponents/qml/Muse/UiComponents/internal/tableviewcell.h` | 2 | `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewtimecodecell.h:11`; `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewtrackcell.h:9` |
| `global/types/secs.h` | 2 | `src/trackedit/iclipsinteraction.h:7`; `src/trackedit/internal/trackeditinteraction.h:7` |
| `ui/qml/Muse/Ui/navigationsection.h` | 2 | `src/trackedit/tests/tracknavigationmodel_tests.cpp:17`; `src/trackedit/view/tracknavigationmodel.h:5` |
| `ui/qml/Muse/Ui/navigationcontrol.h` | 2 | `src/trackedit/tests/tracknavigationmodel_tests.cpp:18`; `src/trackedit/view/tracknavigationmodel.h:8` |
| `pa_win_ds.h` | 2 | `thirdparty/portmixer/cmake/CheckPaWinDS_GetDeviceGUID/check.c:3`; `thirdparty/portmixer/src/px_win_ds.c:48` |
| `pa_win_wmme.h` | 2 | `thirdparty/portmixer/cmake/CheckPaWinMME_GetStreamInputHandle/check.c:3`; `thirdparty/portmixer/src/px_win_wmme.c:42` |
| `google_breakpad/processor/basic_source_line_resolver.h` | 1 | `au3/crashreporter/CrashReportApp.cpp:13` |
| `google_breakpad/processor/minidump_processor.h` | 1 | `au3/crashreporter/CrashReportApp.cpp:15` |
| `google_breakpad/processor/process_state.h` | 1 | `au3/crashreporter/CrashReportApp.cpp:16` |
| `google_breakpad/processor/minidump.h` | 1 | `au3/crashreporter/CrashReportApp.cpp:17` |
| `processor/stackwalk_common.h` | 1 | `au3/crashreporter/CrashReportApp.cpp:18` |
| `client/windows/sender/crash_report_sender.h` | 1 | `au3/crashreporter/CrashReportApp.cpp:27` |
| `common/linux/http_upload.h` | 1 | `au3/crashreporter/CrashReportApp.cpp:62` |
| `mmsystem.h` | 1 | `au3/libraries/au3-audio-devices/DeviceChange.cpp:30` |
| `audioclient.h` | 1 | `au3/libraries/au3-audio-devices/DeviceChange.cpp:32` |
| `pa_asio.h` | 1 | `au3/libraries/au3-audio-devices/DeviceManager.cpp:18` |
| `malloc.h` | 1 | `au3/libraries/au3-audio-io/AudioIO.cpp:81` |
| `alloca.h` | 1 | `au3/libraries/au3-audio-io/AudioIO.cpp:85` |
| `sys/wait.h` | 1 | `au3/libraries/au3-basic-ui/BasicUI.cpp:22` |
| `client/mac/handler/exception_handler.h` | 1 | `au3/libraries/au3-breakpad-configurer/internal/unix/CrashReportContext.cpp:21` |
| `client/linux/handler/exception_handler.h` | 1 | `au3/libraries/au3-breakpad-configurer/internal/unix/CrashReportContext.cpp:23` |
| `client/windows/handler/exception_handler.h` | 1 | `au3/libraries/au3-breakpad-configurer/internal/win32/CrashReportContext.cpp:20` |
| `sbsms.h` | 1 | `au3/libraries/au3-builtin-effects/SBSMSBase.cpp:15` |
| `rapidjson/reader.h` | 1 | `au3/libraries/au3-cloud-audiocom/sync/CloudSyncDTO.cpp:18` |
| `client/crashpad_client.h` | 1 | `au3/libraries/au3-crashpad-configurer/CrashpadConfigurer.cpp:2` |
| `client/crash_report_database.h` | 1 | `au3/libraries/au3-crashpad-configurer/CrashpadConfigurer.cpp:4` |
| `client/settings.h` | 1 | `au3/libraries/au3-crashpad-configurer/CrashpadConfigurer.cpp:5` |
| `sys/mount.h` | 1 | `au3/libraries/au3-files/FileNames.cpp:798` |
| `sys/statfs.h` | 1 | `au3/libraries/au3-files/FileNames.cpp:810` |
| `/usr/include/linux/magic.h` | 1 | `au3/libraries/au3-files/FileNames.cpp:811` |
| `fileapi.h` | 1 | `au3/libraries/au3-files/FileNames.cpp:823` |
| `Lmcons.h` | 1 | `au3/libraries/au3-files/PlatformCompatibility.cpp:20` |
| `pwd.h` | 1 | `au3/libraries/au3-files/PlatformCompatibility.cpp:23` |
| `WinSock2.h` | 1 | `au3/libraries/au3-ipc/internal/ipc-types.h:16` |
| `WS2tcpip.h` | 1 | `au3/libraries/au3-ipc/internal/ipc-types.h:17` |
| `sys/select.h` | 1 | `au3/libraries/au3-ipc/internal/ipc-types.h:21` |
| `sys/socket.h` | 1 | `au3/libraries/au3-ipc/internal/ipc-types.h:22` |
| `netinet/in.h` | 1 | `au3/libraries/au3-ipc/internal/ipc-types.h:23` |
| `poll.h` | 1 | `au3/libraries/au3-ipc/internal/ipc-types.h:25` |
| `lv2/uri-map/uri-map.h` | 1 | `au3/libraries/au3-lv2/LV2FeaturesList.h:18` |
| `lv2/atom/forge.h` | 1 | `au3/libraries/au3-lv2/LV2Ports.h:27` |
| `zix/ring.h` | 1 | `au3/libraries/au3-lv2/LV2Ports.h:28` |
| `lv2/atom/atom.h` | 1 | `au3/libraries/au3-lv2/LV2Symbols.cpp:13` |
| `lv2/midi/midi.h` | 1 | `au3/libraries/au3-lv2/LV2Symbols.cpp:16` |
| `lv2/parameters/parameters.h` | 1 | `au3/libraries/au3-lv2/LV2Symbols.cpp:18` |
| `lv2/port-groups/port-groups.h` | 1 | `au3/libraries/au3-lv2/LV2Symbols.cpp:19` |
| `lv2/port-props/port-props.h` | 1 | `au3/libraries/au3-lv2/LV2Symbols.cpp:20` |
| `lv2/presets/presets.h` | 1 | `au3/libraries/au3-lv2/LV2Symbols.cpp:21` |
| `lv2/resize-port/resize-port.h` | 1 | `au3/libraries/au3-lv2/LV2Symbols.cpp:22` |
| `lv2/time/time.h` | 1 | `au3/libraries/au3-lv2/LV2Symbols.cpp:23` |
| `lv2/units/units.h` | 1 | `au3/libraries/au3-lv2/LV2Symbols.cpp:24` |
| `lv2/instance-access/instance-access.h` | 1 | `au3/libraries/au3-lv2/LV2UIFeaturesList.cpp:16` |
| `lv2/data-access/data-access.h` | 1 | `au3/libraries/au3-lv2/LV2UIFeaturesList.h:7` |
| `lv2/core/attributes.h` | 1 | `au3/libraries/au3-lv2/LV2Wrapper.h:24` |
| `lv2/state/state.h` | 1 | `au3/libraries/au3-lv2/LV2Wrapper.h:26` |
| `immintrin.h` | 1 | `au3/libraries/au3-math/float_cast.h:114` |
| `soxr.h` | 1 | `au3/libraries/au3-math/Resample.cpp:29` |
| `rapidjson/rapidjson.h` | 1 | `au3/libraries/au3-musehub/MuseHubService.cpp:20` |
| `porttime.h` | 1 | `au3/libraries/au3-note-track/MIDIPlay.cpp:363` |
| `mach/mach_time.h` | 1 | `au3/libraries/au3-note-track/MIDIPlay.cpp:377` |
| `profileapi.h` | 1 | `au3/libraries/au3-note-track/MIDIPlay.cpp:401` |
| `sysinfoapi.h` | 1 | `au3/libraries/au3-note-track/MIDIPlay.cpp:403` |
| `timeapi.h` | 1 | `au3/libraries/au3-note-track/MIDIPlay.cpp:404` |
| `nyquist/xlisp/xlisp.h` | 1 | `au3/libraries/au3-nyquist-effects/NyquistBase.cpp:35` |
| `io.h` | 1 | `au3/libraries/au3-project-file-io/ProjectFileIO.cpp:21` |
| `Host.h` | 1 | `au3/libraries/au3-registries/AttachedVirtualFunction.h:106` |
| `SpecialHost.h` | 1 | `au3/libraries/au3-registries/AttachedVirtualFunction.h:120` |
| `rapidjson/prettywriter.h` | 1 | `au3/libraries/au3-sentry-reporting/SentryReport.cpp:23` |
| `machine/endian.h` | 1 | `au3/libraries/au3-string-utils/3party/fast_float.h:140` |
| `sys/byteorder.h` | 1 | `au3/libraries/au3-string-utils/3party/fast_float.h:142` |
| `endian.h` | 1 | `au3/libraries/au3-string-utils/3party/fast_float.h:144` |
| `CoreFoundation/CFPreferences.h` | 1 | `au3/libraries/au3-strings/Languages.cpp:75` |
| `ClassicThemeAsCeeCode.h` | 1 | `au3/libraries/au3-theme-resources/ClassicThemeAsCeeCode.cpp:16` |
| `DarkThemeAsCeeCode.h` | 1 | `au3/libraries/au3-theme-resources/DarkThemeAsCeeCode.cpp:16` |
| `HighContrastThemeAsCeeCode.h` | 1 | `au3/libraries/au3-theme-resources/HighContrastThemeAsCeeCode.cpp:16` |
| `LightThemeAsCeeCode.h` | 1 | `au3/libraries/au3-theme-resources/LightThemeAsCeeCode.cpp:16` |
| `arm64_neon.h` | 1 | `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes_neon.h:8` |
| `arm_neon.h` | 1 | `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes_neon.h:12` |
| `CoreFoundation/CFBase.h` | 1 | `au3/libraries/au3-utility/CFResources.h:22` |
| `public.sdk/source/vst/hosting/hostclasses.h` | 1 | `au3/libraries/au3-vst3/AudacityVst3HostApplication.cpp:6` |
| `pluginterfaces/vst/ivsthostapplication.h` | 1 | `au3/libraries/au3-vst3/AudacityVst3HostApplication.h:2` |
| `pluginterfaces/vst/ivstpluginterfacesupport.h` | 1 | `au3/libraries/au3-vst3/AudacityVst3HostApplication.h:4` |
| `pluginterfaces/vst/ivstmessage.h` | 1 | `au3/libraries/au3-vst3/internal/ConnectionProxy.h:14` |
| `pluginterfaces/base/futils.h` | 1 | `au3/libraries/au3-vst3/memorystream.cpp:38` |
| `pluginterfaces/base/ibstream.h` | 1 | `au3/libraries/au3-vst3/memorystream.h:38` |
| `sys/utsname.h` | 1 | `au3/libraries/au3-vst3/module_linux.cpp:43` |
| `public.sdk/source/vst/vstpresetfile.h` | 1 | `au3/libraries/au3-vst3/VST3Utils.h:18` |
| `pluginterfaces/vst/ivstprocesscontext.h` | 1 | `au3/libraries/au3-vst3/VST3Wrapper.h:6` |
| `omp.h` | 1 | `au3/libraries/au3-wave-track/WaveClip.cpp:35` |
| `expat.h` | 1 | `au3/libraries/au3-xml/XMLFileReader.cpp:23` |
| `libavcodec/avcodec.h` | 1 | `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/generator/generator.cpp:1` |
| `libavformat/avformat.h` | 1 | `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/generator/generator.cpp:2` |
| `libavutil/avutil.h` | 1 | `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/generator/generator.cpp:3` |
| `libavutil/fifo.h` | 1 | `au3/modules/import-export/mod-ffmpeg/lib-ffmpeg-support/generator/generator.cpp:4` |
| `FLAC++/encoder.h` | 1 | `au3/modules/import-export/mod-flac/ExportFLAC.cpp:32` |
| `FLAC++/decoder.h` | 1 | `au3/modules/import-export/mod-flac/ImportFLAC.cpp:34` |
| `twolame.h` | 1 | `au3/modules/import-export/mod-mp2/ExportMP2.cpp:64` |
| `lame/lame.h` | 1 | `au3/modules/import-export/mod-mp3/ExportMP3.cpp:84` |
| `winsock2.h` | 1 | `au3/modules/import-export/mod-mp3/ExportMP3.cpp:96` |
| `vorbis/vorbisenc.h` | 1 | `au3/modules/import-export/mod-ogg/ExportOGG.cpp:30` |
| `vorbis/vorbisfile.h` | 1 | `au3/modules/import-export/mod-ogg/ImportOGG.cpp:46` |
| `ogg/ogg.h` | 1 | `au3/modules/import-export/mod-opus/ExportOpus.cpp:28` |
| `opus/opus_multistream.h` | 1 | `au3/modules/import-export/mod-opus/ExportOpus.cpp:30` |
| `opus/opusfile.h` | 1 | `au3/modules/import-export/mod-opus/ImportOpus.cpp:30` |
| `../images/AudacityLogoWithName.xpm` | 1 | `au3/src/AboutDialog.cpp:45` |
| `RevisionIdent.h` | 1 | `au3/src/AboutDialog.cpp:56` |
| `vld.h` | 1 | `au3/src/AudacityApp.cpp:22` |
| `sys/file.h` | 1 | `au3/src/AudacityApp.cpp:56` |
| `../images/Audacity-splash.xpm` | 1 | `au3/src/AudacityApp.cpp:157` |
| `glib-object.h` | 1 | `au3/src/AudacityApp.cpp:622` |
| `ApplicationServices/ApplicationServices.h` | 1 | `au3/src/AudacityApp.cpp:834` |
| `sys/ipc.h` | 1 | `au3/src/AudacityApp.cpp:2048` |
| `sys/sem.h` | 1 | `au3/src/AudacityApp.cpp:2050` |
| `sys/shm.h` | 1 | `au3/src/AudacityApp.cpp:2051` |
| `AppKit/NSApplication.h` | 1 | `au3/src/AudacityApp.mm:4` |
| `../images/Help.xpm` | 1 | `au3/src/AudacityFileConfig.cpp:16` |
| `Audacity.h` | 1 | `au3/src/Dependencies.cpp:36` |
| `AmplifyBase.h` | 1 | `au3/src/effects/Amplify.h:17` |
| `AudioUnit/AudioUnitCarbonView.h` | 1 | `au3/src/effects/audiounits/AUControl.mm:30` |
| `ClickRemovalBase.h` | 1 | `au3/src/effects/ClickRemoval.h:13` |
| `DtmfBase.h` | 1 | `au3/src/effects/DtmfGen.h:16` |
| `LoudnessBase.h` | 1 | `au3/src/effects/Loudness.h:19` |
| `NoiseBase.h` | 1 | `au3/src/effects/Noise.h:15` |
| `NoiseReductionBase.h` | 1 | `au3/src/effects/NoiseReduction.h:15` |
| `NormalizeBase.h` | 1 | `au3/src/effects/Normalize.h:14` |
| `Fade.h` | 1 | `au3/src/effects/RegisterBuiltinEffects.cpp:11` |
| `Invert.h` | 1 | `au3/src/effects/RegisterBuiltinEffects.cpp:12` |
| `Repair.h` | 1 | `au3/src/effects/RegisterBuiltinEffects.cpp:14` |
| `Reverse.h` | 1 | `au3/src/effects/RegisterBuiltinEffects.cpp:15` |
| `StereoToMono.h` | 1 | `au3/src/effects/RegisterBuiltinEffects.cpp:16` |
| `ReverbBase.h` | 1 | `au3/src/effects/Reverb.h:14` |
| `ScoreAlignParams.h` | 1 | `au3/src/effects/ScoreAlignDialog.h:17` |
| `vamp-hostsdk/Plugin.h` | 1 | `au3/src/effects/vamp/VampEffect.cpp:17` |
| `vamp-hostsdk/PluginChannelAdapter.h` | 1 | `au3/src/effects/vamp/VampEffect.cpp:19` |
| `vamp-hostsdk/PluginInputDomainAdapter.h` | 1 | `au3/src/effects/vamp/VampEffect.cpp:20` |
| `gtk/gtkx.h` | 1 | `au3/src/effects/VST3/internal/x11/SocketWindow.cpp:20` |
| `glib.h` | 1 | `au3/src/effects/VST3/internal/x11/SocketWindow.h:14` |
| `../images/MusicalInstruments.h` | 1 | `au3/src/MixerBoard.cpp:56` |
| `../images/AudacityLogo48x48.xpm` | 1 | `au3/src/MixerBoard.cpp:61` |
| `BlockFile.h` | 1 | `au3/src/ProjectFSCK.cpp:16` |
| `../images/WhatsNewBtn.jpeg.h` | 1 | `au3/src/WhatsNewDialog.cpp:31` |
| `../images/MuseHub.jpeg.h` | 1 | `au3/src/WhatsNewDialog.cpp:33` |
| `../../images/SpeakerMenu.xpm` | 1 | `au3/src/widgets/MeterPanel.cpp:188` |
| `../../images/MicMenu.xpm` | 1 | `au3/src/widgets/MeterPanel.cpp:190` |
| `app_config.h` | 1 | `src/app/appfactory.cpp:10` |
| `framework/diagnostics/diagnosticsmodule.h` | 1 | `src/app/appfactory.cpp:11` |
| `framework/draw/drawmodule.h` | 1 | `src/app/appfactory.cpp:13` |
| `framework/actions/actionsmodule.h` | 1 | `src/app/appfactory.cpp:14` |
| `framework/rcommand/rcommandmodule.h` | 1 | `src/app/appfactory.cpp:15` |
| `framework/audioplugins/audiopluginsmodule.h` | 1 | `src/app/appfactory.cpp:16` |
| `framework/interactive/interactivemodule.h` | 1 | `src/app/appfactory.cpp:17` |
| `framework/ui/uimodule.h` | 1 | `src/app/appfactory.cpp:18` |
| `framework/shortcuts_v2/shortcutsmodule.h` | 1 | `src/app/appfactory.cpp:19` |
| `framework/accessibility/accessibilitymodule.h` | 1 | `src/app/appfactory.cpp:20` |
| `framework/dockwindow/dockmodule.h` | 1 | `src/app/appfactory.cpp:22` |
| `framework/toast/toastmodule.h` | 1 | `src/app/appfactory.cpp:23` |
| `framework/cloud/cloudmodule.h` | 1 | `src/app/appfactory.cpp:24` |
| `framework/network/networkmodule.h` | 1 | `src/app/appfactory.cpp:25` |
| `framework/update/updatemodule.h` | 1 | `src/app/appfactory.cpp:27` |
| `framework/stubs/update/updatestubmodule.h` | 1 | `src/app/appfactory.cpp:29` |
| `framework/learn/learnmodule.h` | 1 | `src/app/appfactory.cpp:32` |
| `framework/stubs/learn/learnmodule.h` | 1 | `src/app/appfactory.cpp:34` |
| `framework/languages/languagesmodule.h` | 1 | `src/app/appfactory.cpp:36` |
| `framework/workspace/workspacemodule.h` | 1 | `src/app/appfactory.cpp:37` |
| `framework/multiwindows/multiwindowsmodule.h` | 1 | `src/app/appfactory.cpp:38` |
| `testflow/testflowmodule.h` | 1 | `src/app/appfactory.cpp:101` |
| `framework/extensions/extensionsmodule.h` | 1 | `src/app/appfactory.cpp:105` |
| `framework/stubs/extensions/extensionsstubmodule.h` | 1 | `src/app/appfactory.cpp:109` |
| `global/logger.h` | 1 | `src/app/cmdoptions.h:13` |
| `global/io/dir.h` | 1 | `src/app/commandlineparser.cpp:11` |
| `framework/global/logger.h` | 1 | `src/app/commandlineparser.h:10` |
| `framework/ui/internal/guiapplication.h` | 1 | `src/app/guiapp.h:14` |
| `objc/runtime.h` | 1 | `src/app/internal/platform/macos/backgroundprocess.mm:7` |
| `shellapi.h` | 1 | `src/app/main.cpp:23` |
| `global/internal/baseapplication.h` | 1 | `src/app/pluginregistrationapp.h:8` |
| `framework/testflow/itestflow.h` | 1 | `src/app/testflowrunner.cpp:15` |
| `framework/testflow/itestflowconfiguration.h` | 1 | `src/app/testflowrunner.h:8` |
| `dbghelp.h` | 1 | `src/app/winleaktracker.cpp:12` |
| `framework/update/iappupdateservice.h` | 1 | `src/appshell/internal/applicationactioncontroller.h:37` |
| `extensions/iextensioninstaller.h` | 1 | `src/appshell/internal/applicationactioncontroller.h:46` |
| `framework/dockwindow/idockwindow.h` | 1 | `src/appshell/internal/appshellcommandsstate.cpp:7` |
| `windowsx.h` | 1 | `src/appshell/internal/platform/win/winframelesswindowcontroller.cpp:31` |
| `dwmapi.h` | 1 | `src/appshell/internal/platform/win/winframelesswindowcontroller.cpp:32` |
| `ui/iuicontextconfiguration.h` | 1 | `src/appshell/internal/platform/win/winframelesswindowcontroller.h:31` |
| `update/iappupdatescenario.h` | 1 | `src/appshell/internal/startupscenario.h:34` |
| `global/async/promise.h` | 1 | `src/appshell/istartupscenario.h:28` |
| `framework/update/iupdateconfiguration.h` | 1 | `src/appshell/qml/Audacity/AppShell/aboutmodel.h:13` |
| `framework/diagnostics/diagnosticscommands.h` | 1 | `src/appshell/qml/Audacity/AppShell/appmenumodel.cpp:26` |
| `framework/testflow/testflowcommands.h` | 1 | `src/appshell/qml/Audacity/AppShell/appmenumodel.cpp:29` |
| `framework/update/updatecommands.h` | 1 | `src/appshell/qml/Audacity/AppShell/appmenumodel.cpp:30` |
| `extensions/iextensionsprovider.h` | 1 | `src/appshell/qml/Audacity/AppShell/appmenumodel.h:54` |
| `private/qkeymapper_p.h` | 1 | `src/appshell/qml/Audacity/AppShell/navigableappmenumodel.cpp:29` |
| `multiwindows/tests/mocks/multiwindowsprovidermock.h` | 1 | `src/appshell/tests/factoryreset_actioncontroller_tests.cpp:13` |
| `framework/global/timer.h` | 1 | `src/au3audio/internal/au3audioiolistener.h:7` |
| `global/types/ratio.h` | 1 | `src/audio/internal/audiometer.cpp:12` |
| `audio/common/iaudiothreadsecurer.h` | 1 | `src/audio/internal/audiothreadsecurer.h:9` |
| `framework/shortcuts_v2/ishortcutsresolver.h` | 1 | `src/context/internal/appshortcutsscopes.h:9` |
| `framework/shortcuts_v2/shortcutcontext.h` | 1 | `src/context/internal/uicontextresolver.cpp:25` |
| `framework/extensions/iextensioncontextresolver.h` | 1 | `src/context/internal/uicontextresolver.h:26` |
| `framework/shortcuts_v2/internal/shortcutsresolver.h` | 1 | `src/context/tests/appshortcutsscopes_tests.cpp:7` |
| `framework/ui/uiaction.h` | 1 | `src/context/uicontext.h:24` |
| `CoreFoundation/CoreFoundation.h` | 1 | `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitviewmodel.cpp:14` |
| `pthread.h` | 1 | `src/effects/audio_unit/qml/Audacity/AudioUnit/audiounitviewmodel.cpp:16` |
| `framework/diagnostics/idiagnosticspathsregister.h` | 1 | `src/effects/effects_base/effectsmodule.cpp:12` |
| `framework/audioplugins/audiopluginstypes.h` | 1 | `src/effects/effects_base/effectstypes.h:14` |
| `framework/audioplugins/iaudiopluginsloadguard.h` | 1 | `src/effects/effects_base/internal/au3effectloader.h:11` |
| `framework/audioplugins/iaudiopluginsconfiguration.h` | 1 | `src/effects/effects_base/internal/effectsprovider.h:13` |
| `framework/audioplugins/iknownaudiopluginsmigrationregister.h` | 1 | `src/effects/effects_base/internal/knownaudiopluginsconfigurator.h:8` |
| `audioplugins/internal/knownaudiopluginsmigrationregister.h` | 1 | `src/effects/effects_base/tests/pluginmigration_tests.cpp:11` |
| `ui/iuiengine.h` | 1 | `src/effects/effects_base/view/effectsuiengine.h:11` |
| `uicomponents/qml/Muse/UiComponents/dialogview.h` | 1 | `src/effects/effects_base/view/realtimeeffectviewerdialogmodel.h:17` |
| `framework/extensions/iextensionsession.h` | 1 | `src/effects/extensions/internal/extensioneffectruntime.h:12` |
| `X11/Xlib.h` | 1 | `src/effects/lv2/view/lv2viewmodel.cpp:32` |
| `direct.h` | 1 | `src/effects/nyquist/libnyquist/nyx.c:24` |
| `switches.h` | 1 | `src/effects/nyquist/libnyquist/nyx.c:31` |
| `xlisp.h` | 1 | `src/effects/nyquist/libnyquist/nyx.c:32` |
| `cext.h` | 1 | `src/effects/nyquist/libnyquist/nyx.c:33` |
| `sound.h` | 1 | `src/effects/nyquist/libnyquist/nyx.c:36` |
| `samples.h` | 1 | `src/effects/nyquist/libnyquist/nyx.c:37` |
| `falloc.h` | 1 | `src/effects/nyquist/libnyquist/nyx.c:38` |
| `dirent.h` | 1 | `src/effects/nyquist/libnyquist/nyx.c:1538` |
| `vst/ivstplugininstance.h` | 1 | `src/effects/vst/internal/musevstplugininstance.h:7` |
| `vst/internal/vstinstancesregister.h` | 1 | `src/effects/vst/internal/musevstpluginsregister.h:9` |
| `framework/vst/ivstinstancesregister.h` | 1 | `src/effects/vst/internal/vst3viewlauncher.h:8` |
| `global/concurrency/taskscheduler.h` | 1 | `src/extensions/native/nativelibrary.cpp:21` |
| `LoopTempoEstimator/LteTypes.h` | 1 | `src/importexport/import/internal/au3/lteaudioreaderbridge.h:5` |
| `LoopTempoEstimator/LoopTempoEstimator.h` | 1 | `src/importexport/import/internal/au3/tempodetection.cpp:9` |
| `framework/global/stringsearch.h` | 1 | `src/macromanager/qml/Audacity/MacroManager/commandsearch.cpp:11` |
| `global/async/processevents.h` | 1 | `src/macromanager/tests/macroscommandscontroller_tests.cpp:10` |
| `shortcuts_v2/tests/mocks/commandshortcutsregistermock.h` | 1 | `src/macromanager/tests/macroscommandscontroller_tests.cpp:18` |
| `interactive/iplatforminteractive.h` | 1 | `src/musehub/qml/Audacity/MuseHub/geteffectsmodel.h:12` |
| `framework/interactive/tests/mocks/interactivemock.h` | 1 | `src/playback/tests/playbackcontroller_tests.cpp:8` |
| `languages/languageserrors.h` | 1 | `src/preferences/qml/Audacity/Preferences/generalpreferencesmodel.cpp:23` |
| `framework/languages/ilanguagesconfiguration.h` | 1 | `src/preferences/qml/Audacity/Preferences/generalpreferencesmodel.h:33` |
| `framework/languages/ilanguagesservice.h` | 1 | `src/preferences/qml/Audacity/Preferences/generalpreferencesmodel.h:34` |
| `framework/shortcuts_v2/ishortcutsconfiguration.h` | 1 | `src/preferences/qml/Audacity/Preferences/generalpreferencesmodel.h:35` |
| `audio/main/iaudioconfiguration.h` | 1 | `src/preferences/qml/Audacity/Preferences/playbackpreferencesmodel.h:11` |
| `io/dir.h` | 1 | `src/preferences/qml/Audacity/Preferences/pluginpreferencesmodel.cpp:7` |
| `serialization/xmlstreamwriter.h` | 1 | `src/project/internal/au3/au3metadata.cpp:4` |
| `serialization/xmlstreamreader.h` | 1 | `src/project/internal/au3/au3metadata.cpp:6` |
| `io/buffer.h` | 1 | `src/project/internal/au3/au3metadata.cpp:7` |
| `framework/global/io/ioretcodes.h` | 1 | `src/project/internal/audacityproject.cpp:5` |
| `cloud/clouderrors.h` | 1 | `src/project/internal/opensaveprojectscenario.cpp:24` |
| `types/uri.h` | 1 | `src/project/internal/opensaveprojectscenario.cpp:29` |
| `framework/cloud/qml/Muse/Cloud/enums.h` | 1 | `src/project/internal/opensaveprojectscenario.h:35` |
| `multiwindows/iprojectprovider.h` | 1 | `src/project/internal/projectprovider.h:4` |
| `framework/multiwindows/resourcelockguard.h` | 1 | `src/project/internal/recentfilescontroller.cpp:27` |
| `progress.h` | 1 | `src/project/types/projecttypes.h:33` |
| `uicomponents/view/modelutils.h` | 1 | `src/project/view/abstractitemmodel.cpp:23` |
| `ui/view/musicalsymbolcodes.h` | 1 | `src/project/view/newprojectmodel.cpp:24` |
| `uicomponents/qml/Muse/UiComponents/quickpaintedview.h` | 1 | `src/project/view/pixmapprojectthumbnailview.h:26` |
| `global/io/ioretcodes.h` | 1 | `src/projectrecovery/internal/projectrepairer.cpp:10` |
| `framework/global/async/processevents.h` | 1 | `src/projectrecovery/tests/projectrecoveryservice_tests.cpp:9` |
| `global/io/internal/filesystem.h` | 1 | `src/projectrecovery/tests/projectrepairer_tests.cpp:11` |
| `framework/ui/iuicontextconfiguration.h` | 1 | `src/projectscene/internal/projectsceneconfiguration.cpp:8` |
| `rcommand/commandtypes.h` | 1 | `src/projectscene/internal/tapholdshortcut.h:13` |
| `shortcuts_v2/icommandshortcutsregister.h` | 1 | `src/projectscene/internal/tapholdshortcut.h:14` |
| `shortcuts_v2/ishortcutsresolver.h` | 1 | `src/projectscene/internal/tapholdshortcut.h:15` |
| `types/secs.h` | 1 | `src/projectscene/iprojectviewstate.h:10` |
| `framework/ui/toolconfig.h` | 1 | `src/projectscene/view/toolbars/playbacktoolbarconfig.h:5` |
| `framework/uicomponents/qml/Muse/UiComponents/selectableitemlistmodel.h` | 1 | `src/projectscene/view/toolbars/playbacktoolbarcustomisemodel.h:7` |
| `framework/uicomponents/qml/Muse/UiComponents/abstracttoolbarmodel.h` | 1 | `src/projectscene/view/toolbars/playbacktoolbarmodel.h:5` |
| `uicomponents/qml/Muse/UiComponents/internal/tableviewheader.h` | 1 | `src/projectscene/view/tracksitemsview/labeleditor/labelstableviewverticalheader.h:9` |
| `uicomponents/qml/Muse/UiComponents/itemmultiselectionmodel.h` | 1 | `src/projectscene/view/trackspanel/paneltrackslistmodel.cpp:9` |
| `types/ratio.h` | 1 | `src/record/internal/au3/au3audioinput.cpp:18` |
| `rcommand/icommandsregister.h` | 1 | `src/record/recordmodule.cpp:9` |
| `rcommand/icommandsstate.h` | 1 | `src/record/recordmodule.cpp:10` |
| `tft/WaveletCalculator.h` | 1 | `src/spectrogram/internal/au3/au3spectrogramsettings.cpp:16` |
| `tft/TimeFrequencyCalculator.h` | 1 | `src/spectrogram/internal/au3/au3spectrogramsettings.h:10` |
| `actions/actiontypes.h` | 1 | `src/spectrogram/view/trackspectrogramcontextmenumodel.cpp:5` |
| `api/apiobject.h` | 1 | `src/trackedit/api/projectapi.h:7` |
| `global/async/notifylist.h` | 1 | `src/trackedit/itrackeditproject.h:11` |
| `ui/inavigation.h` | 1 | `src/trackedit/tests/tracknavigationmodel_tests.cpp:16` |
| `ui/tests/mocks/navigationmocks.h` | 1 | `src/trackedit/tests/tracknavigationmodel_tests.cpp:21` |
| `framework/global/logstream.h` | 1 | `src/trackedit/trackedittypes.h:11` |
| `framework/uicomponents/qml/Muse/UiComponents/itemmultiselectionmodel.h` | 1 | `src/uicomponents/qml/Audacity/UiComponents/tablesortfilterproxymodel.cpp:7` |
| `framework/uicomponents/view/modelutils.h` | 1 | `src/uicomponents/qml/Audacity/UiComponents/tablesortfilterproxymodel.cpp:9` |
| `framework/update/iupdaterequestparamsprovider.h` | 1 | `src/usageinfo/internal/usageinfoservice.h:7` |
| `framework/network/inetworkconfiguration.h` | 1 | `src/usageinfo/internal/usageinfoservice.h:11` |
| `alsa/asoundlib.h` | 1 | `thirdparty/portmixer/src/px_linux_alsa.c:41` |
| `CoreServices/CoreServices.h` | 1 | `thirdparty/portmixer/src/px_mac_coreaudio.c:38` |
| `AudioToolbox/AudioConverter.h` | 1 | `thirdparty/portmixer/src/px_mac_coreaudio.c:41` |
| `pa_mac_core.h` | 1 | `thirdparty/portmixer/src/px_mac_coreaudio.c:48` |
| `sys/ioctl.h` | 1 | `thirdparty/portmixer/src/px_unix_oss.c:46` |
| `ctype.h` | 1 | `thirdparty/portmixer/src/px_unix_oss.c:47` |
| `dsound.h` | 1 | `thirdparty/portmixer/src/px_win_ds.c:42` |
| `dsconf.h` | 1 | `thirdparty/portmixer/src/px_win_ds.c:43` |
| `unknwn.h` | 1 | `thirdparty/portmixer/src/px_win_ds.c:45` |
| `strsafe.h` | 1 | `thirdparty/portmixer/src/px_win_endpoint.c:43` |
| `initguid.h` | 1 | `thirdparty/portmixer/src/px_win_endpoint.c:45` |
| `endpointvolume.h` | 1 | `thirdparty/portmixer/src/px_win_endpoint.c:46` |

## 5. Taken-infrastructure deep-dive (per file: classes with line numbers)

Libraries the TRD takes from. Per file: every extracted class/struct definition.

### au3/libraries/au3-effects
- `au3/libraries/au3-effects/Effect.cpp` (381 ln): —
- `au3/libraries/au3-effects/Effect.h` (198 ln): `EffectParameterMethods`@19; `WaveTrack`@20; `sampleCount`@22; `EFFECTS_API`@24; `EffectWithSettings`@155
- `au3/libraries/au3-effects/EffectBase.cpp` (257 ln): —
- `au3/libraries/au3-effects/EffectBase.h` (150 ln): `ProgressDialog`@27; `EffectsProvider`@31; `EffectExecutionScenario`@32; `AudacityProject`@35; `Track`@36; `EFFECTS_API`@38
- `au3/libraries/au3-effects/EffectManager.cpp` (163 ln): —
- `au3/libraries/au3-effects/EffectManager.h` (121 ln): `AudacityProject`@24; `CommandContext`@25; `ComponentInterfaceSymbol`@26; `wxString`@27; `Effect`@29; `EffectPlugin`@30; `EffectSettings`@31; `EffectInstance`@32; `EffectAndDefaultSettings`@34; `EFFECTS_API`@51
- `au3/libraries/au3-effects/EffectOutputTracks.cpp` (161 ln): —
- `au3/libraries/au3-effects/EffectOutputTracks.h` (87 ln): `Track`@13; `TrackList`@14; `EFFECTS_API`@28
- `au3/libraries/au3-effects/EffectPlugin.cpp` (24 ln): —
- `au3/libraries/au3-effects/EffectPlugin.h` (114 ln): `EffectSettingsManager`@19; `EffectSettings`@21; `EffectSettingsAccess`@22; `EffectPlugin`@23; `TrackList`@25; `WaveTrackFactory`@26; `NotifyingSelectedRegion`@27; `EffectInstanceEx`@28; `EFFECTS_API`@34; `EFFECTS_API`@94
- `au3/libraries/au3-effects/LoadEffects.cpp` (215 ln): `BuiltinEffectsModule`@22
- `au3/libraries/au3-effects/LoadEffects.h` (91 ln): `Effect`@21; `EFFECTS_API`@29; `Registration`@40; `Entry`@86
- `au3/libraries/au3-effects/MixAndRender.cpp` (243 ln): —
- `au3/libraries/au3-effects/MixAndRender.h` (57 ln): `AudacityProject`@19; `WaveTrack`@20; `WaveTrackFactory`@21
- `au3/libraries/au3-effects/PerTrackEffect.cpp` (386 ln): —
- `au3/libraries/au3-effects/PerTrackEffect.h` (95 ln): `EffectOutputTracks`@25; `SampleTrack`@26; `EFFECTS_API`@37; `EFFECTS_API`@42
- `au3/libraries/au3-effects/StatefulEffect.cpp` (48 ln): —
- `au3/libraries/au3-effects/StatefulEffect.h` (43 ln): `EFFECTS_API`@22; `EFFECTS_API`@25
- `au3/libraries/au3-effects/StatefulEffectBase.cpp` (202 ln): —
- `au3/libraries/au3-effects/StatefulEffectBase.h` (181 ln): `sampleCount`@19; `EFFECTS_API`@23; `EFFECTS_API`@27
- `au3/libraries/au3-effects/StatefulPerTrackEffect.cpp` (85 ln): —
- `au3/libraries/au3-effects/StatefulPerTrackEffect.h` (79 ln): `EFFECTS_API`@22; `EFFECTS_API`@28

### au3/libraries/au3-math
- `au3/libraries/au3-math/Biquad.cpp` (328 ln): —
- `au3/libraries/au3-math/Biquad.h` (78 ln): `MATH_API`@18
- `au3/libraries/au3-math/Dither.cpp` (409 ln): `State`@66
- `au3/libraries/au3-math/Dither.h` (45 ln): `MATH_API`@22
- `au3/libraries/au3-math/EBUR128.cpp` (192 ln): —
- `au3/libraries/au3-math/EBUR128.h` (57 ln): `MATH_API`@18
- `au3/libraries/au3-math/Gain.h` (36 ln): —
- `au3/libraries/au3-math/InterpolateAudio.cpp` (210 ln): —
- `au3/libraries/au3-math/InterpolateAudio.h` (40 ln): —
- `au3/libraries/au3-math/LinearFit.h` (55 ln): —
- `au3/libraries/au3-math/Matrix.cpp` (376 ln): —
- `au3/libraries/au3-math/Matrix.h` (111 ln): `Matrix`@31; `Vector`@33; `Matrix`@57
- `au3/libraries/au3-math/PitchName.cpp` (167 ln): —
- `au3/libraries/au3-math/PitchName.h` (63 ln): `TranslatableString`@20
- `au3/libraries/au3-math/Resample.cpp` (115 ln): —
- `au3/libraries/au3-math/Resample.h` (90 ln): `soxr`@19; `soxr_deleter`@21; `MATH_API`@31
- `au3/libraries/au3-math/Reverb_libSoX.h` (522 ln): —
- `au3/libraries/au3-math/RoundUpUnsafe.h` (41 ln): —
- `au3/libraries/au3-math/SampleCount.cpp` (28 ln): —
- `au3/libraries/au3-math/SampleCount.h` (155 ln): `MATH_API`@18
- `au3/libraries/au3-math/SampleFormat.cpp` (120 ln): —
- `au3/libraries/au3-math/SampleFormat.h` (254 ln): `TranslatableString`@69; `SampleFormats`@78; `SampleBuffer`@125; `GrowableSampleBuffer`@173
- `au3/libraries/au3-math/float_cast.h` (176 ln): —
- `au3/libraries/au3-math/tests/MathTests.cpp` (65 ln): —

### au3/libraries/au3-fft
- `au3/libraries/au3-fft/FFT.cpp` (726 ln): —
- `au3/libraries/au3-fft/FFT.h` (156 ln): `TranslatableString`@37
- `au3/libraries/au3-fft/PowerSpectrumGetter.cpp` (65 ln): —
- `au3/libraries/au3-fft/PowerSpectrumGetter.h` (255 ln): `PFFFT_Setup`@13; `FFT_API`@19; `FFT_API`@32; `PffftAlignedCount`@67; `PffftFloatVector`@111; `PffftFloats`@119; `PffftConstFloats`@164; `FFT_API`@212; `FFT_API`@236
- `au3/libraries/au3-fft/RealFFTf.cpp` (361 ln): —
- `au3/libraries/au3-fft/RealFFTf.h` (27 ln): `FFTParam`@7; `FFT_API`@13
- `au3/libraries/au3-fft/Spectrum.cpp` (136 ln): —
- `au3/libraries/au3-fft/Spectrum.h` (28 ln): —
- `au3/libraries/au3-fft/SpectrumAnalyst.cpp` (477 ln): —
- `au3/libraries/au3-fft/SpectrumAnalyst.h` (56 ln): `FFT_API`@17
- `au3/libraries/au3-fft/SpectrumTransformer.cpp` (348 ln): —
- `au3/libraries/au3-fft/SpectrumTransformer.h` (180 ln): `FFT_API`@33; `FFT_API`@83

### au3/libraries/au3-dynamic-range-processor
- `au3/libraries/au3-dynamic-range-processor/CompressorProcessor.cpp` (243 ln): —
- `au3/libraries/au3-dynamic-range-processor/CompressorProcessor.h` (84 ln): `GainReductionComputer`@20; `LookAheadGainReduction`@21; `DYNAMIC_RANGE_PROCESSOR_API`@24; `FrameStats`@27
- `au3/libraries/au3-dynamic-range-processor/DownwardMeterValueProvider.cpp` (92 ln): —
- `au3/libraries/au3-dynamic-range-processor/DownwardMeterValueProvider.h` (47 ln): `DYNAMIC_RANGE_PROCESSOR_API`@19
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorClock.cpp` (31 ln): —
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorClock.h` (30 ln): `DYNAMIC_RANGE_PROCESSOR_API`@19
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorDummyOutputs.h` (28 ln): `DynamicRangeProcessorDummyOutputs`@17
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorHistory.cpp` (155 ln): —
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorHistory.h` (69 ln): `DYNAMIC_RANGE_PROCESSOR_API`@18; `Packet`@23; `PacketView`@37; `DynamicRangeProcessorHistory`@69
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorTypes.h` (166 ln): `DynamicRangeProcessorOutputPacket`@19; `InitializeProcessingSettings`@32; `Unbypassed`@43; `CompressorSettings`@73; `LimiterSettings`@88; `DynamicRangeProcessorSettings`@101
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorUtils.cpp` (125 ln): —
- `au3/libraries/au3-dynamic-range-processor/DynamicRangeProcessorUtils.h` (154 ln): `SerializedPreset`@35
- `au3/libraries/au3-dynamic-range-processor/MeterValueProvider.cpp` (29 ln): —
- `au3/libraries/au3-dynamic-range-processor/MeterValueProvider.h` (33 ln): `DYNAMIC_RANGE_PROCESSOR_API`@15
- `au3/libraries/au3-dynamic-range-processor/SimpleCompressor/GainReductionComputer.cpp` (177 ln): —
- `au3/libraries/au3-dynamic-range-processor/SimpleCompressor/GainReductionComputer.h` (133 ln): `GainReductionComputer`@30
- `au3/libraries/au3-dynamic-range-processor/SimpleCompressor/LookAheadGainReduction.cpp` (255 ln): —
- `au3/libraries/au3-dynamic-range-processor/SimpleCompressor/LookAheadGainReduction.h` (72 ln): `LookAheadGainReduction`@25
- `au3/libraries/au3-dynamic-range-processor/UpwardMeterValueProvider.cpp` (46 ln): —
- `au3/libraries/au3-dynamic-range-processor/UpwardMeterValueProvider.h` (29 ln): `DYNAMIC_RANGE_PROCESSOR_API`@15
- `au3/libraries/au3-dynamic-range-processor/tests/CompressorProcessorTests.cpp` (72 ln): —
- `au3/libraries/au3-dynamic-range-processor/tests/DynamicRangeProcessorHistoryTests.cpp` (42 ln): —
- `au3/libraries/au3-dynamic-range-processor/tests/DynamicRangeProcessorUtilsTests.cpp` (29 ln): —

### au3/libraries/au3-time-and-pitch
- `au3/libraries/au3-time-and-pitch/AudioContainer.cpp` (25 ln): —
- `au3/libraries/au3-time-and-pitch/AudioContainer.h` (21 ln): `TIME_AND_PITCH_API`@15
- `au3/libraries/au3-time-and-pitch/DummyFormantShifterLogger.cpp` (41 ln): —
- `au3/libraries/au3-time-and-pitch/DummyFormantShifterLogger.h` (29 ln): `DummyFormantShifterLogger`@17
- `au3/libraries/au3-time-and-pitch/FormantShifter.cpp` (158 ln): —
- `au3/libraries/au3-time-and-pitch/FormantShifter.h` (65 ln): `FourierTransform`@21; `FormantShifterLoggerInterface`@24; `FormantShifter`@26
- `au3/libraries/au3-time-and-pitch/FormantShifterLogger.cpp` (100 ln): —
- `au3/libraries/au3-time-and-pitch/FormantShifterLogger.h` (49 ln): `FormantShifterLogger`@20
- `au3/libraries/au3-time-and-pitch/FormantShifterLoggerInterface.h` (42 ln): `FormantShifterLoggerInterface`@18
- `au3/libraries/au3-time-and-pitch/ISpeedChanger.h` (40 ln): `TIME_AND_PITCH_API`@9
- `au3/libraries/au3-time-and-pitch/SpeedChangerFactory.h` (20 ln): —
- `au3/libraries/au3-time-and-pitch/SpeedChangers/PassthroughSpeedChanger.cpp` (43 ln): —
- `au3/libraries/au3-time-and-pitch/SpeedChangers/PassthroughSpeedChanger.h` (19 ln): `TIME_AND_PITCH_API`@9
- `au3/libraries/au3-time-and-pitch/SpeedChangers/ResamplingSpeedChanger.cpp` (92 ln): —
- `au3/libraries/au3-time-and-pitch/SpeedChangers/ResamplingSpeedChanger.h` (34 ln): `Resample`@12; `TIME_AND_PITCH_API`@15
- `au3/libraries/au3-time-and-pitch/SpeedChangers/SpeedChangerFactory.cpp` (24 ln): —
- `au3/libraries/au3-time-and-pitch/SpeedChangers/SpeedChangerSwitch.cpp` (214 ln): —
- `au3/libraries/au3-time-and-pitch/SpeedChangers/SpeedChangerSwitch.h` (69 ln): `TIME_AND_PITCH_API`@12; `Lane`@42
- `au3/libraries/au3-time-and-pitch/SpeedChangers/TimeStretchingSpeedChanger.cpp` (115 ln): —
- `au3/libraries/au3-time-and-pitch/SpeedChangers/TimeStretchingSpeedChanger.h` (37 ln): `TimeAndPitch`@13; `TIME_AND_PITCH_API`@17
- `au3/libraries/au3-time-and-pitch/StaffPad/CircularSampleBuffer.h` (159 ln): `CircularSampleBuffer`@15
- `au3/libraries/au3-time-and-pitch/StaffPad/FourierTransform_pffft.cpp` (56 ln): —
- `au3/libraries/au3-time-and-pitch/StaffPad/FourierTransform_pffft.h` (32 ln): `PFFFT_Setup`@10; `FourierTransform`@13
- `au3/libraries/au3-time-and-pitch/StaffPad/SamplesFloat.h` (114 ln): `SamplesFloat`@11
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdComplexConversions_sse2.h` (361 ln): —
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes.h` (128 ln): —
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes_neon.h` (161 ln): `float_x4`@20; `RegisterAccessWrapper`@64
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes_scalar.h` (108 ln): `float_x4`@18
- `au3/libraries/au3-time-and-pitch/StaffPad/SimdTypes_sse2.h` (150 ln): `float_x4`@24; `RegisterAccessWrapper`@51
- `au3/libraries/au3-time-and-pitch/StaffPad/TimeAndPitch.cpp` (575 ln): `TimeAndPitch`@56
- `au3/libraries/au3-time-and-pitch/StaffPad/TimeAndPitch.h` (123 ln): `TimeAndPitch`@12; `impl`@102
- `au3/libraries/au3-time-and-pitch/StaffPad/VectorOps.h` (155 ln): —
- `au3/libraries/au3-time-and-pitch/StaffPadTimeAndPitch.cpp` (229 ln): —
- `au3/libraries/au3-time-and-pitch/StaffPadTimeAndPitch.h` (28 ln): `TIME_AND_PITCH_API`@7
- `au3/libraries/au3-time-and-pitch/TimeAndPitchExperimentalSettings.cpp` (74 ln): —
- `au3/libraries/au3-time-and-pitch/TimeAndPitchExperimentalSettings.h` (22 ln): —
- `au3/libraries/au3-time-and-pitch/TimeAndPitchInterface.cpp` (12 ln): —
- `au3/libraries/au3-time-and-pitch/TimeAndPitchInterface.h` (48 ln): `TIME_AND_PITCH_API`@18; `TIME_AND_PITCH_API`@25; `Parameters`@36
- `au3/libraries/au3-time-and-pitch/tests/StaffPadTimeAndPitchTest.cpp` (135 ln): —
- `au3/libraries/au3-time-and-pitch/tests/TimeAndPitchFakeSource.h` (20 ln): `TimeAndPitchFakeSource`@15
- `au3/libraries/au3-time-and-pitch/tests/TimeAndPitchRealSource.h` (47 ln): `TimeAndPitchRealSource`@17

### au3/libraries/au3-import-export
- `au3/libraries/au3-import-export/Export.cpp` (158 ln): —
- `au3/libraries/au3-import-export/Export.h` (73 ln): `AudacityProject`@23; `WaveTrack`@24; `ExportProcessorDelegate`@25; `Downmix`@27; `IMPORT_EXPORT_API`@34
- `au3/libraries/au3-import-export/ExportOptionsEditor.cpp` (15 ln): —
- `au3/libraries/au3-import-export/ExportOptionsEditor.h` (59 ln): `BasicSettings`@16; `IMPORT_EXPORT_API`@22; `IMPORT_EXPORT_API`@28
- `au3/libraries/au3-import-export/ExportPlugin.cpp` (84 ln): —
- `au3/libraries/au3-import-export/ExportPlugin.h` (176 ln): `wxFileName`@24; `wxString`@25; `AudacityProject`@27; `Tags`@28; `Downmix`@31; `IMPORT_EXPORT_API`@34; `IMPORT_EXPORT_API`@43; `IMPORT_EXPORT_API`@53; `IMPORT_EXPORT_API`@69; `IMPORT_EXPORT_API`@78; `IMPORT_EXPORT_API`@89; `IMPORT_EXPORT_API`@123
- `au3/libraries/au3-import-export/ExportPluginHelpers.cpp` (70 ln): —
- `au3/libraries/au3-import-export/ExportPluginHelpers.h` (55 ln): `TrackList`@21; `WaveTrack`@22; `Mixer`@23; `Downmix`@26; `IMPORT_EXPORT_API`@30
- `au3/libraries/au3-import-export/ExportPluginRegistry.cpp` (81 ln): —
- `au3/libraries/au3-import-export/ExportPluginRegistry.h` (119 ln): `ExportPlugin`@10; `FormatInfo`@11; `IMPORT_EXPORT_API`@13; `ExportPluginRegistryItem`@15; `IMPORT_EXPORT_API`@25; `ProxyPtr`@32; `IMPORT_EXPORT_API`@86; `Traits`@109; `IMPORT_EXPORT_API`@112
- `au3/libraries/au3-import-export/ExportProgressUI.cpp` (98 ln): `DialogExportProgressDelegate`@20
- `au3/libraries/au3-import-export/ExportProgressUI.h` (52 ln): `ExportProcessorDelegate`@21; `Exporter`@22
- `au3/libraries/au3-import-export/ExportTypes.h` (62 ln): `ExportProcessorDelegate`@19; `IMPORT_EXPORT_API`@42
- `au3/libraries/au3-import-export/ExportUtils.cpp` (89 ln): `ExportHookElement`@53
- `au3/libraries/au3-import-export/ExportUtils.h` (71 ln): `AudacityProject`@20; `TrackList`@21; `WaveTrack`@22; `IMPORT_EXPORT_API`@44
- `au3/libraries/au3-import-export/Import.cpp` (834 ln): `ImportProgressResultProxy`@54; `stat`@617
- `au3/libraries/au3-import-export/Import.h` (203 ln): `wxArrayString`@23; `AudacityProject`@24; `Tags`@25; `WaveTrackFactory`@26; `Track`@27; `TrackList`@28; `ImportPlugin`@29; `ImportProgressListener`@30; `UnusableImportPlugin`@31; `ExtImportItem`@34; `WaveTrack`@35; `AcidizerTags`@38; `ExtImportItem`@44; `IMPORT_EXPORT_API`@83
- `au3/libraries/au3-import-export/ImportExport.cpp` (64 ln): —
- `au3/libraries/au3-import-export/ImportExport.h` (35 ln): `AudacityProject`@16; `IMPORT_EXPORT_API`@18
- `au3/libraries/au3-import-export/ImportForwards.h` (23 ln): `ImportPlugin`@15; `UnusableImportPlugin`@16
- `au3/libraries/au3-import-export/ImportPlugin.cpp` (83 ln): —
- `au3/libraries/au3-import-export/ImportPlugin.h` (203 ln): `AudacityProject`@55; `WaveTrackFactory`@56; `Track`@57; `TrackList`@58; `Tags`@60; `ImportFileHandle`@62; `ImportProgressListener`@64; `IMPORT_EXPORT_API`@66; `WaveTrack`@106; `IMPORT_EXPORT_API`@109; `IMPORT_EXPORT_API`@160; `IMPORT_EXPORT_API`@178
- `au3/libraries/au3-import-export/ImportProgressListener.cpp` (13 ln): —
- `au3/libraries/au3-import-export/ImportProgressListener.h` (40 ln): `ImportFileHandle`@13; `IMPORT_EXPORT_API`@16
- `au3/libraries/au3-import-export/ImportUtils.cpp` (103 ln): —
- `au3/libraries/au3-import-export/ImportUtils.h` (66 ln): `wxString`@23; `TrackList`@25; `WaveTrackFactory`@26; `WaveTrack`@27; `WaveChannel`@28; `IMPORT_EXPORT_API`@30
- `au3/libraries/au3-import-export/PlainExportOptionsEditor.cpp` (137 ln): —
- `au3/libraries/au3-import-export/PlainExportOptionsEditor.h` (54 ln): `IMPORT_EXPORT_API`@19; `OptionDesc`@28
- `au3/libraries/au3-import-export/riff-test-util/RiffTestUtil.cpp` (134 ln): —
- `au3/libraries/au3-import-export/tests/GetAcidizerTagsTests.cpp` (87 ln): —
- `au3/libraries/au3-import-export/tests/LibsndfileTagger.cpp` (180 ln): —
- `au3/libraries/au3-import-export/tests/LibsndfileTagger.h` (76 ln): `AcidizerTags`@31; `Beats`@33; `LibsndfileTagger`@58

### au3/libraries/au3-mixer
- `au3/libraries/au3-mixer/AudioIOSequences.cpp` (16 ln): —
- `au3/libraries/au3-mixer/AudioIOSequences.h` (97 ln): `ChannelGroup`@16; `MIXER_API`@22; `MIXER_API`@42; `MIXER_API`@81; `MIXER_API`@87
- `au3/libraries/au3-mixer/DownmixSource.cpp` (104 ln): —
- `au3/libraries/au3-mixer/DownmixSource.h` (79 ln): `WideSampleSequence`@12; `Source`@15; `DownmixSource`@23; `SequenceDownmixSource`@44; `SimpleDonwmixSource`@66
- `au3/libraries/au3-mixer/DownmixStage.cpp` (145 ln): —
- `au3/libraries/au3-mixer/DownmixStage.h` (51 ln): `DownmixSource`@17; `DownmixStage`@20
- `au3/libraries/au3-mixer/EffectStage.cpp` (407 ln): —
- `au3/libraries/au3-mixer/EffectStage.h` (114 ln): `WideSampleSequence`@23; `MIXER_API`@26; `CreateToken`@29
- `au3/libraries/au3-mixer/Envelope.cpp` (1476 ln): —
- `au3/libraries/au3-mixer/Envelope.h` (290 ln): `wxRect`@20; `wxMouseEvent`@21; `wxTextFile`@22; `Envelope`@24; `EnvPoint`@25; `ZoomInfo`@27; `EnvPoint`@29; `TrackPanelDrawingContext`@71; `MIXER_API`@73; `BoundedEnvelope`@275
- `au3/libraries/au3-mixer/Mix.cpp` (418 ln): —
- `au3/libraries/au3-mixer/Mix.h` (169 ln): `sampleCount`@23; `BoundedEnvelope`@24; `EffectStage`@25; `MixerSource`@26; `TrackList`@27; `WideSampleSequence`@28; `MIXER_API`@30; `Input`@39
- `au3/libraries/au3-mixer/MixerOptions.cpp` (147 ln): —
- `au3/libraries/au3-mixer/MixerOptions.h` (100 ln): `AudacityProject`@24; `BoundedEnvelope`@25; `EffectInstanceEx`@26; `WideSampleSequence`@27; `MIXER_API`@31; `MIXER_API`@56; `MIXER_API`@58; `ResampleParameters`@72; `Times`@81; `StageSpecification`@91
- `au3/libraries/au3-mixer/MixerSource.cpp` (418 ln): —
- `au3/libraries/au3-mixer/MixerSource.h` (131 ln): `SampleTrack`@23; `WideSampleSequence`@24; `MixerSource`@33
- `au3/libraries/au3-mixer/WideSampleSequence.cpp` (47 ln): —
- `au3/libraries/au3-mixer/WideSampleSequence.h` (127 ln): `WideSampleSequence`@17; `MIXER_API`@22
- `au3/libraries/au3-mixer/WideSampleSource.cpp` (98 ln): —
- `au3/libraries/au3-mixer/WideSampleSource.h` (59 ln): `WideSampleSequence`@21; `MIXER_API`@24

### au3/libraries/au3-audio-io
- `au3/libraries/au3-audio-io/AudioIO.cpp` (3656 ln): `AudioIoCallback`@155; `CapturedChannelData`@2449
- `au3/libraries/au3-audio-io/AudioIO.h` (685 ln): `wxArrayString`@38; `AudioIOBase`@39; `AudioIO`@40; `Mixer`@41; `OtherPlayableSequence`@42; `RealtimeEffectState`@43; `Resample`@44; `AudacityProject`@46; `PaStreamCallbackTimeInfo`@48; `ProcessingScope`@53; `AudioIOEvent`@66; `AudioIOExt`@102; `AUDIO_IO_API`@104; `AUDIO_IO_API`@118
- `au3/libraries/au3-audio-io/AudioIOExt.cpp` (30 ln): —
- `au3/libraries/au3-audio-io/AudioIOExt.h` (55 ln): `PaStreamCallbackTimeInfo`@21; `PaStreamInfo`@22; `PlaybackSchedule`@23; `TransportSequences`@24; `AUDIO_IO_API`@26; `AUDIO_IO_API`@35
- `au3/libraries/au3-audio-io/AudioIOListener.cpp` (12 ln): —
- `au3/libraries/au3-audio-io/AudioIOListener.h` (39 ln): `AUDIO_IO_API`@18
- `au3/libraries/au3-audio-io/CaptureRouting.cpp` (41 ln): —
- `au3/libraries/au3-audio-io/CaptureRouting.h` (43 ln): `AUDIO_IO_API`@25; `AUDIO_IO_API`@37
- `au3/libraries/au3-audio-io/PlaybackQueueDepth.h` (40 ln): `PlaybackQueueDepth`@13
- `au3/libraries/au3-audio-io/PlaybackSchedule.cpp` (469 ln): `OldDefaultPlaybackPolicy`@149
- `au3/libraries/au3-audio-io/PlaybackSchedule.h` (354 ln): `AudacityProject`@22; `AudioIOStartTransportOptions`@23; `BoundedEnvelope`@24; `RecordingSchedule`@31; `Mixer`@48; `PlaybackSchedule`@49; `PlaybackSlice`@52; `AUDIO_IO_API`@73; `BufferTimes`@92; `AUDIO_IO_API`@158; `AUDIO_IO_API`@205; `Node`@247; `Record`@249
- `au3/libraries/au3-audio-io/ProjectAudioIO.cpp` (113 ln): —
- `au3/libraries/au3-audio-io/ProjectAudioIO.h` (75 ln): `AudacityProject`@20; `AudioIOStartTransportOptions`@21; `Meter`@22; `AUDIO_IO_API`@26; `AUDIO_IO_API`@35
- `au3/libraries/au3-audio-io/RingBuffer.cpp` (278 ln): —
- `au3/libraries/au3-audio-io/RingBuffer.h` (71 ln): `RingBuffer`@17

### au3/libraries/au3-clip-processing
- `au3/libraries/au3-clip-processing/AudioSegmentSampleView.cpp` (78 ln): —
- `au3/libraries/au3-clip-processing/AudioSegmentSampleView.h` (75 ln): `AudioSegmentSampleView`@27
- `au3/libraries/au3-clip-processing/ClipFades.cpp` (262 ln): —
- `au3/libraries/au3-clip-processing/ClipFades.h` (101 ln): `ClipFadesChange`@22; `ClipFades`@27; `Snapshot`@42
- `au3/libraries/au3-clip-processing/ClipInterface.cpp` (30 ln): —
- `au3/libraries/au3-clip-processing/ClipInterface.h` (126 ln): `ClipInterface`@21; `XMLAttributeValueView`@22; `XMLWriter`@23; `ClipTimes`@25; `ClipInterfaceAttachment`@57; `ClipInterfaceAttachment`@62; `ClipInterface`@91
- `au3/libraries/au3-clip-processing/ClipTimeAndPitchSource.cpp` (90 ln): —
- `au3/libraries/au3-clip-processing/ClipTimeAndPitchSource.h` (37 ln): `ClipInterface`@18; `ClipTimeAndPitchSource`@21
- `au3/libraries/au3-clip-processing/PlayableSequenceFactory.cpp` (24 ln): —
- `au3/libraries/au3-clip-processing/PlayableSequenceFactory.h` (16 ln): `ClipInterface`@9; `PlayableSequence`@10
- `au3/libraries/au3-clip-processing/PlayableSequenceImpl.cpp` (100 ln): —
- `au3/libraries/au3-clip-processing/PlayableSequenceImpl.h` (48 ln): `PlayableSequenceImpl`@16
- `au3/libraries/au3-clip-processing/PlaybackDirection.h` (7 ln): —
- `au3/libraries/au3-clip-processing/TempoChange.cpp` (55 ln): `ProjectTempo`@15
- `au3/libraries/au3-clip-processing/TempoChange.h` (27 ln): `ChannelGroup`@14; `OnProjectTempoChangeTag`@19
- `au3/libraries/au3-clip-processing/clip-graph/ClipBufferingNode.cpp` (61 ln): —
- `au3/libraries/au3-clip-processing/clip-graph/ClipBufferingNode.h` (35 ln): `ClipBufferingNode`@16
- `au3/libraries/au3-clip-processing/clip-graph/ClipFadesNode.cpp` (38 ln): —
- `au3/libraries/au3-clip-processing/clip-graph/ClipFadesNode.h` (27 ln): `ClipFadesNode`@12
- `au3/libraries/au3-clip-processing/clip-graph/ClipProcessingGraphFactory.cpp` (19 ln): —
- `au3/libraries/au3-clip-processing/clip-graph/ClipProcessingGraphFactory.h` (15 ln): `ClipInterface`@9; `IClipProcessingNode`@10
- `au3/libraries/au3-clip-processing/clip-graph/ClipStretchingNode.cpp` (95 ln): `ClipStretchingNode`@29
- `au3/libraries/au3-clip-processing/clip-graph/ClipStretchingNode.h` (48 ln): `ClipInterface`@12; `ClipStretchingNode`@23; `TimeStretchingStream`@35
- `au3/libraries/au3-clip-processing/clip-graph/IClipProcessingNode.h` (24 ln): `IClipProcessingNode`@14
- `au3/libraries/au3-clip-processing/sequence-graph/ClipTimelineNode.cpp` (38 ln): —
- `au3/libraries/au3-clip-processing/sequence-graph/ClipTimelineNode.h` (34 ln): `ClipInterface`@12; `ClipTimelineNode`@15; `ClipAndGraph`@19
- `au3/libraries/au3-clip-processing/sequence-graph/CrossFadingSmoother.cpp` (87 ln): —
- `au3/libraries/au3-clip-processing/sequence-graph/CrossFadingSmoother.h` (56 ln): `CrossFadingSmoother`@25
- `au3/libraries/au3-clip-processing/sequence-graph/ISequenceProcessingNode.h` (21 ln): `ISequenceProcessingNode`@14
- `au3/libraries/au3-clip-processing/tests/AudioContainerHelper.h` (30 ln): `AudioContainerHelper`@17
- `au3/libraries/au3-clip-processing/tests/AudioSegmentSampleViewTest.cpp` (58 ln): —
- `au3/libraries/au3-clip-processing/tests/ClipTimeAndPitchSourceTest.cpp` (47 ln): —
- `au3/libraries/au3-clip-processing/tests/FloatVectorClip.cpp` (74 ln): —
- `au3/libraries/au3-clip-processing/tests/FloatVectorClip.h` (88 ln): `FloatVectorClip`@15
- `au3/libraries/au3-clip-processing/tests/MockPlayableSequence.h` (99 ln): `MockPlayableSequence`@15
- `au3/libraries/au3-clip-processing/tests/MockSampleBlock.cpp` (99 ln): —
- `au3/libraries/au3-clip-processing/tests/MockSampleBlock.h` (51 ln): `MockSampleBlock`@15
- `au3/libraries/au3-clip-processing/tests/MockSampleBlockFactory.cpp` (15 ln): —
- `au3/libraries/au3-clip-processing/tests/MockSampleBlockFactory.h` (53 ln): `MockSampleBlockFactory`@16
- `au3/libraries/au3-clip-processing/tests/PlayableSequenceIntegrationTest.cpp` (71 ln): —
- `au3/libraries/au3-clip-processing/tests/TestWaveClipMaker.cpp` (56 ln): —
- `au3/libraries/au3-clip-processing/tests/TestWaveClipMaker.h` (39 ln): `SampleBlockFactory`@18; `TestWaveClipMaker`@20
- `au3/libraries/au3-clip-processing/tests/TestWaveTrackMaker.cpp` (44 ln): —
- `au3/libraries/au3-clip-processing/tests/TestWaveTrackMaker.h` (28 ln): `TestWaveTrackMaker`@18

### au3/libraries/au3-wave-track-fft
- `au3/libraries/au3-wave-track-fft/TrackSpectrumTransformer.cpp` (75 ln): —
- `au3/libraries/au3-wave-track-fft/TrackSpectrumTransformer.h` (55 ln): `WaveChannel`@14; `WaveTrack`@15; `WAVE_TRACK_FFT_API`@18

### au3/libraries/au3-builtin-effects
- `au3/libraries/au3-builtin-effects/BassTrebleBase.cpp` (256 ln): —
- `au3/libraries/au3-builtin-effects/BassTrebleBase.h` (145 ln): `BassTrebleState`@23; `BassTrebleSettings`@37; `BUILTIN_EFFECTS_API`@50; `BUILTIN_EFFECTS_API`@73
- `au3/libraries/au3-builtin-effects/ChangePitchBase.cpp` (274 ln): —
- `au3/libraries/au3-builtin-effects/ChangePitchBase.h` (102 ln): `BUILTIN_EFFECTS_API`@25
- `au3/libraries/au3-builtin-effects/ChangeSpeedBase.cpp` (290 ln): —
- `au3/libraries/au3-builtin-effects/ChangeSpeedBase.h` (95 ln): `LabelTrack`@6; `WaveChannel`@7; `BUILTIN_EFFECTS_API`@20
- `au3/libraries/au3-builtin-effects/ChangeTempoBase.cpp` (138 ln): —
- `au3/libraries/au3-builtin-effects/ChangeTempoBase.h` (62 ln): `BUILTIN_EFFECTS_API`@8
- `au3/libraries/au3-builtin-effects/CompressorInstance.cpp` (262 ln): —
- `au3/libraries/au3-builtin-effects/CompressorInstance.h` (85 ln): `BUILTIN_EFFECTS_API`@26
- `au3/libraries/au3-builtin-effects/ContrastBase.cpp` (89 ln): —
- `au3/libraries/au3-builtin-effects/ContrastBase.h` (39 ln): `AudacityProject`@10; `BUILTIN_EFFECTS_API`@12
- `au3/libraries/au3-builtin-effects/DistortionBase.cpp` (700 ln): —
- `au3/libraries/au3-builtin-effects/DistortionBase.h` (261 ln): `EffectDistortionState`@21; `EffectDistortionSettings`@45; `BUILTIN_EFFECTS_API`@64; `Params`@67; `BUILTIN_EFFECTS_API`@91
- `au3/libraries/au3-builtin-effects/EchoBase.cpp` (111 ln): —
- `au3/libraries/au3-builtin-effects/EchoBase.h` (109 ln): `EchoSettings`@20; `BUILTIN_EFFECTS_API`@29; `BUILTIN_EFFECTS_API`@47
- `au3/libraries/au3-builtin-effects/EqualizationBase.cpp` (448 ln): —
- `au3/libraries/au3-builtin-effects/EqualizationBase.h` (107 ln): `EqualizationParameters`@12; `BUILTIN_EFFECTS_API`@14; `Task`@57
- `au3/libraries/au3-builtin-effects/EqualizationCurves.cpp` (450 ln): —
- `au3/libraries/au3-builtin-effects/EqualizationCurves.h` (92 ln): `BUILTIN_EFFECTS_API`@22; `BUILTIN_EFFECTS_API`@37; `BUILTIN_EFFECTS_API`@55; `BUILTIN_EFFECTS_API`@68
- `au3/libraries/au3-builtin-effects/EqualizationCurvesList.cpp` (286 ln): —
- `au3/libraries/au3-builtin-effects/EqualizationCurvesList.h` (43 ln): `Envelope`@18; `EqualizationFilter`@19; `BUILTIN_EFFECTS_API`@22
- `au3/libraries/au3-builtin-effects/EqualizationFilter.cpp` (162 ln): —
- `au3/libraries/au3-builtin-effects/EqualizationFilter.h` (62 ln): `BUILTIN_EFFECTS_API`@24
- `au3/libraries/au3-builtin-effects/EqualizationParameters.cpp` (77 ln): —
- `au3/libraries/au3-builtin-effects/EqualizationParameters.h` (73 ln): `BUILTIN_EFFECTS_API`@29
- `au3/libraries/au3-builtin-effects/FindClippingBase.cpp` (202 ln): —
- `au3/libraries/au3-builtin-effects/FindClippingBase.h` (68 ln): `LabelTrack`@13; `WaveChannel`@14; `BUILTIN_EFFECTS_API`@19
- `au3/libraries/au3-builtin-effects/Generator.cpp` (92 ln): —
- `au3/libraries/au3-builtin-effects/Generator.h` (47 ln): `TrackList`@19; `BUILTIN_EFFECTS_API`@22
- `au3/libraries/au3-builtin-effects/LegacyCompressorBase.cpp` (374 ln): —
- `au3/libraries/au3-builtin-effects/LegacyCompressorBase.h` (129 ln): `LegacyCompressorSettings`@19; `BUILTIN_EFFECTS_API`@38
- `au3/libraries/au3-builtin-effects/PhaserBase.cpp` (227 ln): —
- `au3/libraries/au3-builtin-effects/PhaserBase.h` (195 ln): `EffectPhaserState`@23; `EffectPhaserSettings`@38; `BUILTIN_EFFECTS_API`@69; `BUILTIN_EFFECTS_API`@91
- `au3/libraries/au3-builtin-effects/PlotSpectrumBase.cpp` (115 ln): —
- `au3/libraries/au3-builtin-effects/PlotSpectrumBase.h` (40 ln): `AudacityProject`@17; `BUILTIN_EFFECTS_API`@19
- `au3/libraries/au3-builtin-effects/RepeatBase.cpp` (158 ln): —
- `au3/libraries/au3-builtin-effects/RepeatBase.h` (40 ln): `BUILTIN_EFFECTS_API`@6
- `au3/libraries/au3-builtin-effects/SBSMSBase.cpp` (505 ln): `ResampleBuf`@52; `SBSMSEffectInterface`@90
- `au3/libraries/au3-builtin-effects/SBSMSBase.h` (77 ln): `LabelTrack`@21; `TimeWarper`@22; `BUILTIN_EFFECTS_API`@24
- `au3/libraries/au3-builtin-effects/ScienFilterBase.cpp` (276 ln): —
- `au3/libraries/au3-builtin-effects/ScienFilterBase.h` (125 ln): `BUILTIN_EFFECTS_API`@19
- `au3/libraries/au3-builtin-effects/SilenceBase.cpp` (68 ln): —
- `au3/libraries/au3-builtin-effects/SilenceBase.h` (36 ln): `BUILTIN_EFFECTS_API`@14
- `au3/libraries/au3-builtin-effects/SoundTouchBase.cpp` (434 ln): —
- `au3/libraries/au3-builtin-effects/SoundTouchBase.h` (79 ln): `SoundTouch`@25; `TimeWarper`@28; `LabelTrack`@29; `NoteTrack`@31; `WaveChannel`@33; `WaveTrack`@34; `BUILTIN_EFFECTS_API`@36
- `au3/libraries/au3-builtin-effects/ToneGenBase.cpp` (214 ln): —
- `au3/libraries/au3-builtin-effects/ToneGenBase.h` (132 ln): `NumericTextCtrl`@18; `ShuttleGui`@19; `BUILTIN_EFFECTS_API`@21
- `au3/libraries/au3-builtin-effects/TruncSilenceBase.cpp` (790 ln): `Enums`@28; `RegionList`@56; `Buffers`@424
- `au3/libraries/au3-builtin-effects/TruncSilenceBase.h` (140 ln): `RegionList`@22; `BUILTIN_EFFECTS_API`@24
- `au3/libraries/au3-builtin-effects/TwoPassSimpleMono.cpp` (270 ln): —
- `au3/libraries/au3-builtin-effects/TwoPassSimpleMono.h` (105 ln): `WaveChannel`@17; `BUILTIN_EFFECTS_API`@19
- `au3/libraries/au3-builtin-effects/WahWahBase.cpp` (217 ln): —
- `au3/libraries/au3-builtin-effects/WahWahBase.h` (169 ln): `EffectWahwahState`@15; `EffectWahwahSettings`@29; `BUILTIN_EFFECTS_API`@58; `BUILTIN_EFFECTS_API`@79

## 6. Corrections to earlier documents (discrepancies found by this pass)

- `*Base.h` files searched tree-wide by basename: noisereductionbase/clickremovalbase/reverbbase/loudnessbase found = NONE. Legacy wrappers include them anyway (e.g. `au3/src/effects/ClickRemoval.h:14` `#include "ClickRemovalBase.h"`, class at `:22`) — those wrappers cannot compile from this snapshot alone; the AU4 cores in §3 are the compilable DSP layer.
- `muse/` source files in parsed set: 0 (directory empty in this snapshot; AU4 Qt behaviour cannot be verified from source here).
- Nyquist plug-ins present: 28 files under `share/nyquist-plug-ins/`; no `.ny` files anywhere under `au3/` (plug-ins folder there is empty).
- EffectParameter declarations tree-wide: 112; in `src/effects/builtin_collection` alone: 50.
- Dynamics (`dynamics/compressor`, `dynamics/limiter`) show 0 extracted `EffectParameter` blocks: their parameters are macro-generated (`src/effects/builtin_collection/dynamics/dynamicseffectsmacros.h:8` declares `EffectParameter paramName {...}` inside a macro) and ranged in `*settingspecs.*` files — transcribe ranges from the settingspecs + `au3-dynamic-range-processor` settings structs, not from §3 counts. Dynamics files parsed: 43.
- §4 unresolved headers are dominated by Muse-framework paths (`framework/…`, `global/…`, `types/…`, `uicomponents/…`): genuinely absent because `muse/` is empty in this snapshot. Qt headers are classified external; remaining true in-tree gaps are dominated by the legacy `*Base.h` headers in §6.

## 7. TODO/FIXME hotspots (top 30 files)

| File | Markers | First marker |
|---|---|---|
| `au3/modules/import-export/mod-mp3/ExportMP3.cpp` | 12 | TODO @ `au3/modules/import-export/mod-mp3/ExportMP3.cpp:799` — TODO: need to ask on QT side |
| `au3/libraries/au3-time-track/TimeTrack.cpp` | 10 | TODO @ `au3/libraries/au3-time-track/TimeTrack.cpp:24` — TODO-MB: are these sensible values? |
| `au3/libraries/au3-audio-io/AudioIO.cpp` | 9 | XXX @ `au3/libraries/au3-audio-io/AudioIO.cpp:277` — XXX: we are in libaudacity, popping up dialogs not allowed! A |
| `au3/modules/import-export/mod-ffmpeg/ExportFFmpeg.cpp` | 7 | TODO @ `au3/modules/import-export/mod-ffmpeg/ExportFFmpeg.cpp:820` — TODO: Does not work with export multiple any more... |
| `au3/modules/import-export/mod-mp2/ExportMP2.cpp` | 7 | TODO @ `au3/modules/import-export/mod-mp2/ExportMP2.cpp:373` — TODO: more precise message |
| `src/project/internal/projectactionscontroller.cpp` | 7 | TODO @ `src/project/internal/projectactionscontroller.cpp:94` — TODO AU4: decide whether to implement these functions from scratch in AU4 or |
| `src/projectscene/view/tracksitemsview/viewtrackslistmodel.cpp` | 7 | TODO @ `src/projectscene/view/tracksitemsview/viewtrackslistmodel.cpp:78` — TODO: only dataChanged affected tracks, not the whole thing |
| `au3/libraries/au3-audio-devices/AudioIOBase.cpp` | 6 | FIXME @ `au3/libraries/au3-audio-devices/AudioIOBase.cpp:256` — FIXME: TRAP_ERR errors in HandleDeviceChange not reported. |
| `au3/src/TrackPanelResizeHandle.cpp` | 6 | TODO @ `au3/src/TrackPanelResizeHandle.cpp:26` — TODO: more-than-two-channels-message |
| `au3/libraries/au3-mixer/MixerSource.cpp` | 5 | TODO @ `au3/libraries/au3-mixer/MixerSource.cpp:96` — TODO: is this always right or can it be |
| `au3/libraries/au3-nyquist-effects/NyquistBase.cpp` | 5 | TODO @ `au3/libraries/au3-nyquist-effects/NyquistBase.cpp:499` — TODO: (bugs): |
| `au3/src/AudacityApp.cpp` | 5 | TODO @ `au3/src/AudacityApp.cpp:611` — TODO: May need updating. Is this code too obsolete (relying on Gnome2 so's) to be |
| `au3/src/EnvelopeEditor.cpp` | 5 | TODO @ `au3/src/EnvelopeEditor.cpp:73` — TODO: make this calculation into a reusable function. |
| `au3/src/menus/TransportMenus.cpp` | 5 | TODO @ `au3/src/menus/TransportMenus.cpp:35` — TODO: Should all these functions which involve |
| `src/effects/builtin_collection/normalize/normalizeeffect.cpp` | 5 | TODO @ `src/effects/builtin_collection/normalize/normalizeeffect.cpp:130` — TODO: more-than-two-channels-message |
| `src/project/internal/audacityproject.cpp` | 5 | TODO @ `src/project/internal/audacityproject.cpp:45` — TODO AU4 |
| `au3/libraries/au3-note-track/NoteTrack.cpp` | 4 | XXX @ `au3/libraries/au3-note-track/NoteTrack.cpp:495` — XXX: do we want to set the all param? |
| `au3/libraries/au3-time-track/TimeTrack.h` | 4 | TODO @ `au3/libraries/au3-time-track/TimeTrack.h:53` — TODO: implement moveClips |
| `au3/modules/import-export/mod-flac/ImportFLAC.cpp` | 4 | FIXME @ `au3/modules/import-export/mod-flac/ImportFLAC.cpp:170` — FIXME: not declared when compiling on Ubuntu. |
| `au3/modules/import-export/mod-ogg/ExportOGG.cpp` | 4 | TODO @ `au3/modules/import-export/mod-ogg/ExportOGG.cpp:248` — TODO: more precise message |
| `au3/src/MixerBoard.cpp` | 4 | TODO @ `au3/src/MixerBoard.cpp:334` — TODO: more-than-two-channels |
| `au3/src/tracks/labeltrack/ui/LabelTrackView.cpp` | 4 | TODO @ `au3/src/tracks/labeltrack/ui/LabelTrackView.cpp:304` — TODO (possibly): |
| `src/effects/effects_base/internal/effectexecutionscenario.cpp` | 4 | TODO @ `src/effects/effects_base/internal/effectexecutionscenario.cpp:304` — TODO Should we do something if there is no selection and the effect is not a generator? Maybe add a check... or automaticall |
| `src/projectscene/view/tracksitemsview/waveview.cpp` | 4 | TODO @ `src/projectscene/view/tracksitemsview/waveview.cpp:28` — TODO: This need update |
| `au3/libraries/au3-audio-devices/DeviceManager.cpp` | 3 | TODO @ `au3/libraries/au3-audio-devices/DeviceManager.cpp:441` — TODO Inject and use IAudioEngine instead |
| `au3/libraries/au3-effects/Effect.h` | 3 | FIXME @ `au3/libraries/au3-effects/Effect.h:192` — FIXME: |
| `au3/libraries/au3-effects/PerTrackEffect.cpp` | 3 | TODO @ `au3/libraries/au3-effects/PerTrackEffect.cpp:124` — TODO: more-than-two-channels |
| `au3/libraries/au3-mixer/Mix.cpp` | 3 | TODO @ `au3/libraries/au3-mixer/Mix.cpp:246` — TODO: more-than-two-channels |
| `au3/libraries/au3-wave-track/WaveTrack.cpp` | 3 | TODO @ `au3/libraries/au3-wave-track/WaveTrack.cpp:567` — TODO: more-than-two-channels |
| `au3/libraries/au3-wx-init/ProgressDialog.cpp` | 3 | TODO @ `au3/libraries/au3-wx-init/ProgressDialog.cpp:1168` — TODO: make the following work in case of message tables |

## 8. How to re-verify any claim in 60 seconds

1. Open `docs/audit-data/file_inventory.csv`, filter `path` to the file in question.
2. Open the cited `path:line` in `Assests/audacity-master/audacity-master/`.
3. For parameters: search the file for `EffectParameter <name>` — the extracted block in §3 must match byte-for-byte modulo whitespace.
4. For unresolved includes: search the whole tree for the basename; §4 is the result of exactly that search per header.
