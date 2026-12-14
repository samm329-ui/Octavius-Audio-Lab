# Adoption Audit Report — what was done, honestly

Date: 2026-12-14. Repository: Octavius Audio Lab (`D:\Octavius Audio Lab`).
This report covers all work done so far in this session, including a
mistake found and corrected at the owner's instruction.

## 1. The mistake (corrected)

The first proof-of-concept (`poc/audio-lab-poc/`) was built with **path
dependencies into `Assests/`** (`../../Assests/soundcraft-main/...`,
`../../Assests/craft-libs-src/...`). That is a bridge to external reference
trees, not adoption. The owner explicitly deletes those trees afterwards
and asked for our own self-contained system. **Corrected (see §4):** the
adopted crate sources were copied into this repository, manifests rewritten
standalone, the PoC rebuilt as a workspace app on internal paths only, and
the build was re-run with both external trees moved away. The old
`poc/` tree was deleted.

## 2. Research/audit work done before any code

1. **GFXMentor Clean extraction** (`gfxmentor-clean-extraction/`, git-ignored
   per owner instruction once complete): page scraped via local Firecrawl
   (`firecrawl_scrape`, engine `local-fetch`/`local-browser`); Basic and
   Advanced screenshots captured via local Chromium when Firecrawl-local's
   `actions`/`interact` proved unable to switch modes (verified byte-size
   identical Basic capture, no `scrapeId` issued). Live DOM behaviour probed
   (mode function relocates 8 components between `#basicPanel` slots and
   `#fxPanel`; preset dropdown = invisible native `<select id="eqPreset">`
   over gold display `#pName/#pIdx/▼` with ◀/▶ cycling; defaults captured).
2. **Project scope** recorded in `docs/PROJECT_SCOPE.md`; the superseded
   Rust-engine strategy in the pre-existing `docs/PRD.md` flagged, not
   silently overwritten.
3. **Audacity audit** (`docs/AUDACITY_AUDIT.md`, original narrative +
   generated inventory; `docs/AUDACITY_DEEP_AUDIT.md` + 
   `docs/audit-data/file_inventory.csv`): every file visited by script —
   3,966 source files, 721 389 lines, 5 921 classes, 112 `EffectParameter`
   declarations, 547 unresolved headers (Muse framework absent in that
   snapshot + legacy `*Base.h` gaps). Human-reading of all lines was
   explicitly **not** claimed.
4. **SoundCraft audit** (`docs/SOUNDCRAFT_DEEP_AUDIT.md` +
   `docs/audit-data/soundcraft_file_inventory.csv`): same parameters —
   473 Rust files, 156 958 lines, 1 816 pub items, 222 parameter calls,
   31 plugins, 243 engine commands; `unsafe` confined to the three allowed
   host crates (1 word-occurrence each in engine/playback).
5. **Requirements/technical documents:** `docs/TECHNICAL_REQUIREMENTS.md`
   (pipeline, presets, phases, tests), `docs/SOUNDCRAFT_REQUIREMENTS.md`
   (per-feature source mapping, verdicts, gaps). Owner review corrections
   1–5 applied to the latter (§8): pinned craft-libs fetched and verified;
   MP3/AAC shown to be a feature-selection matter; chunked block processing
   adopted; static-audit-vs-quality-proof limit stated; every selected
   plugin's `audiosuite` flag verified in source **and** at runtime.

## 3. Execution work (PoC v1 — superseded by §4)

`poc/audio-lab-poc`: synthetic fixture → craft-audio WAV round-trip →
EQ7/de-esser/compressor/maximizer in 4096-frame blocks → loudness to
−16.00 LUFS → WAV frames preserved → MP3 encode/decode. First build
12m40s. It proved the crates execute — but through `Assests/` path deps
(the mistake in §1). Deleted.

## 4. Adoption performed (current state)

Copied **into this repository** (tracked, self-contained), sources unchanged
except standalone manifests:

| Adopted crate | From | Now at | Files |
|---|---|---|---|
| `soundcraft-dsp` 0.21.0 | `Assests/soundcraft-main/soundcraft-main/crates/dsp/{src,tests}` | `crates/soundcraft-dsp/` | 36 incl. licence files |
| `craft-audio` 0.1.0 | craft-libs @ `33da5638…` `crates/audio/src` | `crates/craft-audio/` | 170 incl. licences |
| `craft-media` 0.1.0 | craft-libs `crates/media/src` | `crates/craft-media/` | 93 incl. licences |
| `craft-xml` 0.1.0 | craft-libs `crates/xml/src` | `crates/craft-xml/` | 9 incl. licences |

Manifest rewrites (only changes made to adopted code): removed workspace
inheritance (`version.workspace` etc. → explicit pinned values taken from
the parents' workspace tables), removed `[lints] workspace` and UI/test-only
sections (`ui`/`suite` features of craft-audio dropped — they pulled
egui/craft-ui, not adopted; `autotests`/`[[test]]`/`[[example]]` sections
dropped with their uncopied dirs). Two harmless `unexpected_cfgs` warnings
remain in craft-audio for the dropped `suite`/`screen-testing` cfgs.

Ours:
- Root workspace `Cargo.toml` (members above + core + app).
- `crates/audio-lab-core/` — chain builder (verifies `audiosuite`, rejects
  unknown/rejected params), chunked processor, loudness measure/gain.
- `apps/audio-lab-poc/` — the PoC binary on the core (fixture generation
  lives here, not in the library).

## 5. Verification (evidence)

- `grep Assests` over all repo manifests and our Rust sources: **none**.
- **Deletion-survival test:** both external trees moved away
  (`Assests/soundcraft-main.away`, `Assests/craft-libs-src.away`), then
  `cargo run --offline -p octavius-audio-lab-poc` rebuilt the adopted
  crates from `crates/` alone (2m03s) and printed the identical result set:
  decode round-trip ✓, all `audiosuite=true` ✓, chain finite ✓,
  loudness −14.32 → −12.27 (peak 0.8913 = maximizer −1 dB ceiling) →
  **−16.00 LUFS** ✓, WAV frames preserved ✓, MP3 round-trip ✓.
  Trees restored afterwards at the owner's reference location.
- Git state: `Assests/` and `gfxmentor-clean-extraction/` ignored
  (verified `git check-ignore`); trackable additions are `Cargo.toml`,
  `Cargo.lock`, `crates/`, `apps/`, `docs/`, `.gitignore`, `README.md`.

## 6. Honest remaining limits

- Quality unproven: fixture is synthetic; no real recording, no peaks call,
  no long-file streaming test yet (block processing proven, duration not).
- The two BUILD cores (spectral noise reduction, click removal) do not
  exist yet — they are the critical path (gate step 6).
- Adopted `craft-audio` unit tests were not copied (`tests/` referenced
  unadopted testkit crates); `cargo test -p soundcraft-dsp` is available
  (its tests were copied), craft-audio tests are not.
- Symphonia (MPL-2.0) is pulled by craft-audio's `decode` feature; the
  `decode-native` alternative should be evaluated when formats allow.
- The external trees may now be deleted by the owner at any time: nothing
  in this repository references them.
