# Octavius Audio Lab

![Octavius Audio Lab — voice cleanup unit](docs/images/app-screenshot.png)

Offline voice cleanup for recordings: drop in an audio/video file, remove
noise, clicks and hum, shape the voice EQ, and export a loudness-matched
WAV. Everything is processed locally on your computer — nothing is uploaded.

## Run

```bash
# terminal 1 — processing server (Rust, port 8787)
cargo run -p octavius-audio-lab-server

# terminal 2 — web UI (port 5173)
cd apps/audio-lab-web
npm install
npm run dev
```

Then open <http://127.0.0.1:5173/> and drop a file anywhere in the window.

## What's inside

- **Noise reduction** — Subtract, Wiener, or RNNoise (selectable in Advanced;
  Wiener is the default). Manual noise-profile learning from a selected
  noise-only region, plus a pause gate.
- **Click & hum removal** — declicker with sensitivity control, 50/60 Hz hum
  notch cascade (runs before noise reduction at Q=15 so notch ringing is
  cleaned with the pause instead of refilling it), de-esser, leveler.
- **Voice EQ** — 10-band EQ with presets, low-cut, warmth/clarity/air
  shelves, optional tape saturation.
- **Loudness** — −14 LUFS (YouTube/Reels) or −16 LUFS (podcast) targets with
  true-peak limiting on export.
- **Manual clean** — select a region and fill it with room tone looped from
  an explicitly chosen noise-only range; Original / Cleaned / Residual
  audition modes.

## Project documents

- Governing scope: [docs/PROJECT_SCOPE.md](docs/PROJECT_SCOPE.md)
- Technical requirements: [docs/TECHNICAL_REQUIREMENTS.md](docs/TECHNICAL_REQUIREMENTS.md)
- Critical noise-reduction audit: [docs/CRITICAL_NR_AUDIT_REPORT.md](docs/CRITICAL_NR_AUDIT_REPORT.md)
- Hum-ringing fix (Phase 2D): [docs/PHASE2D_HUM_RINGING_REPORT.md](docs/PHASE2D_HUM_RINGING_REPORT.md)
- Validation & listening gate (Phase 2E): [docs/PHASE2E_VALIDATION_REPORT.md](docs/PHASE2E_VALIDATION_REPORT.md)
