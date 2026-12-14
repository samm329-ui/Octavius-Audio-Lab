//! Octavius Audio Lab PoC binary (gate steps 2–5, internal sources only):
//! synthetic voice fixture -> craft-audio WAV decode -> audio-lab-core chain
//! (EQ7 -> de-esser -> compressor -> maximizer, 4096-frame blocks) ->
//! loudness to -16 LUFS -> WAV + MP3 export round-trip.

use craft_audio::{AudioBuffer, BitDepth, EncodeFormat, EncodeOptions};
use octavius_audio_lab_core::{apply_gain_db, build_chain, measure_loudness, peak_linear, process_chunked, PluginSpec};
use std::path::PathBuf;

const SR: u32 = 48_000;
const BLOCK: usize = 4096;

fn lcg(state: &mut u64) -> f32 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*state >> 40) as f32 / (1u64 << 23) as f32) - 1.0
}

/// Synthetic speech-like fixture: formant-ish bursts with syllable gating,
/// constant hiss, and a sibilant burst (difference-emphasised noise).
fn fixture() -> AudioBuffer {
    let frames = (SR * 3) as usize;
    let mut ch = vec![0f32; frames];
    let mut rng: u64 = 0x1234_5678_9abc_def0;
    let bursts = [(0.20, 0.90), (1.10, 1.80), (2.00, 2.70)];
    let mut prev_noise = 0f32;
    for (i, s) in ch.iter_mut().enumerate() {
        let t = i as f32 / SR as f32;
        let mut env = 0f32;
        for &(a, b) in &bursts {
            if t >= a && t <= b {
                let edge = ((t - a) / 0.03).min((b - t) / 0.03).clamp(0.0, 1.0);
                env = env.max(edge);
            }
        }
        let voice = 0.30 * (2.0 * std::f32::consts::PI * 140.0 * t).sin()
            + 0.16 * (2.0 * std::f32::consts::PI * 420.0 * t).sin()
            + 0.07 * (2.0 * std::f32::consts::PI * 2400.0 * t).sin();
        let noise = lcg(&mut rng);
        let diff = noise - prev_noise;
        prev_noise = noise;
        let hiss = noise * 0.012;
        let sib = if (1.25..1.45).contains(&t) { diff * 0.10 } else { 0.0 };
        *s = voice * env + hiss + sib;
    }
    AudioBuffer { sample_rate: SR, channels: vec![ch] }
}

fn check(name: &str, cond: bool) {
    println!("{} {}", if cond { "PASS" } else { "FAIL" }, name);
    assert!(cond, "check failed: {name}");
}

fn main() {
    let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("out");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    // --- fixture + WAV encode/decode round-trip (craft-audio) ---
    let fx = fixture();
    let wav_in = craft_audio::encode(&fx, &EncodeOptions::new(EncodeFormat::Wav).with_bit_depth(BitDepth::Float32))
        .expect("encode fixture wav");
    std::fs::write(out_dir.join("fixture.wav"), &wav_in).expect("write fixture");
    let (_info, decoded) = craft_audio::decode(&wav_in, Some("wav")).expect("decode fixture wav");
    check("decode round-trip frames/sr", decoded.sample_rate == SR && decoded.channels[0].len() == fx.channels[0].len());
    let lufs_before = measure_loudness(&decoded);
    println!("loudness before: {lufs_before:.2} LUFS, peak {:.4}", peak_linear(&decoded));

    // --- chain via audio-lab-core (verifies audiosuite flags + params) ---
    let specs = [
        PluginSpec { id: "eq_7band", params: &[("hpf_on", 1.0), ("hpf_freq", 80.0), ("low_shelf_gain", 2.0), ("high_shelf_gain", 2.0)] },
        PluginSpec { id: "de_esser", params: &[("freq", 6000.0), ("range", 12.0), ("threshold", -30.0)] },
        PluginSpec { id: "compressor", params: &[("threshold", -20.0), ("ratio", 3.0), ("attack", 10.0), ("release", 150.0), ("knee", 6.0), ("makeup", 3.0)] },
        PluginSpec { id: "maximizer", params: &[("threshold", -6.0), ("ceiling", -1.0), ("release", 50.0)] },
    ];
    for spec in &specs {
        let on = soundcraft_dsp::plugin_info(spec.id).map(|i| i.audiosuite).unwrap_or(false);
        check(&format!("{} audiosuite=true", spec.id), on);
    }
    let mut chain = build_chain(&specs, SR, 1, BLOCK).expect("build chain");
    let mut processed = process_chunked(&mut chain, &decoded, BLOCK);
    check("no NaN/Inf after chain", processed.channels.iter().flatten().all(|s| s.is_finite()));

    // --- loudness to -16 LUFS by gain, then re-measure ---
    let lufs_mid = measure_loudness(&processed);
    println!("loudness after chain: {lufs_mid:.2} LUFS, peak {:.4}", peak_linear(&processed));
    if lufs_mid.is_finite() {
        let gain_db = -16.0 - lufs_mid;
        apply_gain_db(&mut processed, gain_db);
        println!("applied loudness gain {gain_db:+.2} dB");
    }
    let lufs_final = measure_loudness(&processed);
    println!("loudness final: {lufs_final:.2} LUFS, peak {:.4}", peak_linear(&processed));
    check("loudness finite and within 1.5 LU of -16", lufs_final.is_finite() && (lufs_final + 16.0).abs() < 1.5);
    check("peak <= 1.0 after maximizer+gain", peak_linear(&processed) <= 1.0);

    // --- export WAV + MP3, decode back ---
    let frames = processed.channels[0].len();
    let wav_out = craft_audio::encode(&processed, &EncodeOptions::new(EncodeFormat::Wav).with_bit_depth(BitDepth::Float32))
        .expect("encode processed wav");
    std::fs::write(out_dir.join("processed.wav"), &wav_out).expect("write processed wav");
    let (_i2, back) = craft_audio::decode(&wav_out, Some("wav")).expect("decode processed wav");
    check("processed wav frames preserved", back.channels[0].len() == frames);

    let mp3_out = craft_audio::encode(&processed, &EncodeOptions::new(EncodeFormat::Mp3)).expect("encode mp3 (mp3-encode feature)");
    std::fs::write(out_dir.join("processed.mp3"), &mp3_out).expect("write mp3");
    let (_i3, mp3_back) = craft_audio::decode(&mp3_out, Some("mp3")).expect("decode mp3");
    check("mp3 round-trip non-empty", !mp3_back.channels.is_empty() && !mp3_back.channels[0].is_empty());

    println!("ALL POC CHECKS PASSED");
}
