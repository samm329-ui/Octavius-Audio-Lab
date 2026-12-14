# Octavius Audio Lab — Web UI

React + TypeScript front end replicating the GFXMentor Clean layout
(Basic/Advanced, waveform/spectrum, knobs, preset dropdown, 10-band EQ,
meters) on top of the Rust core in this repository.

## Run (two processes)

```powershell
# 1) Rust processing server (port 8787), from repo root:
cargo run --offline -p octavius-audio-lab-server
#    (or: cargo run -p octavius-audio-lab-server 8787)

# 2) Web UI (port 5173):
cd apps/audio-lab-web
npm install   # first time only
npm run dev
```

Open http://127.0.0.1:5173 — a demo voice loads and processes automatically.
Every control (knobs, preset dropdown + ◀▶, LED toggles, loudness targets,
10-band sliders, transport, manual-clean regions, recording, download,
save/default, dark mode) is wired to the Rust server; audio never leaves
the local machine beyond 127.0.0.1.

## Checks performed

- `npm run build` (tsc + vite production build)
- API state matrix against the server (default, −16 LUFS, master-off
  bypass, NR/click off, preset gains) — loudness lands exact to target.
- Browser probes (Chromium CDP): initial Ready status, preset cycle
  Natural→Warm→Natural, loudness switching, De-esser toggle persistence,
  play/pause, Guide modal, Advanced switch, Spectrum view, Dark theme.
  Screenshots: `screenshots/` (git-ignored).
