//! Own cleanup cores that SoundCraft does not provide:
//! spectral noise reduction (profile + STFT gain + overlap-add),
//! declick detection/interpolation repair, hum notch cascade,
//! and manual room-tone fill. All operate in place on planar f32.

use craft_audio::AudioBuffer;
use rustfft::num_complex::Complex;
use rustfft::FftPlanner;
use soundcraft_dsp::biquad::{Biquad, Coeffs, FilterType};

const WIN: usize = 2048;
const HOP: usize = 512;

fn hann(n: usize) -> Vec<f32> {
    (0..n).map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (n - 1) as f32).cos()).collect()
}

/// Frame RMS list of the mono mix, frame k starting at k*HOP (zero-padded tails).
fn frame_list(sig: &[f32]) -> Vec<usize> {
    if sig.is_empty() { return Vec::new(); }
    let mut starts = Vec::new();
    let mut s = 0usize;
    while s < sig.len() { starts.push(s); s += HOP; }
    starts
}

fn windowed(sig: &[f32], start: usize, win: &[f32], fft_in: &mut [Complex<f32>]) {
    for i in 0..WIN {
        let v = sig.get(start + i).copied().unwrap_or(0.0);
        fft_in[i] = Complex::new(v * win[i], 0.0);
    }
}

/// Spectral gain estimator selection (Phase 2 experiment; default stays Subtract).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NrMode { Subtract, Wiener }

/// Baseline spectral-subtraction noise reduction (frozen Phase 2 baseline).
/// `strength` 0..1. Profile frames are taken from `profile` (frame range)
/// or, if None, the quietest 20% of frames.
pub fn noise_reduce(buf: &mut AudioBuffer, strength: f32, profile: Option<(usize, usize)>) {
    noise_reduce_mode(buf, strength, profile, NrMode::Subtract, None);
}

/// Decision-directed Wiener-style estimator (candidate, measured against baseline).
pub fn noise_reduce_wiener(buf: &mut AudioBuffer, strength: f32, profile: Option<(usize, usize)>) {
    noise_reduce_mode(buf, strength, profile, NrMode::Wiener, None);
}

/// Suppression diagnostics (CRITICAL AUDIT Rule 5): describes the ACTUAL
/// applied per-bin gains (after all smoothing, i.e. the values multiplied
/// into the FFT), measured during reduction. Collecting them never alters
/// the gains. Gain dB histogram resolution is 0.25 dB over [-60, 0] dB.
/// Frame classification: "speech-active" = mono frame RMS > 2x the median
/// RMS of the profile-selected frames; "noise-only" = RMS < 1.25x that
/// median (frames between are in neither class). Counts are channel-frames.
#[derive(Clone, Debug)]
pub struct NrDiagnostics {
    pub total_bins: u64,
    pub mean_gain_db: f32,
    pub median_gain_db: f32,
    pub pct_at_least_3db: f32,
    pub pct_at_least_6db: f32,
    pub pct_at_least_10db: f32,
    pub pct_at_least_15db: f32,
    pub speech_bins: u64,
    pub speech_mean_gain_db: f32,
    pub speech_median_gain_db: f32,
    pub speech_pct_at_least_6db: f32,
    pub speech_pct_at_least_10db: f32,
    pub noise_bins: u64,
    pub noise_mean_gain_db: f32,
    pub noise_median_gain_db: f32,
    pub noise_pct_at_least_6db: f32,
    pub noise_pct_at_least_10db: f32,
    /// Energy-weighted (by bin power |X|^2) mean gain dB. Unweighted bin
    /// means are dominated by empty bins even during speech; these show
    /// what happens to the energy-carrying bins.
    pub weighted_mean_gain_db: f32,
    pub speech_weighted_mean_gain_db: f32,
    pub noise_weighted_mean_gain_db: f32,
    /// Mean applied gain (dB) per band [20-120, 120-400, 400-1k, 1-3k, 3-7k, 7-12k, 12k+].
    pub band_mean_gain_db: [f32; 7],
    pub band_noise_mean_gain_db: [f32; 7],
    /// Estimated noise power per band: mean over bins of profile_mag^2 * 1.443
    /// (STFT magnitude^2 scale, same scaling as the reducer's gamma).
    pub band_profile_power: [f32; 7],
}

const HIST_BINS: usize = 241; // 0.25 dB steps over [-60, 0]
#[derive(Clone)]
struct DiagCollector {
    hist_all: [u64; HIST_BINS], hist_speech: [u64; HIST_BINS], hist_noise: [u64; HIST_BINS],
    sum_all: f64, sum_speech: f64, sum_noise: f64,
    wsum_all: f64, wsum_speech: f64, wsum_noise: f64,
    wtot_all: f64, wtot_speech: f64, wtot_noise: f64,
    cnt_all: u64, cnt_speech: u64, cnt_noise: u64,
    band_sum: [f64; 7], band_cnt: [u64; 7],
    band_noise_sum: [f64; 7], band_noise_cnt: [u64; 7],
    band_profile_power: [f32; 7],
}
impl DiagCollector {
    fn new() -> Self {
        Self { hist_all: [0; HIST_BINS], hist_speech: [0; HIST_BINS], hist_noise: [0; HIST_BINS],
               sum_all: 0.0, sum_speech: 0.0, sum_noise: 0.0,
               wsum_all: 0.0, wsum_speech: 0.0, wsum_noise: 0.0, wtot_all: 0.0, wtot_speech: 0.0, wtot_noise: 0.0,
               cnt_all: 0, cnt_speech: 0, cnt_noise: 0,
               band_sum: [0.0; 7], band_cnt: [0; 7], band_noise_sum: [0.0; 7], band_noise_cnt: [0; 7],
               band_profile_power: [0.0; 7] }
    }
    fn push(&mut self, gain: f32, speech: bool, noise: bool, band: usize, power: f32) {
        let db = (20.0 * gain.max(1e-6).log10()).clamp(-60.0, 0.0) as f64;
        let p = power as f64;
        let idx = (((db + 60.0) / 0.25) as usize).min(HIST_BINS - 1);
        self.hist_all[idx] += 1; self.sum_all += db; self.cnt_all += 1;
        self.wsum_all += db * p; self.wtot_all += p;
        self.band_sum[band] += db; self.band_cnt[band] += 1;
        if speech {
            self.hist_speech[idx] += 1; self.sum_speech += db; self.cnt_speech += 1;
            self.wsum_speech += db * p; self.wtot_speech += p;
        }
        if noise {
            self.hist_noise[idx] += 1; self.sum_noise += db; self.cnt_noise += 1;
            self.wsum_noise += db * p; self.wtot_noise += p;
            self.band_noise_sum[band] += db; self.band_noise_cnt[band] += 1;
        }
    }
    fn median(hist: &[u64; HIST_BINS], cnt: u64) -> f32 {
        if cnt == 0 { return 0.0; }
        let target = cnt.div_ceil(2);
        let mut acc = 0u64;
        for (i, &c) in hist.iter().enumerate() {
            acc += c;
            if acc >= target { return -60.0 + i as f32 * 0.25 + 0.125; }
        }
        0.0
    }
    fn pct_at_least(hist: &[u64; HIST_BINS], cnt: u64, db: f32) -> f32 {
        if cnt == 0 { return 0.0; }
        // bins entirely below -db (histogram resolution 0.25 dB)
        let upto = (((-db + 60.0) / 0.25) as usize).min(HIST_BINS);
        100.0 * hist[..upto].iter().sum::<u64>() as f32 / cnt as f32
    }
    fn finish(self) -> NrDiagnostics {
        let mean = |s: f64, c: u64| if c > 0 { (s / c as f64) as f32 } else { 0.0 };
        let mut band_mean = [0f32; 7]; let mut band_noise = [0f32; 7];
        for b in 0..7 {
            band_mean[b] = mean(self.band_sum[b], self.band_cnt[b]);
            band_noise[b] = mean(self.band_noise_sum[b], self.band_noise_cnt[b]);
        }
        NrDiagnostics {
            total_bins: self.cnt_all,
            mean_gain_db: mean(self.sum_all, self.cnt_all),
            median_gain_db: Self::median(&self.hist_all, self.cnt_all),
            pct_at_least_3db: Self::pct_at_least(&self.hist_all, self.cnt_all, 3.0),
            pct_at_least_6db: Self::pct_at_least(&self.hist_all, self.cnt_all, 6.0),
            pct_at_least_10db: Self::pct_at_least(&self.hist_all, self.cnt_all, 10.0),
            pct_at_least_15db: Self::pct_at_least(&self.hist_all, self.cnt_all, 15.0),
            speech_bins: self.cnt_speech,
            speech_mean_gain_db: mean(self.sum_speech, self.cnt_speech),
            speech_median_gain_db: Self::median(&self.hist_speech, self.cnt_speech),
            speech_pct_at_least_6db: Self::pct_at_least(&self.hist_speech, self.cnt_speech, 6.0),
            speech_pct_at_least_10db: Self::pct_at_least(&self.hist_speech, self.cnt_speech, 10.0),
            noise_bins: self.cnt_noise,
            noise_mean_gain_db: mean(self.sum_noise, self.cnt_noise),
            noise_median_gain_db: Self::median(&self.hist_noise, self.cnt_noise),
            noise_pct_at_least_6db: Self::pct_at_least(&self.hist_noise, self.cnt_noise, 6.0),
            noise_pct_at_least_10db: Self::pct_at_least(&self.hist_noise, self.cnt_noise, 10.0),
            weighted_mean_gain_db: if self.wtot_all > 0.0 { (self.wsum_all / self.wtot_all) as f32 } else { 0.0 },
            speech_weighted_mean_gain_db: if self.wtot_speech > 0.0 { (self.wsum_speech / self.wtot_speech) as f32 } else { 0.0 },
            noise_weighted_mean_gain_db: if self.wtot_noise > 0.0 { (self.wsum_noise / self.wtot_noise) as f32 } else { 0.0 },
            band_mean_gain_db: band_mean,
            band_noise_mean_gain_db: band_noise,
            band_profile_power: self.band_profile_power,
        }
    }
}

fn band_of_freq(f: f32) -> usize {
    if f < 120.0 { 0 } else if f < 400.0 { 1 } else if f < 1000.0 { 2 } else if f < 3000.0 { 3 }
    else if f < 7000.0 { 4 } else if f < 12000.0 { 5 } else { 6 }
}

/// Wiener with diagnostics (identical gains to `noise_reduce_wiener`).
pub fn noise_reduce_wiener_diag(buf: &mut AudioBuffer, strength: f32, profile: Option<(usize, usize)>) -> NrDiagnostics {
    let mut c = DiagCollector::new();
    noise_reduce_mode(buf, strength, profile, NrMode::Wiener, Some(&mut c));
    c.finish()
}

/// Subtract with diagnostics (identical gains to `noise_reduce`).
pub fn noise_reduce_diag(buf: &mut AudioBuffer, strength: f32, profile: Option<(usize, usize)>) -> NrDiagnostics {
    let mut c = DiagCollector::new();
    noise_reduce_mode(buf, strength, profile, NrMode::Subtract, Some(&mut c));
    c.finish()
}

fn noise_reduce_mode(buf: &mut AudioBuffer, strength: f32, profile: Option<(usize, usize)>, mode: NrMode, diag: Option<&mut DiagCollector>) {
    let strength = strength.clamp(0.0, 1.0);
    if strength <= 0.0 || buf.channels.is_empty() || buf.channels[0].len() < WIN { return; }
    let win = hann(WIN);
    let bins = WIN / 2 + 1;
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(WIN);
    let ifft = planner.plan_fft_inverse(WIN);
    let mono: Vec<f32> = buf.channels.iter().fold(vec![0f32; buf.channels[0].len()], |mut a, c| {
        for (x, y) in a.iter_mut().zip(c) { *x += y / buf.channels.len() as f32; }
        a
    });
    let starts = frame_list(&mono);
    if starts.len() < 4 { return; }

    // Profile: average magnitude per bin over selected frames.
    let mut profile_mag = vec![0f32; bins];
    let mut fft_in = vec![Complex::new(0f32, 0f32); WIN];
    let selected: Vec<usize> = select_profile_frames(&mono, &starts, profile);
    if selected.is_empty() { return; }
    // Per-bin MEDIAN magnitude over selected frames: robust when some
    // "quiet" frames still contain breath/quiet speech (mean would learn them).
    let mut mags: Vec<Vec<f32>> = Vec::with_capacity(selected.len());
    for &k in &selected {
        windowed(&mono, starts[k], &win, &mut fft_in);
        fft.process(&mut fft_in);
        mags.push(fft_in[..bins].iter().map(|c| c.norm()).collect());
    }
    for b in 0..bins {
        let mut col: Vec<f32> = mags.iter().map(|m| m[b]).collect();
        col.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
        profile_mag[b] = col[col.len() / 2];
    }

    // Diagnostics-only frame classification (no effect on gains): median
    // RMS of profile-selected frames is the noise reference level.
    let frame_rms: Vec<f32> = starts.iter().map(|&s| {
        let e: f32 = mono[s..(s + WIN).min(mono.len())].iter().map(|v| v * v).sum();
        e.sqrt()
    }).collect();
    let mut sel_rms: Vec<f32> = selected.iter().map(|&k| frame_rms[k]).collect();
    sel_rms.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let ref_rms = if sel_rms.is_empty() { 0.0 } else { sel_rms[sel_rms.len() / 2] };
    let frame_speech: Vec<bool> = frame_rms.iter().map(|r| ref_rms > 0.0 && *r > 2.0 * ref_rms).collect();
    let frame_noise: Vec<bool> = frame_rms.iter().map(|r| ref_rms > 0.0 && *r < 1.25 * ref_rms).collect();
    let sr_diag = buf.sample_rate as f32;
    let band_of_bin: Vec<usize> = (0..bins).map(|b| band_of_freq(b as f32 * sr_diag / WIN as f32)).collect();
    let mut diag = diag;
    if let Some(d) = diag.as_deref_mut() {
        // Estimated noise power per band (mean of profile_mag^2 * 1.443).
        let mut sums = [0f64; 7]; let mut counts = [0u64; 7];
        for b in 0..bins {
            let band = band_of_bin[b];
            sums[band] += (profile_mag[b] * profile_mag[b] * 1.443) as f64;
            counts[band] += 1;
        }
        for band in 0..7 {
            d.band_profile_power[band] = if counts[band] > 0 { (sums[band] / counts[band] as f64) as f32 } else { 0.0 };
        }
    }

    // Second pass per channel: smoothed spectral gains, overlap-add.
    let floor = 1.0 - strength * 0.97; // residual floor gain (85% -> 0.176 ~= -15.1 dB)
    // Frequency-dependent aggressiveness: speech fundamentals/formants live
    // below ~1 kHz (scale 1.0, unchanged); hiss dominates above 6 kHz where
    // speech energy is sparse, so scale strength up to 2.2x there (log ramp).
    // Measured motivation: reference output has ~14 dB less 7-12 kHz energy
    // during loud speech than ours at uniform strength.
    let sr_f = buf.sample_rate as f32;
    let hf_scale: Vec<f32> = (0..bins).map(|b| {
        let f = b as f32 * sr_f / WIN as f32;
        if f <= 1000.0 { 1.0 }
        else if f >= 6000.0 { 2.2 }
        else { 1.0 + 1.2 * ((f / 1000.0).ln() / (6.0f32).ln()) }
    }).collect();
    for ch in buf.channels.iter_mut() {
        let mut out = vec![0f32; ch.len() + WIN];
        let mut norm = vec![0f32; ch.len() + WIN];
        let mut prev_gain = vec![1f32; bins];
        let mut prev_gamma = vec![0f32; bins];
        for (fi, &s) in starts.iter().enumerate() {
            windowed(ch, s, &win, &mut fft_in);
            fft.process(&mut fft_in);
            let mut gains = vec![1f32; bins];
            let mut gammas = vec![0f32; bins];
            for b in 0..bins {
                let mag = fft_in[b].norm();
                gains[b] = match mode {
                    NrMode::Subtract => {
                        // Power-domain subtraction: sqrt(max(mag^2-(aP)^2, (floor*mag)^2))/mag
                        if mag <= 1e-9 { floor } else {
                            let sub = 2.6 * strength * hf_scale[b] * profile_mag[b];
                            ((mag * mag - sub * sub).max((floor * mag) * (floor * mag))).sqrt() / mag
                        }
                    }
                    NrMode::Wiener => {
                        // Decision-directed a priori SNR (Ephraim-Malah style):
                        // xi = a*G_prev^2*gamma_prev + (1-a)*max(gamma-1,0), a=0.98
                        // noise power from median magnitude (Rayleigh: E[x^2]=1.443*median^2)
                        let noise_pow = profile_mag[b] * profile_mag[b] * 1.443 * (1.0 + 1.5 * strength * hf_scale[b]);
                        let gamma = (mag * mag) / (noise_pow + 1e-12);
                        gammas[b] = gamma;
                        let xi = 0.98 * prev_gain[b] * prev_gain[b] * prev_gamma[b] + 0.02 * (gamma - 1.0).max(0.0);
                        (xi / (1.0 + xi)).clamp(floor, 1.0)
                    }
                };
            }
            // frequency smoothing (3-bin) then temporal smoothing (Subtract only;
            // Wiener smoothing is inherent in the decision-directed recursion)
            let smooth: Vec<f32> = (0..bins).map(|b| {
                let a = gains[b.saturating_sub(1)]; let c = gains[(b + 1).min(bins - 1)];
                (a + gains[b] + c) / 3.0
            }).collect();
            match mode {
                NrMode::Subtract => { for b in 0..bins { gains[b] = prev_gain[b] * 0.25 + smooth[b] * 0.75; } }
                NrMode::Wiener => { gains = smooth; }
            }
            // Diagnostics: record the FINAL applied gains (post-smoothing).
            if let Some(d) = diag.as_deref_mut() {
                let sp = frame_speech[fi]; let nz = frame_noise[fi];
                for b in 0..bins { d.push(gains[b], sp, nz, band_of_bin[b], fft_in[b].norm_sqr()); }
            }
            prev_gain = gains.clone();
            prev_gamma = gammas;
            for b in 0..bins { fft_in[b] *= gains[b]; }
            ifft.process(&mut fft_in);
            let scale = 1.0 / WIN as f32;
            for i in 0..WIN {
                out[s + i] += fft_in[i].re * win[i] * scale;
                norm[s + i] += win[i] * win[i];
            }
        }
        for i in 0..ch.len() {
            if norm[i] > 1e-6 { ch[i] = out[i] / norm[i]; }
        }
    }
}

/// Frame selection for the noise profile: explicit range, or the quietest
/// 20% of frames (by window RMS). Shared by reduction and profile display
/// so the displayed spectrum is the spectrum actually used.
fn select_profile_frames(mono: &[f32], starts: &[usize], profile: Option<(usize, usize)>) -> Vec<usize> {
    match profile {
        Some((a, b)) => starts.iter().enumerate().filter(|(k, _)| *k >= a && *k < b).map(|(k, _)| k).collect(),
        None => {
            let mut rms: Vec<(f32, usize)> = starts.iter().enumerate().map(|(k, &s)| {
                let e: f32 = mono[s..(s + WIN).min(mono.len())].iter().map(|v| v * v).sum();
                (e.sqrt(), k)
            }).collect();
            rms.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            let take = (rms.len() / 5).max(1);
            rms[..take].iter().map(|r| r.1).collect()
        }
    }
}

/// Median-magnitude noise profile spectrum (dB, log-resampled to `out_bins`),
/// computed independently from the audio — the same estimator the reducer uses.
pub fn profile_spectrum_db(buf: &AudioBuffer, profile: Option<(usize, usize)>, out_bins: usize) -> Vec<f32> {
    if buf.channels.is_empty() || buf.channels[0].len() < WIN || out_bins == 0 { return Vec::new(); }
    let mono: Vec<f32> = buf.channels.iter().fold(vec![0f32; buf.channels[0].len()], |mut a, c| {
        for (x, y) in a.iter_mut().zip(c) { *x += y / buf.channels.len() as f32; }
        a
    });
    let starts = frame_list(&mono);
    let selected = select_profile_frames(&mono, &starts, profile);
    if selected.is_empty() { return Vec::new(); }
    let win = hann(WIN);
    let bins = WIN / 2 + 1;
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(WIN);
    let mut fft_in = vec![Complex::new(0f32, 0f32); WIN];
    let mut mags: Vec<Vec<f32>> = Vec::with_capacity(selected.len());
    for &k in &selected {
        windowed(&mono, starts[k], &win, &mut fft_in);
        fft.process(&mut fft_in);
        mags.push(fft_in[..bins].iter().map(|c| c.norm()).collect());
    }
    let mut prof = vec![0f32; bins];
    for b in 0..bins {
        let mut col: Vec<f32> = mags.iter().map(|m| m[b]).collect();
        col.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
        prof[b] = col[col.len() / 2];
    }
    let scale = 2.0 / (WIN as f32 * 0.5);
    (0..out_bins).map(|i| {
        let f = if out_bins == 1 { 0.0 } else { (i as f32 / (out_bins - 1) as f32).powf(2.2) };
        let idx = ((f * (bins - 1) as f32) as usize).min(bins - 1);
        soundcraft_dsp::gain_to_db(prof[idx] * scale)
    }).collect()
}

/// Declick: detect short transients via second-derivative outliers against a
/// robust MAD threshold, repair by linear interpolation. Returns region count.
pub fn declick(buf: &mut AudioBuffer, sensitivity: f32, large: bool) -> usize {
    declick_with_locations(buf, sensitivity, large).len()
}

/// As `declick`, additionally returning repair locations (frame of each
/// region start, channel 0) for diagnostics display.
pub fn declick_with_locations(buf: &mut AudioBuffer, sensitivity: f32, large: bool) -> Vec<usize> {
    let sens = sensitivity.clamp(0.0, 1.0);
    let mut locations: Vec<usize> = Vec::new();
    for (ci, ch) in buf.channels.iter_mut().enumerate() {
        if ch.len() < 16 { continue; }
        let mut d2: Vec<f32> = vec![0.0; ch.len()];
        for i in 1..ch.len() - 1 { d2[i] = ch[i] - 0.5 * (ch[i - 1] + ch[i + 1]); }
        let mut abs: Vec<f32> = d2.iter().map(|v| v.abs()).collect();
        abs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mad = abs[abs.len() / 2].max(1e-9);
        let thresh = mad * (44.0 - sens * 28.0);
        let half = if large { 24usize } else { 4usize };
        // Local RMS in 256-sample blocks: a click must also dwarf its neighbourhood,
        // which rejects ordinary speech/noise curvature.
        let block_rms: Vec<f32> = ch.chunks(256).map(|b| (b.iter().map(|v| v * v).sum::<f32>() / b.len() as f32).sqrt()).collect();
        let mut flagged = vec![false; ch.len()];
        for i in 1..ch.len() - 1 {
            let local = block_rms[(i / 256).min(block_rms.len() - 1)];
            if d2[i].abs() > thresh && ch[i].abs() > 3.0 * local { flagged[i] = true; }
        }
        let mut i = 0usize;
        while i < ch.len() {
            if !flagged[i] { i += 1; continue; }
            let a = i.saturating_sub(half);
            let mut b = i;
            while b + 1 < ch.len() && (flagged[b + 1] || b + 1 - i <= half) && b + 1 < i + half * 8 { b += 1; }
            let lo_v = ch[a]; let hi_v = *ch.get(b + 1).unwrap_or(&ch[b]);
            let span = (b - a + 2).max(2) as f32;
            for j in a..=b { ch[j] = lo_v + (hi_v - lo_v) * ((j - a + 1) as f32 / span); }
            if ci == 0 { locations.push(a); }
            i = b + 2;
        }
    }
    locations
}

/// Pause gate: RMS-based downward expander. Per 10 ms block, target gain
/// reduction = clamp((threshold − blockRMS_dB) × expansion, 0, range);
/// smoothed in the dB domain (open 5 ms / close 80 ms one-pole) and linearly
/// interpolated per sample. Linked across channels (max block RMS).
pub fn pause_gate(buf: &mut AudioBuffer, threshold_db: f32, expansion: f32, range_db: f32) {
    let sr = buf.sample_rate as usize;
    if sr == 0 || buf.channels.is_empty() { return; }
    let block = (sr / 100).max(64); // 10 ms
    let frames = buf.channels[0].len();
    let nblocks = frames.div_ceil(block);
    if nblocks == 0 { return; }
    let mut gr = vec![0f32; nblocks];
    for (bi, g) in gr.iter_mut().enumerate() {
        let a = bi * block; let b = ((bi + 1) * block).min(frames);
        let mut e = 0f64; let mut n = 0u64;
        for c in &buf.channels { for &v in &c[a..b] { e += (v as f64) * (v as f64); n += 1; } }
        let rms_db = if n > 0 { 10.0 * (e / n as f64).log10() } else { -144.0 };
        *g = ((threshold_db as f64 - rms_db) * expansion as f64).clamp(0.0, range_db as f64) as f32;
    }
    // Smooth: opening (GR decreasing) fast 5 ms, closing (GR increasing) 80 ms.
    let open_c = (-1.0f32 / (0.005 * sr as f32)).exp();
    let close_c = (-1.0f32 / (0.080 * sr as f32)).exp();
    let mut sm = vec![0f32; nblocks];
    let mut cur = gr[0];
    for i in 0..nblocks {
        let c = if gr[i] < cur { open_c.powf(block as f32) } else { close_c.powf(block as f32) };
        cur = gr[i] + (cur - gr[i]) * c;
        sm[i] = cur;
    }
    // Second smoothing pass backwards for pre-ramp before onsets.
    let mut cur = sm[nblocks - 1];
    for i in (0..nblocks).rev() {
        let c = if sm[i] < cur { open_c.powf(block as f32) } else { close_c.powf(block as f32) };
        cur = sm[i] + (cur - sm[i]) * c;
        sm[i] = cur;
    }
    for ch in buf.channels.iter_mut() {
        for i in 0..frames {
            let bi = (i / block).min(nblocks - 1);
            let frac = (i % block) as f32 / block as f32;
            let next = sm.get(bi + 1).copied().unwrap_or(sm[bi]);
            let g = sm[bi] + (next - sm[bi]) * frac;
            ch[i] *= 10f32.powf(-g / 20.0);
        }
    }
}

/// Hum removal: notch cascade at fundamental + harmonics (50 or 60 Hz).
/// Q=30 (original baseline; see `hum_notch_q` for the Phase-2D parameter).
pub fn hum_notch(buf: &mut AudioBuffer, hz: f32, harmonics: u32) {
    hum_notch_q(buf, hz, harmonics, 30.0);
}

/// Hum removal with explicit Q (Phase 2D candidate evaluation).
/// RBJ notch: pole radius → ringing decay τ ≈ Q/(π·f0) seconds, so at
/// 50 Hz Q=30 rings for ~0.19 s time-constant (~1 s visible tail) while
/// the exact-centre stopband zero is Q-independent. Lower Q widens the
/// stopband (better tolerance to hum frequency drift, more speech-band
/// intrusion near harmonics) and shortens the tail proportionally.
pub fn hum_notch_q(buf: &mut AudioBuffer, hz: f32, harmonics: u32, q: f32) {
    let sr = buf.sample_rate as f32;
    for h in 1..=harmonics {
        let f = hz * h as f32;
        if f >= sr / 2.0 { break; }
        let coeffs = Coeffs::design(FilterType::Notch, f, q, 0.0, sr);
        for ch in buf.channels.iter_mut() {
            let mut bq = Biquad::new(coeffs);
            bq.process_block(ch);
        }
    }
}

/// Manual clean: fill regions [(start_frame, end_frame)] with room tone
/// looped from the explicit `tone` source range, 5 ms edge fades.
/// Callers must supply a user-selected noise-only range; there is
/// deliberately no default-from-start behaviour.
pub fn fill_regions_with_tone(buf: &mut AudioBuffer, regions: &[(usize, usize)], tone_range: (usize, usize)) {
    let sr = buf.sample_rate as usize;
    let fade = (sr / 200).max(1);
    for ch in buf.channels.iter_mut() {
        let a_tone = tone_range.0.min(ch.len());
        let b_tone = tone_range.1.min(ch.len()).max(a_tone);
        if b_tone <= a_tone { return; }
        let tone: Vec<f32> = ch[a_tone..b_tone].to_vec();
        let tone_len = tone.len();
        for &(a, b) in regions {
            let a = a.min(ch.len()); let b = b.min(ch.len()).max(a);
            for i in a..b {
                let v = tone[(i - a) % tone_len];
                let fin = ((i - a) as f32 / fade as f32).min(1.0);
                let fout = (((b - i) as f32) / fade as f32).min(1.0);
                let g = fin.min(fout);
                ch[i] = ch[i] * (1.0 - g) + v * g;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone_buf(sr: u32, secs: f32, f: impl Fn(f32) -> f32) -> AudioBuffer {
        let n = (sr as f32 * secs) as usize;
        let ch: Vec<f32> = (0..n).map(|i| f(i as f32 / sr as f32)).collect();
        AudioBuffer { sample_rate: sr, channels: vec![ch] }
    }

    #[test]
    fn declick_detects_planted_clicks_and_scales_with_sensitivity() {
        // Clean sine + 5 planted impulses. Higher sensitivity must never
        // detect fewer clicks than lower sensitivity on this fixture.
        let make = || {
            let mut b = tone_buf(48_000, 1.0, |t| 0.3 * (2.0 * std::f32::consts::PI * 200.0 * t).sin());
            for k in 0..5 { b.channels[0][9_600 + k * 9_000] = 0.95; }
            b
        };
        let lo = declick(&mut make(), 0.0, true);
        let mid = declick(&mut make(), 0.5, true);
        let hi = declick(&mut make(), 1.0, true);
        assert!(hi >= 5, "expected >=5 detections at sens=1.0, got {hi}");
        assert!(hi >= mid && mid >= lo, "non-monotonic: lo={lo} mid={mid} hi={hi}");
        // No false-positive storm on clean speech-like tone.
        let mut clean = tone_buf(48_000, 1.0, |t| 0.3 * (2.0 * std::f32::consts::PI * 200.0 * t).sin());
        let fp = declick(&mut clean, 0.5, true);
        assert!(fp <= 2, "clean-tone false positives: {fp}");
    }

    #[test]
    fn hum_notch_removes_50hz_across_sample_rates() {
        for sr in [44_100u32, 48_000, 96_000] {
            let mut b = tone_buf(sr, 0.5, |t| 0.5 * (2.0 * std::f32::consts::PI * 50.0 * t).sin() + 0.3 * (2.0 * std::f32::consts::PI * 200.0 * t).sin());
            let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
            let orig = rms(&b.channels[0].clone());
            hum_notch(&mut b, 50.0, 5);
            let after = rms(&b.channels[0]);
            // 50 Hz component gone: remaining ~0.3/sqrt(2)=0.212 vs orig sqrt((.25+.09)/2)=0.412
            assert!(after < orig * 0.65, "sr={sr}: rms {orig} -> {after}");
        }
    }

    #[test]
    fn hum_ring_probe() {
        // Phase-2D characterization probe: prints tail/hum/speech metrics
        // per Q (data in docs/PHASE2D_HUM_RINGING_REPORT.md). Assertions
        // for the adopted candidate (Q=15, before NR) are in the tests
        // immediately following this probe.
        let sr = 48_000u32;
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt();
        let db = |x: f32| 20.0 * x.max(1e-12).log10();
        // Loud harmonic stack (100 Hz f0, energy at notch freqs) 1 s -> silence 1 s
        let loud_then_silence = |transient: bool| -> Vec<f32> {
            let n = sr as usize * 2;
            (0..n).map(|i| {
                let t = i as f32 / sr as f32;
                if transient {
                    let env = if t < 0.02 { 1.0 } else { 0.0 };
                    let mut r = (i as u64).wrapping_mul(2654435761) % 1000;
                    r = r.wrapping_mul(1103515245).wrapping_add(12345);
                    env * 0.9 * (((r >> 8) as f32 / 524288.0) - 1.0)
                } else if t < 1.0 {
                    0.5 * (2.0 * std::f32::consts::PI * 100.0 * t).sin()
                        + 0.25 * (2.0 * std::f32::consts::PI * 200.0 * t).sin()
                        + 0.15 * (2.0 * std::f32::consts::PI * 300.0 * t).sin()
                } else { 0.0 }
            }).collect()
        };
        let hum_only = |hz: f32| -> Vec<f32> {
            let n = sr as usize * 2;
            (0..n).map(|i| {
                let t = i as f32 / sr as f32;
                (1..=5).map(|h| 0.2 / h as f32 * (2.0 * std::f32::consts::PI * hz * h as f32 * t).sin()).sum::<f32>()
            }).collect()
        };
        let clean_speech = |f0: f32| -> Vec<f32> {
            let n = sr as usize * 2;
            (0..n).map(|i| {
                let t = i as f32 / sr as f32;
                0.3 * (2.0 * std::f32::consts::PI * f0 * t).sin()
                    + 0.18 * (2.0 * std::f32::consts::PI * f0 * 2.7 * t).sin()
                    + 0.10 * (2.0 * std::f32::consts::PI * f0 * 6.1 * t).sin()
            }).collect()
        };
        for q in [30.0f32, 15.0, 8.0, 5.0, 3.0] {
            for transient in [false, true] {
                let src = loud_then_silence(transient);
                let mut b = AudioBuffer { sample_rate: sr, channels: vec![src.clone()] };
                hum_notch_q(&mut b, 50.0, 5, q);
                let ch = &b.channels[0];
                let s = sr as usize;
                let pre = rms(&ch[s/2..s]);
                let t1 = rms(&ch[s..s + s/10]);
                let t2 = rms(&ch[s + s/10..s + s*3/10]);
                let t3 = rms(&ch[s + s*3/10..s + s*6/10]);
                let t4 = rms(&ch[s + s*6/10..s + s]);
                eprintln!("Q={q} transient={transient} pre={:.1}dB tail0-100ms={:.1} 100-300={:.1} 300-600={:.1} 600-1000={:.1} (rel pre {:.1}/{:.1}/{:.1}/{:.1})",
                    db(pre), db(t1), db(t2), db(t3), db(t4), db(t1/pre), db(t2/pre), db(t3/pre), db(t4/pre));
            }
            // hum attenuation (steady, second half) 50 & 60
            for hz in [50.0f32, 60.0] {
                let src = hum_only(hz);
                let mut b = AudioBuffer { sample_rate: sr, channels: vec![src.clone()] };
                hum_notch_q(&mut b, hz, 5, q);
                let before = rms(&src[sr as usize..]);
                let after = rms(&b.channels[0][sr as usize..]);
                eprintln!("Q={q} hum{hz} attenuation={:.1} dB", db(before/after));
            }
            // speech preservation: error vs clean input (f0=120 and 85)
            for f0 in [120.0f32, 85.0] {
                let src = clean_speech(f0);
                let mut b = AudioBuffer { sample_rate: sr, channels: vec![src.clone()] };
                hum_notch_q(&mut b, 50.0, 5, q);
                let mid = sr as usize / 2;
                let err: Vec<f32> = b.channels[0][mid..].iter().zip(&src[mid..]).map(|(a, c)| a - c).collect();
                eprintln!("Q={q} speech f0={f0} errRel={:.1} dB outRmsRatio={:.2} dB",
                    db(rms(&err)/rms(&src[mid..])), db(rms(&b.channels[0][mid..])/rms(&src[mid..])));
            }
        }
    }

    // ---- Phase 2D regression tests for the adopted hum candidate:
    // Q=15 notches applied BEFORE NR+gate (server ordering; candidate C).
    fn hum_rms(x: &[f32]) -> f32 { (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt() }
    fn hum_db(x: f32) -> f32 { 20.0 * x.max(1e-12).log10() }

    #[test]
    fn hum_candidate_attenuates_50_60_harmonics_all_sample_rates() {
        for sr in [44_100u32, 48_000, 96_000] {
            for hz in [50.0f32, 60.0] {
                let n = (sr * 2) as usize;
                let src: Vec<f32> = (0..n).map(|i| {
                    let t = i as f32 / sr as f32;
                    (1..=5).map(|h| 0.2 / h as f32 * (2.0 * std::f32::consts::PI * hz * h as f32 * t).sin()).sum::<f32>()
                }).collect();
                let mut b = AudioBuffer { sample_rate: sr, channels: vec![src.clone()] };
                hum_notch_q(&mut b, hz, 5, 15.0);
                let half = n / 2;
                let att = hum_db(hum_rms(&src[half..]) / hum_rms(&b.channels[0][half..]));
                assert!(att >= 25.0, "sr={sr} hz={hz}: hum attenuation {att:.1} dB < 25");
                assert!(b.channels[0].iter().all(|v| v.is_finite()));
            }
        }
    }

    #[test]
    fn hum_candidate_tail_decays_after_loud_speech_and_transient() {
        let sr = 48_000u32;
        let s = sr as usize;
        // Loud harmonic stack 1 s -> digital silence 1 s.
        let loud: Vec<f32> = (0..2 * s).map(|i| {
            let t = i as f32 / sr as f32;
            if t < 1.0 {
                0.5 * (2.0 * std::f32::consts::PI * 100.0 * t).sin()
                    + 0.25 * (2.0 * std::f32::consts::PI * 200.0 * t).sin()
                    + 0.15 * (2.0 * std::f32::consts::PI * 300.0 * t).sin()
            } else { 0.0 }
        }).collect();
        let mut b = AudioBuffer { sample_rate: sr, channels: vec![loud.clone()] };
        hum_notch_q(&mut b, 50.0, 5, 15.0);
        let ch = &b.channels[0];
        let t100_300 = hum_rms(&ch[s + s / 10..s + s * 3 / 10]);
        let t300_600 = hum_rms(&ch[s + s * 3 / 10..s + s * 6 / 10]);
        eprintln!("Q15 loud->silence tail 100-300ms={:.1}dBFS 300-600={:.1}", hum_db(t100_300), hum_db(t300_600));
        assert!(hum_db(t100_300) <= -30.0, "tail 100-300ms too high: {:.1} dBFS (Q30 baseline was -24.4)", hum_db(t100_300));
        assert!(hum_db(t300_600) <= -55.0, "tail 300-600ms too high: {:.1} dBFS (Q30 was -44.2)", hum_db(t300_600));
        // No discontinuities in the tail: sample-to-sample steps stay tiny
        // (input tail is exact digital silence).
        let max_delta = ch[s + s * 3 / 10..].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0f32, f32::max);
        assert!(max_delta < 0.002, "tail discontinuity: max delta {max_delta}");
        assert!(ch[s..].iter().all(|v| v.is_finite()));

        // NOTE (Phase 2D finding): a hum->Wiener->gate chain does NOT clean
        // this fixture's tonal ringing — the ringing tones sit ~20 dB above
        // the hiss profile in their bins, so Wiener passes them (gain ~1,
        // same ceiling as speech-masked noise), and the gate's 80 ms
        // closing lag leaves the early tail energy. The adopted ordering's
        // benefit is therefore evidenced at server level on real material
        // (tests/audit/phase2d_measure.py: hum+rnnoise+gate and
        // hum+wiener+gate quiet windows vs the old after-NR hum
        // placement), not by this synthetic fixture. See report §6.

        // Loud transient (20 ms noise burst at 0.9 s) -> silence.
        let mut r: u64 = 4242;
        let mut next = move || { r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((r >> 40) as f32 / (1u64 << 23) as f32) - 1.0 };
        let burst: Vec<f32> = (0..2 * s).map(|i| {
            let t = i as f32 / sr as f32;
            if (0.9..0.92).contains(&t) { 0.9 * next() } else { 0.0 }
        }).collect();
        let mut tb = AudioBuffer { sample_rate: sr, channels: vec![burst] };
        hum_notch_q(&mut tb, 50.0, 5, 15.0);
        let tt = hum_rms(&tb.channels[0][s + s / 5..s + s / 2]); // 0.28-0.58 s after burst end
        eprintln!("Q15 transient tail (280-580ms post)={:.1}dBFS", hum_db(tt));
        assert!(hum_db(tt) <= -60.0, "transient tail too high: {:.1} dBFS", hum_db(tt));
    }

    #[test]
    fn hum_candidate_preserves_speech_stereo_and_adds_no_dc() {
        let sr = 48_000u32;
        for f0 in [85.0f32, 120.0] {
            let n = (sr * 2) as usize;
            let src: Vec<f32> = (0..n).map(|i| {
                let t = i as f32 / sr as f32;
                0.3 * (2.0 * std::f32::consts::PI * f0 * t).sin()
                    + 0.18 * (2.0 * std::f32::consts::PI * f0 * 2.7 * t).sin()
                    + 0.10 * (2.0 * std::f32::consts::PI * f0 * 6.1 * t).sin()
            }).collect();
            // Identical stereo must remain identical (no channel imbalance),
            // and each channel sees the same cascaded state reset.
            let mut b = AudioBuffer { sample_rate: sr, channels: vec![src.clone(), src.clone()] };
            hum_notch_q(&mut b, 50.0, 5, 15.0);
            assert_eq!(b.channels[0], b.channels[1], "stereo channels diverged");
            let mid = n / 2;
            let level = hum_db(hum_rms(&b.channels[0][mid..]) / hum_rms(&src[mid..]));
            let err: Vec<f32> = b.channels[0][mid..].iter().zip(&src[mid..]).map(|(a, c)| a - c).collect();
            let err_rel = hum_db(hum_rms(&err) / hum_rms(&src[mid..]));
            eprintln!("Q15 speech f0={f0} level={level:.2}dB errRel={err_rel:.1}dB");
            assert!(level > -1.5 && level < 0.5, "f0={f0} level change {level:.2} dB");
            assert!(err_rel <= -10.0, "f0={f0} speech waveform error {err_rel:.1} dB (Q30 was -19.3/-23.3)");
            let dc = b.channels[0].iter().sum::<f32>() / n as f32;
            assert!(dc.abs() < 1e-3, "DC offset introduced: {dc}");
        }
        // Continuous background noise: hum stage must neither explode nor
        // pump it (notches remove only narrow LF slices).
        let mut rng: u64 = 7;
        let mut next = move || { rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((rng >> 40) as f32 / (1u64 << 23) as f32) - 1.0 };
        let noise: Vec<f32> = (0..96_000).map(|_| next() * 0.02).collect();
        let mut b = AudioBuffer { sample_rate: sr, channels: vec![noise.clone()] };
        hum_notch_q(&mut b, 50.0, 5, 15.0);
        let ratio = hum_rms(&b.channels[0][4800..]) / hum_rms(&noise[4800..]);
        assert!(b.channels[0].iter().all(|v| v.is_finite()));
        assert!(ratio > 0.7 && ratio < 1.05, "noise level changed implausibly: ratio {ratio}");
        let dc = b.channels[0].iter().sum::<f32>() / b.channels[0].len() as f32;
        assert!(dc.abs() < 1e-4, "noise DC offset: {dc}");
    }

    #[test]
    fn noise_reduce_preserves_stereo_identity_and_reduces_hiss() {
        let mut rng: u64 = 42;
        let mut next = move || { rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((rng >> 40) as f32 / (1u64 << 23) as f32) - 1.0 };
        let sr = 48_000u32;
        let n = sr as usize * 2;
        let mut ch0 = vec![0f32; n];
        for i in 0..n {
            let t = i as f32 / sr as f32;
            let env = if t > 0.5 { 1.0 } else { 0.0 };
            ch0[i] = 0.3 * (2.0 * std::f32::consts::PI * 180.0 * t).sin() * env + next() * 0.05;
        }
        let mut buf = AudioBuffer { sample_rate: sr, channels: vec![ch0.clone(), ch0.clone()] };
        noise_reduce(&mut buf, 0.85, None);
        // identical channels must remain identical (shared gain)
        assert_eq!(buf.channels[0], buf.channels[1]);
        // hiss-only first 0.4 s quieter after processing
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        let end = (sr as f32 * 0.4) as usize;
        let after = rms(&buf.channels[0][..end]);
        let orig = rms(&ch0[..end]);
        assert!(after < orig * 0.8, "hiss rms {orig} -> {after}");
    }

    #[test]
    fn wiener_reduces_hiss_and_preserves_stereo_identity() {
        let mut rng: u64 = 7;
        let mut next = move || { rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((rng >> 40) as f32 / (1u64 << 23) as f32) - 1.0 };
        let sr = 48_000u32;
        let n = sr as usize * 2;
        let mut ch0 = vec![0f32; n];
        for i in 0..n {
            let t = i as f32 / sr as f32;
            let env = if t > 0.5 { 1.0 } else { 0.0 };
            ch0[i] = 0.3 * (2.0 * std::f32::consts::PI * 180.0 * t).sin() * env + next() * 0.05;
        }
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        let end = (sr as f32 * 0.4) as usize;
        let orig = rms(&ch0[..end]);
        let mut buf = AudioBuffer { sample_rate: sr, channels: vec![ch0.clone(), ch0] };
        noise_reduce_wiener(&mut buf, 0.85, None);
        assert_eq!(buf.channels[0], buf.channels[1]);
        assert!(rms(&buf.channels[0][..end]) < orig * 0.85, "wiener hiss rms {orig} -> {}", rms(&buf.channels[0][..end]));
    }

    #[test]
    fn wiener_diag_matches_plain_output_and_classifies() {
        let mut rng: u64 = 99;
        let mut next = move || { rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((rng >> 40) as f32 / (1u64 << 23) as f32) - 1.0 };
        let sr = 48_000u32;
        let n = sr as usize * 2;
        let mut ch0 = vec![0f32; n];
        for i in 0..n {
            let t = i as f32 / sr as f32;
            let env = if t > 0.5 { 1.0 } else { 0.0 };
            ch0[i] = 0.3 * (2.0 * std::f32::consts::PI * 180.0 * t).sin() * env + next() * 0.05;
        }
        let mut plain = AudioBuffer { sample_rate: sr, channels: vec![ch0.clone()] };
        noise_reduce_wiener(&mut plain, 0.85, None);
        let mut diagbuf = AudioBuffer { sample_rate: sr, channels: vec![ch0] };
        let d = noise_reduce_wiener_diag(&mut diagbuf, 0.85, None);
        assert_eq!(plain.channels[0], diagbuf.channels[0], "diagnostics must not change output samples");
        assert!(d.total_bins > 0 && d.speech_bins > 0 && d.noise_bins > 0, "diag counts: {d:?}");
        // Unweighted bin means are both ~floor (most bins are empty even
        // during speech); the ENERGY-weighted means must separate clearly.
        assert!(d.speech_weighted_mean_gain_db > d.noise_weighted_mean_gain_db + 2.0,
            "weighted: noise {} speech {} (unweighted noise {} speech {})",
            d.noise_weighted_mean_gain_db, d.speech_weighted_mean_gain_db,
            d.noise_mean_gain_db, d.speech_mean_gain_db);
        assert!(d.pct_at_least_3db >= d.pct_at_least_6db && d.pct_at_least_6db >= d.pct_at_least_10db
                && d.pct_at_least_10db >= d.pct_at_least_15db, "pct monotonicity: {d:?}");
        assert!(d.band_profile_power.iter().all(|v| *v >= 0.0));
    }

    #[test]
    fn declick_locations_and_profile_spectrum_are_reported() {
        let mut b = tone_buf(48_000, 1.0, |t| 0.3 * (2.0 * std::f32::consts::PI * 200.0 * t).sin());
        for k in 0..3 { b.channels[0][9_600 + k * 9_000] = 0.95; }
        let locs = declick_with_locations(&mut b, 1.0, true);
        assert!(locs.len() >= 3, "locations: {locs:?}");
        let spec = profile_spectrum_db(&b, None, 64);
        assert_eq!(spec.len(), 64);
        assert!(spec.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn pause_gate_suppresses_quiet_preserves_loud() {
        let mut b = tone_buf(48_000, 2.0, |t| {
            let amp = if t < 1.0 { 0.5 } else { 0.002 };
            amp * (2.0 * std::f32::consts::PI * 200.0 * t).sin()
        });
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        let loud0 = rms(&b.channels[0][..44_000]);
        let quiet0 = rms(&b.channels[0][62_000..92_000]);
        pause_gate(&mut b, -30.0, 3.0, 42.0);
        let loud1 = rms(&b.channels[0][..44_000]);
        let quiet1 = rms(&b.channels[0][62_000..92_000]);
        assert!(loud1 > loud0 * 0.85, "loud {loud0} -> {loud1}");
        assert!(quiet1 < quiet0 * 0.2, "quiet {quiet0} -> {quiet1}");
    }

    #[test]
    fn fill_uses_explicit_tone_range_not_start() {
        let mut b = tone_buf(48_000, 1.0, |t| if t < 0.25 { 1.0 } else if t < 0.5 { 0.1 } else { 0.9 });
        // tone = quiet 0.1 segment [0.25s,0.5s); region in loud 0.9 area
        let sr = 48_000usize;
        fill_regions_with_tone(&mut b, &[(sr / 2, sr / 2 + 1000)], (sr / 4, sr / 2));
        let mid = b.channels[0][sr / 2 + 500];
        assert!(mid < 0.4, "filled sample should be near tone 0.1, got {mid}");
    }
}
