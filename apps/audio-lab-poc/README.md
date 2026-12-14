# Octavius Audio Lab — integration PoC binary

Self-contained: depends only on this repository's `crates/` (adopted
`soundcraft-dsp`, `craft-audio`, `craft-media`, `craft-xml` sources copied
into the repo — no paths into `Assests/`).

```powershell
cargo run -p octavius-audio-lab-poc
```

Proves (gate steps 2–5, see `docs/SOUNDCRAFT_REQUIREMENTS.md` §8): fixture
WAV decode → chunked EQ7/de-esser/compressor/maximizer chain via
`octavius-audio-lab-core` → loudness −16.00 LUFS → WAV + MP3 export
round-trips. Outputs in `apps/audio-lab-poc/out/` (git-ignored media).

Limits: synthetic fixture only; peaks call and long-file streaming not yet
exercised; quality assessment is gate step 6.
