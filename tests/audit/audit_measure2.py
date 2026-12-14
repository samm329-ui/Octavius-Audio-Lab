import json, math, struct
import numpy as np

def read_wav(path):
    data = open(path, "rb").read()
    pos = 12; fmt = None; raw = None
    while pos + 8 <= len(data):
        cid = data[pos:pos+4]; size = struct.unpack("<I", data[pos+4:pos+8])[0]
        body = data[pos+8:pos+8+size]
        if cid == b"fmt ": fmt = struct.unpack("<HHIIHH", body[:16])
        elif cid == b"data": raw = body
        pos += 8 + size + (size & 1)
    audio_fmt, ch, sr, _br, _ba, bits = fmt
    if audio_fmt == 65534: audio_fmt = 3
    if audio_fmt == 3 and bits == 32: vals = np.frombuffer(raw, dtype="<f4").astype(np.float64)
    elif bits == 16: vals = np.frombuffer(raw, dtype="<i2").astype(np.float64)/32768.0
    else: raise ValueError((audio_fmt, bits))
    return sr, vals.reshape(-1, ch)

def db(x): return 20*math.log10(max(float(x), 1e-12))
def rms(x): return float(np.sqrt((np.asarray(x)**2).mean()))
BANDS = {"20-120":(20,120),"120-400":(120,400),"400-1k":(400,1000),"1k-3k":(1000,3000),"3k-7k":(3000,7000),"7k-12k":(7000,12000),"12k+":(12000,24000)}
def band_shares(mono, sr, a=None, b=None):
    seg = mono[a:b] if a is not None else mono
    n = len(seg)//2048*2048
    x = seg[:n].reshape(-1,2048) * np.hanning(2048)
    mag = (np.abs(np.fft.rfft(x, axis=1)).mean(axis=0))**2
    fr = np.fft.rfftfreq(2048, 1/sr); tot = mag.sum()
    return {k: round(10*math.log10(max(mag[(fr>=lo)&(fr<hi)].sum()/tot,1e-12)),1) for k,(lo,hi) in BANDS.items()}
def band_power_mean(mono, sr, a, b):
    """Mean per-bin |STFT|^2 (Hann 2048, hop 512, mono) in window [a,b) sampled - same scale as reducer profile."""
    seg = mono[int(a*sr):int(b*sr)]
    win = np.hanning(2048)
    powers = []
    for s in range(0, max(1, len(seg)-2048), 512):
        fr = seg[s:s+2048]
        if len(fr) < 2048: break
        X = np.fft.rfft(fr*win)
        powers.append((np.abs(X)**2)[:1025])
    P = np.mean(powers, axis=0)
    frq = np.fft.rfftfreq(2048, 1/sr)
    return [float(P[(frq>=lo)&(frq<hi)].mean()) for lo,hi in BANDS.values()]

base = r"D:\Octavius Audio Lab\apps\rnnoise-eval\out-real-fixed2"
metrics = json.load(open(base+"/metrics.json"))
sr, orig = read_wav(base+"/orig.wav")
om = orig.mean(axis=1)
n = int(0.5*sr)
owr = [db(rms(om[s:s+n])) for s in range(0, len(om)-n+1, n)]
print(f"REAL isolated outputs (strength 0.85, no gate/EQ/comp/loudness): sr={sr} frames={len(om)}")
for name in ["orig.wav","wiener.wav","subtract.wav","rnnoise.wav"]:
    _, x = read_wav(base+"/"+name); mono = x.mean(axis=1)
    wr = [db(rms(mono[s:s+n])) for s in range(0, len(mono)-n+1, n)]
    sp = [w for w,o in zip(wr,owr) if o > -20]
    p90 = sorted(sp)[int(len(sp)*0.9)]
    dif = mono-om
    print(f"{name:14s} overall={db(rms(mono)):6.1f} peak={db(np.abs(mono).max()):5.1f} speechP90={p90:6.1f} "
          f"quiet21s={wr[42]:6.1f} diffRMS={db(rms(dif)):6.1f} loudBands={band_shares(mono,sr,20*sr,21*sr) if False else band_shares(mono[40*n:41*n],sr)}")
print("\ntimings ms:", {k: metrics[k] for k in ["wienerMs","subtractMs","rnnoiseMs"]})
for alg in ["wienerDiag","subtractDiag"]:
    print(f"\n{alg}:", json.dumps(metrics[alg], indent=1))

# Profile vs actual: known quiet window 21.0-21.5s in original (noise-only, from prior analysis)
actual = band_power_mean(om, sr, 21.0, 21.5)
prof = metrics["wienerDiag"]["bandProfilePower"]
print("\nProfile (wiener) vs actual noise @21.0-21.5s, per-band mean power dB (STFT scale), err=profile-actual:")
for (k,(lo,hi)), a, p in zip(BANDS.items(), actual, prof):
    print(f"  {k:7s} actual={10*math.log10(max(a,1e-20)):7.1f} profile={10*math.log10(max(p,1e-20)):7.1f} err={10*math.log10(max(p,1e-20)/max(a,1e-20)):+6.1f} dB")
# speech vs noise weighted already in diag; residual speech leakage: residual RMS in loud window vs orig loud RMS
li = slice(40*n, 41*n)
for name in ["wiener_residual.wav","subtract_residual.wav","rnnoise_residual.wav"]:
    _, x = read_wav(base+"/"+name); mono = x.mean(axis=1)
    print(f"{name}: residual loudwin={db(rms(mono[li])):.1f} dBFS (speech leakage proxy), quiet21s={db(rms(mono[42*n:43*n])):.1f}")
