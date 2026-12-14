//! Octavius Audio Lab processing server (std HTTP, JSON + base64 audio).
//! POST /api/process {audioBase64?, ext?, demo?, state} ->
//! {ok, audioBase64 (WAV f32), lufsBefore, lufsAfter, peakDbAfter,
//!  durationSec, sampleRate, channels, peaks, origPeaks, spectrum, clicksRemoved}
//! GET /api/health -> {ok:true}

use craft_audio::{AudioBuffer, BitDepth, EncodeFormat, EncodeOptions};
use octavius_audio_lab_core::cleanup;
use octavius_audio_lab_core::{apply_gain_db, build_chain, measure_loudness, peak_linear, process_chunked, PluginSpec};
use serde_json::{json, Value};
use soundcraft_dsp::biquad::{Biquad, Coeffs, FilterType};
use std::io::{Read, Write};
use std::net::TcpListener;

const BANDS: [f32; 10] = [31.0, 63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
const BLOCK: usize = 8192;

// ---------- base64 ----------
const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let n = chunk.len();
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        out.push(B64[(b[0] >> 2) as usize] as char);
        out.push(B64[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if n > 1 { B64[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
        out.push(if n > 2 { B64[(b[2] & 63) as usize] as char } else { '=' });
    }
    out
}
fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut table = [255u8; 256];
    for (i, &c) in B64.iter().enumerate() { table[c as usize] = i as u8; }
    let bytes: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for chunk in bytes.chunks(4) {
        let mut v = [0u8; 4];
        for (i, &c) in chunk.iter().enumerate() {
            v[i] = if c == b'=' { 0 } else { match table[c as usize] { 255 => return Err(format!("bad base64 byte {c}")), x => x } };
        }
        out.push((v[0] << 2) | (v[1] >> 4));
        if chunk.len() > 2 && chunk[2] != b'=' { out.push(((v[1] & 15) << 4) | (v[2] >> 2)); }
        if chunk.len() > 3 && chunk[3] != b'=' { out.push(((v[2] & 3) << 6) | v[3]); }
    }
    Ok(out)
}

// ---------- demo fixture (same generator as the PoC) ----------
fn fixture() -> AudioBuffer {
    let sr = 48_000u32;
    let frames = (sr * 3) as usize;
    let mut ch = vec![0f32; frames];
    let mut rng: u64 = 0x1234_5678_9abc_def0;
    let mut lcg = move || { rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((rng >> 40) as f32 / (1u64 << 23) as f32) - 1.0 };
    let bursts = [(0.20, 0.90), (1.10, 1.80), (2.00, 2.70)];
    let mut prev = 0f32;
    for (i, s) in ch.iter_mut().enumerate() {
        let t = i as f32 / sr as f32;
        let mut env = 0f32;
        for &(a, b) in &bursts { if t >= a && t <= b { env = env.max(((t - a) / 0.03).min((b - t) / 0.03).clamp(0.0, 1.0)); } }
        let voice = 0.30 * (2.0 * std::f32::consts::PI * 140.0 * t).sin() + 0.16 * (2.0 * std::f32::consts::PI * 420.0 * t).sin() + 0.07 * (2.0 * std::f32::consts::PI * 2400.0 * t).sin();
        let n = lcg(); let d = n - prev; prev = n;
        let sib = if (1.25..1.45).contains(&t) { d * 0.10 } else { 0.0 };
        *s = voice * env + n * 0.012 + sib;
    }
    AudioBuffer { sample_rate: sr, channels: vec![ch] }
}

/// Multiresolution peaks: column count scales with duration (480..6000),
/// each column carries [min, max, rms] so quiet passages stay distinguishable
/// from loud ones even where min/max saturates.
/// Peaks of (orig − proc) computed on the fly — no residual buffer clone.
fn peaks_of_diff(orig: &AudioBuffer, proc: &AudioBuffer) -> Vec<Value> {
    let frames = orig.channels.first().map(|c| c.len()).unwrap_or(0);
    if frames == 0 { return Vec::new(); }
    let cols = (frames / 128).clamp(480, 6000);
    let per = (frames / cols).max(1);
    let mut out = Vec::new();
    for i in 0..cols {
        let a = i * per; let b = ((i + 1) * per).min(frames);
        if a >= b { break; }
        let (mut mn, mut mx, mut e, mut n) = (1f32, -1f32, 0f64, 0u64);
        for c in 0..orig.channels.len() {
            for j in a..b {
                let v = orig.channels[c][j] - proc.channels[c][j];
                mn = mn.min(v); mx = mx.max(v); e += (v as f64) * (v as f64); n += 1;
            }
        }
        let rms = if n > 0 { ((e / n as f64).sqrt()) as f32 } else { 0.0 };
        out.push(json!([mn, mx, rms]));
    }
    out
}

fn peaks_of(buf: &AudioBuffer) -> Vec<Value> {
    let frames = buf.channels.first().map(|c| c.len()).unwrap_or(0);
    if frames == 0 { return Vec::new(); }
    let cols = (frames / 128).clamp(480, 6000);
    let per = (frames / cols).max(1);
    let mut out = Vec::new();
    for i in 0..cols {
        let a = i * per; let b = ((i + 1) * per).min(frames);
        if a >= b { break; }
        let (mut mn, mut mx, mut e, mut n) = (1f32, -1f32, 0f64, 0u64);
        for c in &buf.channels {
            for &v in &c[a..b] { mn = mn.min(v); mx = mx.max(v); e += (v as f64) * (v as f64); n += 1; }
        }
        let rms = if n > 0 { ((e / n as f64).sqrt()) as f32 } else { 0.0 };
        out.push(json!([mn, mx, rms]));
    }
    out
}

fn spectrum_of(buf: &AudioBuffer) -> Vec<f32> {
    let ch0 = &buf.channels[0];
    let start = ch0.len().saturating_sub(8192) / 2;
    let seg: Vec<f32> = ch0[start..(start + 8192).min(ch0.len())].to_vec();
    let mags = soundcraft_dsp::spectrum::magnitude_db(&seg, 8192);
    // log-resample to 96 bins
    let mut out = Vec::with_capacity(96);
    for i in 0..96 {
        let f = (i as f32 / 95.0).powf(2.2);
        let idx = ((f * (mags.len() as f32 - 1.0)) as usize).min(mags.len() - 1);
        out.push(mags[idx]);
    }
    out
}

fn process_request(req: &Value) -> Result<Value, String> {
    let state = req.get("state").cloned().unwrap_or(json!({}));
    let g = |k: &str, d: f64| state.get(k).and_then(|v| v.as_f64()).unwrap_or(d);
    let on = |k: &str, d: bool| state.get(k).and_then(|v| v.as_bool()).unwrap_or(d);

    let mut buf: AudioBuffer = if req.get("demo").and_then(|v| v.as_bool()).unwrap_or(false) {
        fixture()
    } else {
        let b64 = req.get("audioBase64").and_then(|v| v.as_str()).ok_or("audioBase64 required (or demo:true)")?;
        let bytes = b64_decode(b64)?;
        let ext = req.get("ext").and_then(|v| v.as_str()).unwrap_or("wav");
        craft_audio::decode(&bytes, Some(ext)).map(|(_, b)| b).map_err(|e| format!("decode failed: {e}"))?
    };
    let sr = buf.sample_rate;
    let nch = buf.channels.len();
    let frames = buf.channels[0].len();
    // Whole-file guard: processing holds several full-buffer copies, so cap
    // duration explicitly instead of dying on allocation for very long files.
    if frames > sr as usize * 1800 {
        return Err(format!("file too long for whole-file processing ({} min > 30 min max)", frames / sr as usize / 60));
    }
    let lufs_before = measure_loudness(&buf);
    let orig_peaks = peaks_of(&buf);
    // Original passthrough is re-encoded on every parameter tweak — cache it
    // by a sampled-content key (unchanged input => reuse base64).
    let orig_b64 = {
        fn orig_key(b: &AudioBuffer) -> u64 {
            let mut h: u64 = 0xcbf29ce484222325;
            let mut mix = |x: u64| { h ^= x; h = h.wrapping_mul(0x100000001b3); };
            mix(b.sample_rate as u64); mix(b.channels.len() as u64);
            mix(b.channels.first().map(|c| c.len()).unwrap_or(0) as u64);
            for c in &b.channels {
                for (i, s) in c.iter().enumerate().step_by(997) { mix((i as u64) ^ (s.to_bits() as u64)); }
                if let (Some(f), Some(l)) = (c.first(), c.last()) { mix(f.to_bits() as u64); mix(l.to_bits() as u64); }
            }
            h
        }
        static ORIG_CACHE: std::sync::Mutex<Option<(u64, String)>> = std::sync::Mutex::new(None);
        let key = orig_key(&buf);
        let mut cache = ORIG_CACHE.lock().unwrap();
        if let Some((k, v)) = &*cache {
            if *k == key { v.clone() } else {
                let wav = craft_audio::encode(&buf, &EncodeOptions::new(EncodeFormat::Wav).with_bit_depth(BitDepth::Float32))
                    .map_err(|e| format!("encode original failed: {e}"))?;
                let s = b64_encode(&wav);
                *cache = Some((key, s.clone()));
                s
            }
        } else {
            let wav = craft_audio::encode(&buf, &EncodeOptions::new(EncodeFormat::Wav).with_bit_depth(BitDepth::Float32))
                .map_err(|e| format!("encode original failed: {e}"))?;
            let s = b64_encode(&wav);
            *cache = Some((key, s.clone()));
            s
        }
    };
    let mut clicks_removed = 0usize;
    let mut click_locations: Vec<f64> = Vec::new();
    let mut manual_filled = 0usize;
    let orig_buf = buf.clone();
    let mut nr_profile_source = "auto".to_string();
    let mut nr_profile_duration = 0.0f64;
    let mut nr_profile_range: Option<(usize, usize)> = None;
    let mut nr_profile_arg_used: Option<(usize, usize)> = None;
    let mut after_nr: Option<AudioBuffer> = None;

    if on("master", true) {
        // Manual clean: regions are filled ONLY from an explicitly selected
        // room-tone range (state.roomTone [startSec,endSec]). No tone set ->
        // regions are left untouched and reported as unfilled.
        let tone_range = state.get("roomTone").and_then(|t| {
            let a = t.get(0)?.as_f64()?; let b = t.get(1)?.as_f64()?;
            Some((((a * sr as f64) as usize).min(frames), (((b * sr as f64) as usize).min(frames))))
        });
        if let (Some(regs), Some(tone)) = (state.get("manualRegions").and_then(|v| v.as_array()), tone_range) {
            let regions: Vec<(usize, usize)> = regs.iter().filter_map(|r| {
                let a = r.get(0)?.as_f64()?; let b = r.get(1)?.as_f64()?;
                Some(((a * sr as f64) as usize, ((b * sr as f64) as usize).min(frames)))
            }).collect();
            if !regions.is_empty() && tone.1 > tone.0 {
                cleanup::fill_regions_with_tone(&mut buf, &regions, tone);
                manual_filled = regions.len();
            }
        }
        // Declick FIRST (before hum/NR/gate): its MAD detector is designed
        // for raw audio. Running it after the pause gate made it false-repair
        // gate-chopped residual edges (256 repairs in RNNoise mode,
        // audible crackle; removing either gate or declick eliminated it —
        // Phase 2E listening isolation). Clicks are also removed before the
        // hum notches so they cannot excite notch ringing.
        if on("clickOn", true) {
            let locs = cleanup::declick_with_locations(&mut buf, (g("clickSens", 50.0) / 100.0) as f32, on("clickLarge", true));
            clicks_removed = locs.len();
            click_locations = locs.iter().map(|&f| f as f64 / sr as f64).collect();
        }
        // Hum BEFORE noise reduction, Q=15 (Phase 2D candidate C, adopted
        // on measured evidence — see docs/PHASE2D_HUM_RINGING_REPORT.md):
        // notch ringing must be generated before NR+gate so its tail is
        // cleaned with the pause instead of refilling it afterwards.
        // Q=15 (tau ~0.095 s @50 Hz) measured ~12 dB lower standalone tail
        // than the previous Q=30 after-NR placement with no measurable
        // loud-speech change in chain (B-vs-C diff -24 dB rel. loud).
        if on("humOn", true) { cleanup::hum_notch_q(&mut buf, g("humHz", 50.0) as f32, 5, 15.0); }
        if on("nrOn", true) {
            let strength = (g("nrStrength", 85.0) / 100.0) as f32;
            // Manual profile: explicit user range, validated against the
            // decoded document's sample rate + channel count. Incompatible
            // profiles are never silently reused — fall back to automatic.
            let mut profile_arg: Option<(usize, usize)> = None;
            if let Some(pv) = state.get("nrProfile").filter(|v| !v.is_null()) {
                let psr = pv.get("sampleRate").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                let pch = pv.get("channels").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                if psr == sr && pch == nch {
                    if let (Some(a), Some(b)) = (pv.get("start").and_then(|v| v.as_f64()), pv.get("end").and_then(|v| v.as_f64())) {
                        let k0 = ((a * sr as f64) / 512.0).floor() as usize;
                        let k1 = (((b * sr as f64) / 512.0).ceil() as usize).max(k0 + 1);
                        profile_arg = Some((k0, k1));
                        nr_profile_source = "manual".to_string();
                        nr_profile_duration = b - a;
                        nr_profile_range = Some((((a * sr as f64) as usize).min(frames), (((b * sr as f64) as usize).min(frames))));
                    }
                } else {
                    nr_profile_source = "auto-fallback-incompatible".to_string();
                }
            }
            nr_profile_arg_used = profile_arg;
            if state.get("nrMode").and_then(|v| v.as_str()) == Some("rnnoise") {
                // RNNoise (evaluation candidate, non-default): 48 kHz mono
                // frames of 480; resample in/out when needed, one state per channel.
                let orig_sr = sr;
                if orig_sr != 48_000 {
                    buf.channels = soundcraft_dsp::offline::resample(&buf.channels, orig_sr, 48_000);
                    buf.sample_rate = 48_000;
                }
                for ch in buf.channels.iter_mut() {
                    let mut st = rnnoise::RnNoise::new();
                    st.denoise_mono(ch);
                }
                if orig_sr != 48_000 {
                    buf.channels = soundcraft_dsp::offline::resample(&buf.channels, 48_000, orig_sr);
                    buf.sample_rate = orig_sr;
                }
            } else if state.get("nrMode").and_then(|v| v.as_str()) == Some("wiener") {
                cleanup::noise_reduce_wiener(&mut buf, strength, profile_arg);
            } else {
                cleanup::noise_reduce(&mut buf, strength, profile_arg);
            }
            after_nr = Some(buf.clone());
            // Pause gate (adopted expander_gate): threshold auto-set from the
            // post-NR noise floor (15th-percentile 0.25 s window RMS + 5 dB).
            // This is what takes pauses from the NR residual floor toward
            // silence, which spectral subtraction alone cannot reach.
            if on("gateOn", true) {
                let win = (sr as usize) / 4;
                if win > 0 && frames > win {
                    let mut levels: Vec<f64> = Vec::new();
                    let mut s = 0usize;
                    while s + win <= frames {
                        let mut e = 0f64; let mut n = 0u64;
                        for c in &buf.channels { for &v in &c[s..s + win] { e += (v as f64) * (v as f64); n += 1; } }
                        if n > 0 { levels.push((e / n as f64).sqrt()); }
                        s += win;
                    }
                    levels.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                    if !levels.is_empty() {
                        let floor_rms = levels[((levels.len() as f32 * 0.15) as usize).min(levels.len() - 1)];
                        let floor_db = 20.0 * floor_rms.log10().max(-144.0);
                        let thr = (floor_db + 6.0).clamp(-60.0, -12.0) as f32;
                        cleanup::pause_gate(&mut buf, thr, 3.0, 42.0);
                    }
                }
            }
        }
        // (declick moved before hum/NR/gate — see clickOn block above;
        // hum stage likewise sits above NR since Phase 2D)

        // plugin chain (dynamic specs from state)
        let mut specs = Vec::new();
        let mut sat_params = [("drive", 0.0f32), ("mix", 100.0f32)];
        let mut eq1_specs: Vec<(f32, f32, f32, f32)> = Vec::new(); // type_choice, freq, gain, q
        if on("deessOn", true) { specs.push(PluginSpec { id: "de_esser", params: &[("freq", 6000.0), ("range", 12.0), ("threshold", -30.0)] }); }
        if on("eqOn", true) {
            if on("lowcut", true) { eq1_specs.push((3.0, 80.0, 0.0, 0.707)); eq1_specs.push((3.0, 80.0, 0.0, 0.707)); }
            let w = g("warmth", 0.0) as f32; if w.abs() > 0.01 { eq1_specs.push((1.0, 150.0, w, 0.707)); }
            let c = g("clarity", 0.0) as f32; if c.abs() > 0.01 { eq1_specs.push((0.0, 3000.0, c, 1.0)); }
            let a = g("air", 0.0) as f32; if a.abs() > 0.01 { eq1_specs.push((2.0, 8000.0, a, 0.707)); }
            if on("satOn", false) {
                sat_params[0].1 = (g("satAmt", 35.0) * 0.18) as f32;
                specs.push(PluginSpec { id: "saturator", params: &sat_params });
            }
        }
        if on("levOn", true) {
            specs.push(PluginSpec { id: "compressor", params: &[("threshold", -20.0), ("ratio", 3.0), ("attack", 10.0), ("release", 150.0), ("knee", 6.0), ("makeup", 3.0)] });
        }
        if !specs.is_empty() || !eq1_specs.is_empty() {
            // EQ1 tilt/lowcut sections first (own instances, per-section params are static per instance;
            // use one eq_1band instance per section via repeated specs is not possible, so apply via Biquad directly)
            let _ = &specs;
        }
        // low-cut + tilt sections via taken Biquad designs (same math as eq_1band)
        if on("eqOn", true) {
            let kinds = [FilterType::Peak, FilterType::LowShelf, FilterType::HighShelf, FilterType::HighPass];
            for &(ty, f, gn, q) in &eq1_specs {
                let coeffs = Coeffs::design(kinds[ty as usize], f, q, gn, sr as f32);
                for ch in buf.channels.iter_mut() { Biquad::new(coeffs).process_block(ch); }
            }
            // 10-band cascade (preset gains)
            if let Some(gains) = state.get("gains").and_then(|v| v.as_array()) {
                for (i, gv) in gains.iter().take(10).enumerate() {
                    let gn = gv.as_f64().unwrap_or(0.0) as f32;
                    if gn.abs() > 0.01 {
                        let coeffs = Coeffs::design(FilterType::Peak, BANDS[i], 1.41, gn, sr as f32);
                        for ch in buf.channels.iter_mut() { Biquad::new(coeffs).process_block(ch); }
                    }
                }
            }
        }
        if !specs.is_empty() {
            let mut chain = build_chain(&specs, sr, nch, BLOCK)?;
            buf = process_chunked(&mut chain, &buf, BLOCK);
        }
        if on("loudOn", true) {
            // Ordering invariant (Phase 1 fix): the maximizer is ALWAYS the
            // last stage — no gain is ever applied after it, so its ceiling
            // cannot be undone by a trim. Loudness is converged by iterating
            // the maximizer DRIVE (threshold = -drive): a fixed-threshold
            // limiter re-boosts after any pre-trim (fixed-point trap at the
            // ceiling), whereas reducing drive reduces output loudness at
            // the same ceiling. True peak (inter-sample) is measured after
            // and, if above -1 dBTP, drive is reduced further and the
            // maximizer re-imposed last. Sample-peak ceiling (-1 dBFS) and
            // true-peak ceiling (-1 dBTP) are reported separately.
            let target = g("loudTarget", -14.0) as f32;
            let pre = buf.clone();
            let mut drive = 6.0f32;
            for _ in 0..5 {
                let thr = -drive;
                let maxspec = [PluginSpec { id: "maximizer", params: &[("threshold", thr), ("ceiling", -1.0), ("release", 50.0)] }];
                let mut mx = build_chain(&maxspec, sr, nch, BLOCK)?;
                buf = process_chunked(&mut mx, &pre, BLOCK);
                let cur = measure_loudness(&buf);
                if !cur.is_finite() { break; }
                let err = target - cur;
                if err.abs() <= 0.05 { break; }
                drive = (drive + err).clamp(0.0, 12.0);
            }
            for _ in 0..3 {
                let tp = octavius_audio_lab_core::measure_true_peak_db(&buf);
                if !tp.is_finite() || tp <= -1.0 { break; }
                drive = (drive - (tp + 1.0)).clamp(0.0, 12.0);
                let thr = -drive;
                let maxspec = [PluginSpec { id: "maximizer", params: &[("threshold", thr), ("ceiling", -1.0), ("release", 50.0)] }];
                let mut mx = build_chain(&maxspec, sr, nch, BLOCK)?;
                buf = process_chunked(&mut mx, &pre, BLOCK);
            }
        }
    }

    let (lufs_after, true_peak_after) = octavius_audio_lab_core::measure_loudness_and_true_peak(&buf);
    let peak = peak_linear(&buf);
    let wav = craft_audio::encode(&buf, &EncodeOptions::new(EncodeFormat::Wav).with_bit_depth(BitDepth::Float32))
        .map_err(|e| format!("encode failed: {e}"))?;
    // Independent exported-file measurement: decode the bytes we ship and
    // measure true peak on the decoded audio, not just the in-memory buffer.
    let true_peak_exported = craft_audio::decode(&wav, Some("wav"))
        .map(|(_, b)| octavius_audio_lab_core::measure_true_peak_db(&b))
        .unwrap_or(f32::NAN);
    // NR diagnostics: RMS reduction over the manual profile range (orig vs
    // final cleaned). Null for automatic profiling (no single range).
    let nr_reduction_db: Option<f64> = nr_profile_range.and_then(|(a, b)| {
        if b <= a { return None; }
        let rms = |src: &AudioBuffer| -> f64 {
            let mut e = 0f64; let mut n = 0u64;
            for c in &src.channels { for &v in &c[a..b] { e += (v as f64) * (v as f64); n += 1; } }
            if n == 0 { 0.0 } else { (e / n as f64).sqrt() }
        };
        let (o, p) = (rms(&orig_buf), rms(&buf));
        if o > 0.0 && p > 0.0 { Some(20.0 * (o / p).log10()) } else { None }
    });
    // Residual audition: output = original - after-NR (what NR removed).
    let audition = state.get("audition").and_then(|v| v.as_str()).unwrap_or("cleaned").to_string();
    let out_wav = if audition == "residual" {
        if let Some(ref an) = after_nr {
            let mut resid = orig_buf.clone();
            for (rc, ac) in resid.channels.iter_mut().zip(an.channels.iter()) {
                for (r, a) in rc.iter_mut().zip(ac.iter()) { *r -= *a; }
            }
            craft_audio::encode(&resid, &EncodeOptions::new(EncodeFormat::Wav).with_bit_depth(BitDepth::Float32))
                .map_err(|e| format!("encode residual failed: {e}"))?
        } else { wav.clone() }
    } else { wav.clone() };
    // Independent analysis products (computed from the PCM buffers, not from
    // processor-internal gains): spectrogram, residual peaks, speech
    // leakage into the residual, learned noise-profile spectrum.
    let residual_peaks = after_nr.as_ref().map(|an| peaks_of_diff(&orig_buf, an));
    let speech_leakage_db: Option<f64> = after_nr.as_ref().map(|an| {
        let blk = 4096usize;
        let mut pairs: Vec<(f64, f64)> = Vec::new();
        let mut i = 0usize;
        while i < frames {
            let b = (i + blk).min(frames);
            let (mut eo, mut er, mut n) = (0f64, 0f64, 0u64);
            for c in 0..orig_buf.channels.len() {
                for j in i..b {
                    let o = orig_buf.channels[c][j] as f64;
                    let r = (orig_buf.channels[c][j] - an.channels[c][j]) as f64;
                    eo += o * o; er += r * r; n += 1;
                }
            }
            if n > 0 { pairs.push((eo / n as f64, er / n as f64)); }
            i = b;
        }
        pairs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let take = (pairs.len() / 10).max(1);
        let (so, sr_): (f64, f64) = pairs[..take].iter().fold((0.0, 0.0), |(ao, ar), p| (ao + p.0, ar + p.1));
        if so > 0.0 { 10.0 * (sr_ / so).log10() } else { f64::NAN }
    });
    let nr_profile_spectrum_db = if on("nrOn", true) {
        cleanup::profile_spectrum_db(&orig_buf, nr_profile_arg_used, 64)
    } else { Vec::new() };
    let spectrogram_data = octavius_audio_lab_core::spectrogram_db(&buf, 240, 96);
    Ok(json!({
        "ok": true,
        "audioBase64": b64_encode(&out_wav),
        "audition": audition,
        "nrProfileSource": nr_profile_source,
        "nrProfileDurationSec": nr_profile_duration,
        "nrReductionDb": nr_reduction_db,
        "nrMode": state.get("nrMode").and_then(|v| v.as_str()).unwrap_or("subtract"),
        "origAudioBase64": orig_b64,
        "lufsBefore": lufs_before, "lufsAfter": lufs_after,
        "peakDbAfter": if peak > 0.0 { 20.0 * peak.log10() } else { -144.0 },
        "truePeakDbAfter": true_peak_after,
        "truePeakDbExported": true_peak_exported,
        "manualFilledRegions": manual_filled,
        "durationSec": frames as f64 / sr as f64,
        "sampleRate": sr, "channels": nch,
        "peaks": peaks_of(&buf), "origPeaks": orig_peaks,
        "residualPeaks": residual_peaks,
        "spectrogram": {"cols": 240, "rows": 96, "data": spectrogram_data},
        "speechLeakageDb": speech_leakage_db,
        "nrProfileSpectrumDb": nr_profile_spectrum_db,
        "spectrum": spectrum_of(&buf),
        "clicks": click_locations,
        "clicksRemoved": clicks_removed,
    }))
}

fn handle(mut stream: std::net::TcpStream) {
    let mut header = Vec::new();
    let mut buf = [0u8; 8192];
    let mut body_start: Option<usize> = None;
    while body_start.is_none() {
        match stream.read(&mut buf) {
            Ok(0) => return,
            Ok(n) => {
                header.extend_from_slice(&buf[..n]);
                if let Some(p) = header.windows(4).position(|w| w == b"\r\n\r\n") { body_start = Some(p + 4); }
                if header.len() > 1_000_000 { break; }
            }
            Err(_) => return,
        }
    }
    let head_end = body_start.unwrap_or(header.len());
    let head = String::from_utf8_lossy(&header[..head_end]).to_string();
    let mut lines = head.lines();
    let first = lines.next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");
    let content_length: usize = head.lines()
        .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
        .unwrap_or(0);
    // --- Phase 1 hardening: Host + Origin validation, body-size cap ---
    const MAX_BODY: usize = 32 * 1024 * 1024;
    const ALLOWED_ORIGINS: [&str; 2] = ["http://127.0.0.1:5173", "http://localhost:5173"];
    let header_val = |name: &str| head.lines()
        .find_map(|l| l.to_ascii_lowercase().strip_prefix(name).map(|v| v.trim().to_string()));
    let host_ok = header_val("host:").map(|h| h.starts_with("127.0.0.1") || h.starts_with("localhost")).unwrap_or(false);
    let origin = header_val("origin:");
    let acao: Option<String> = origin.clone().filter(|o| ALLOWED_ORIGINS.contains(&o.as_str()));
    let origin_ok = origin.is_none() || acao.is_some();
    let early = if !host_ok || !origin_ok {
        Some((403u32, json!({"ok": false, "error": "forbidden host/origin"}).to_string()))
    } else if content_length > MAX_BODY {
        Some((413u32, json!({"ok": false, "error": "request body too large (max 32 MiB)"}).to_string()))
    } else { None };
    if let Some((status, payload)) = early {
        let acao_hdr = acao.as_ref().map(|o| format!("Access-Control-Allow-Origin: {o}\r\n")).unwrap_or_default();
        let resp = format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{acao_hdr}Connection: close\r\n\r\n{}", payload.len(), payload);
        let _ = stream.write_all(resp.as_bytes());
        return;
    }
    let mut body = header[head_end..].to_vec();
    while body.len() < content_length {
        let mut chunk = vec![0u8; 65536];
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => body.extend_from_slice(&chunk[..n]),
            Err(_) => break,
        }
    }
    let (status, payload): (u32, String) = match (method, path) {
        ("GET", "/api/health") => (200, json!({"ok": true}).to_string()),
        ("POST", "/api/process") => {
            // Serialize renders: each holds several full-file buffers; parallel
            // renders on long files exhausted memory (observed OOM crash).
            if PROCESSING.swap(true, std::sync::atomic::Ordering::SeqCst) {
                (503, json!({"ok": false, "error": "another render is in progress, please retry"}).to_string())
            } else {
                let t0 = std::time::Instant::now();
                let r = match serde_json::from_slice::<Value>(&body) {
                    Ok(req) => match process_request(&req) {
                        Ok(v) => { eprintln!("[api] POST /api/process {}ms ok", t0.elapsed().as_millis()); (200, v.to_string()) }
                        Err(e) => { eprintln!("[api] POST /api/process {}ms ERR {e}", t0.elapsed().as_millis()); (400, json!({"ok": false, "error": e}).to_string()) }
                    },
                    Err(e) => (400, json!({"ok": false, "error": format!("bad json: {e}")}).to_string()),
                };
                PROCESSING.store(false, std::sync::atomic::Ordering::SeqCst);
                r
            }
        },
        ("OPTIONS", _) => (204, String::new()),
        _ => (404, json!({"ok": false, "error": "not found"}).to_string()),
    };
    let acao_hdr = acao.as_ref().map(|o| format!("Access-Control-Allow-Origin: {o}\r\nAccess-Control-Allow-Headers: content-type\r\nAccess-Control-Allow-Methods: GET,POST,OPTIONS\r\n")).unwrap_or_default();
    let resp = format!(
        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{acao_hdr}Connection: close\r\n\r\n{}",
        payload.len(), payload
    );
    let _ = stream.write_all(resp.as_bytes());
}

static ACTIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static PROCESSING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn main() {
    let port: u16 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(8787);
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("bind");
    eprintln!("octavius-audio-lab-server listening on http://127.0.0.1:{port}");
    use std::sync::atomic::Ordering;
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            if ACTIVE.fetch_add(1, Ordering::SeqCst) >= 4 {
                let payload = "{\"ok\":false,\"error\":\"server busy (max 4 concurrent)\"}";
                let resp = format!("HTTP/1.1 503 X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
                ACTIVE.fetch_sub(1, Ordering::SeqCst);
                continue;
            }
            std::thread::spawn(move || { handle(s); ACTIVE.fetch_sub(1, Ordering::SeqCst); });
        }
    }
}
