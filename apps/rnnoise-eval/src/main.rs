//! Isolated RNNoise evaluation (Phase 2-D): identical input through
//! (A) the existing Octavius Wiener reducer (unchanged, strength 0.85)
//! and (B) RNNoise, with NO loudness normalization, EQ, dynamics or
//! gating applied to either — raw reducer outputs only.
//! Usage: rnnoise-eval <input.mp3|wav> <outdir> | rnnoise-eval --synthetic <outdir>

use craft_audio::{AudioBuffer, BitDepth, EncodeFormat, EncodeOptions};
use octavius_audio_lab_core::cleanup;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn write_wav(dir: &Path, name: &str, buf: &AudioBuffer) {
    let bytes = craft_audio::encode(buf, &EncodeOptions::new(EncodeFormat::Wav).with_bit_depth(BitDepth::Float32))
        .expect("encode wav");
    std::fs::write(dir.join(name), bytes).expect("write wav");
    println!("wrote {name}");
}

fn residual(orig: &AudioBuffer, proc: &AudioBuffer) -> AudioBuffer {
    let channels = orig.channels.iter().zip(proc.channels.iter()).map(|(o, p)| {
        o.iter().zip(p.iter()).map(|(a, b)| a - b).collect::<Vec<f32>>()
    }).collect();
    AudioBuffer { sample_rate: orig.sample_rate, channels }
}

fn synthetic() -> AudioBuffer {
    // Deterministic proxy: harmonic speech-like bursts + steady hiss.
    let sr = 48_000u32;
    let frames = (sr * 6) as usize;
    let mut rng: u64 = 0x853c_49e6_748f_ea9b;
    let mut next = move || {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((rng >> 40) as f32 / (1u64 << 23) as f32) - 1.0
    };
    let mut ch = vec![0f32; frames];
    let bursts = [(0.5, 1.6), (2.2, 3.4), (4.0, 5.2)];
    for (i, s) in ch.iter_mut().enumerate() {
        let t = i as f32 / sr as f32;
        let mut env = 0f32;
        for &(a, b) in &bursts {
            if t >= a && t <= b { env = env.max(((t - a) / 0.03).min((b - t) / 0.03).clamp(0.0, 1.0)); }
        }
        *s = (0.30 * (2.0 * std::f32::consts::PI * 150.0 * t).sin()
            + 0.16 * (2.0 * std::f32::consts::PI * 410.0 * t).sin()) * env
            + next() * 0.05;
    }
    AudioBuffer { sample_rate: sr, channels: vec![ch] }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (mut buf, outdir) = if args.get(1).map(|s| s == "--synthetic").unwrap_or(false) {
        (synthetic(), PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "out".into())))
    } else {
        let input = args.get(1).expect("usage: rnnoise-eval <input> <outdir> | --synthetic <outdir>");
        let outdir = PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "out".into()));
        let bytes = std::fs::read(input).expect("read input");
        let ext = Path::new(input).extension().and_then(|e| e.to_str()).unwrap_or("wav").to_string();
        let (_info, decoded) = craft_audio::decode(&bytes, Some(&ext)).expect("decode input");
        (decoded, outdir)
    };
    std::fs::create_dir_all(&outdir).expect("create outdir");
    let src_sr = buf.sample_rate;
    let mut resampled = false;
    if buf.sample_rate != 48_000 {
        let ch = soundcraft_dsp::offline::resample(&buf.channels, buf.sample_rate, 48_000);
        buf = AudioBuffer { sample_rate: 48_000, channels: ch };
        resampled = true;
    }
    let orig = buf.clone();
    println!("input sr={} (resampled={}) channels={} frames={}", src_sr, resampled, buf.channels.len(), buf.channels[0].len());

    // A: existing Wiener (unchanged implementation/parameters; diag variant
    // produces identical samples, verified by unit test, plus Rule-5 stats)
    let t0 = Instant::now();
    let mut a = orig.clone();
    let wiener_diag = cleanup::noise_reduce_wiener_diag(&mut a, 0.85, None);
    let wiener_ms = t0.elapsed().as_millis();

    // D: Subtract baseline only (isolated, no other stages)
    let t0 = Instant::now();
    let mut d = orig.clone();
    let subtract_diag = cleanup::noise_reduce_diag(&mut d, 0.85, None);
    let subtract_ms = t0.elapsed().as_millis();

    // B: RNNoise, one state per channel, 480-sample frames
    let t0 = Instant::now();
    let mut b = orig.clone();
    for ch in b.channels.iter_mut() {
        let mut st = rnnoise::RnNoise::new();
        st.denoise_mono(ch);
    }
    let rnnoise_ms = t0.elapsed().as_millis();

    write_wav(&outdir, "orig.wav", &orig);
    write_wav(&outdir, "wiener.wav", &a);
    write_wav(&outdir, "subtract.wav", &d);
    write_wav(&outdir, "rnnoise.wav", &b);
    write_wav(&outdir, "wiener_residual.wav", &residual(&orig, &a));
    write_wav(&outdir, "subtract_residual.wav", &residual(&orig, &d));
    write_wav(&outdir, "rnnoise_residual.wav", &residual(&orig, &b));

    let diag_json = |x: &cleanup::NrDiagnostics| serde_json::json!({
        "totalBins": x.total_bins, "meanGainDb": x.mean_gain_db, "medianGainDb": x.median_gain_db,
        "pctGe3db": x.pct_at_least_3db, "pctGe6db": x.pct_at_least_6db,
        "pctGe10db": x.pct_at_least_10db, "pctGe15db": x.pct_at_least_15db,
        "speechBins": x.speech_bins, "speechMeanGainDb": x.speech_mean_gain_db,
        "speechMedianGainDb": x.speech_median_gain_db, "speechPctGe6db": x.speech_pct_at_least_6db,
        "speechPctGe10db": x.speech_pct_at_least_10db,
        "noiseBins": x.noise_bins, "noiseMeanGainDb": x.noise_mean_gain_db,
        "noiseMedianGainDb": x.noise_median_gain_db, "noisePctGe6db": x.noise_pct_at_least_6db,
        "noisePctGe10db": x.noise_pct_at_least_10db,
        "weightedMeanGainDb": x.weighted_mean_gain_db,
        "speechWeightedMeanGainDb": x.speech_weighted_mean_gain_db,
        "noiseWeightedMeanGainDb": x.noise_weighted_mean_gain_db,
        "bandMeanGainDb": x.band_mean_gain_db, "bandNoiseMeanGainDb": x.band_noise_mean_gain_db,
        "bandProfilePower": x.band_profile_power,
    });
    let metrics = serde_json::json!({
        "inputSampleRate": src_sr,
        "resampledTo48k": resampled,
        "channels": orig.channels.len(),
        "frames": orig.channels[0].len(),
        "frameSize": rnnoise::RnNoise::frame_size(),
        "wienerMs": wiener_ms,
        "subtractMs": subtract_ms,
        "rnnoiseMs": rnnoise_ms,
        "wienerDiag": diag_json(&wiener_diag),
        "subtractDiag": diag_json(&subtract_diag),
    });
    std::fs::write(outdir.join("metrics.json"), serde_json::to_string_pretty(&metrics).unwrap()).expect("write metrics");
    println!("wiener {wiener_ms}ms rnnoise {rnnoise_ms}ms");
}
