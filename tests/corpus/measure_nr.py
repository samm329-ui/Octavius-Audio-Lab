#!/usr/bin/env python3
"""Phase 2 noise-reduction corpus: matched clean/noisy pairs (synthetic proxies),
measures baseline spectral subtraction vs Wiener candidate vs manual profile.
Metrics are computed on the EXPORTED server output decoded back from WAV bytes.
Synthetic speech proxy = harmonic bursts with syllable gating (labelled as such;
real recordings must replace these cases before any default-algorithm decision).
"""
import base64, io, json, math, random, struct, urllib.request, wave

SR = 48000
DUR = 6.0
N = int(SR * DUR)
SPEECH = [(0.5, 1.6), (2.2, 3.4), (4.0, 5.2)]
GAPS = [(0.05, 0.45), (1.7, 2.1), (3.5, 3.9), (5.3, 5.9)]

def clean_speech(rng):
    out = [0.0] * N
    for a, b in SPEECH:
        t0 = a
        while t0 < b:
            seg = min(rng.uniform(0.25, 0.5), b - t0)
            f0 = rng.uniform(90, 180)
            for i in range(int(t0 * SR), int((t0 + seg) * SR)):
                t = i / SR
                env = min(1.0, (t - t0) / 0.03, (t0 + seg - t) / 0.03)
                v = (0.30 * math.sin(2 * math.pi * f0 * t)
                     + 0.18 * math.sin(2 * math.pi * f0 * 2.7 * t)
                     + 0.10 * math.sin(2 * math.pi * f0 * 6.1 * t))
                out[i] = v * max(0.0, env)
            t0 += seg + rng.uniform(0.04, 0.12)
    return out

def make_noise(kind, rng):
    out = [0.0] * N
    if kind == "hiss":
        for i in range(N): out[i] = rng.uniform(-1, 1) * 0.035
    elif kind == "fan":
        acc = 0.0
        for i in range(N):
            t = i / SR
            acc += (rng.uniform(-1, 1) - acc) * 0.02  # crude lowpass
            out[i] = acc * 1.6 + 0.012 * math.sin(2 * math.pi * 100 * t)
    elif kind == "changing":
        for i in range(N):
            t = i / SR
            amp = 0.015 + 0.05 * (0.5 + 0.5 * math.sin(2 * math.pi * 0.4 * t))
            out[i] = rng.uniform(-1, 1) * amp
    return out

def mix(a, b): return [x + y for x, y in zip(a, b)]

def to_wav_b64(samples):
    bio = io.BytesIO()
    w = wave.open(bio, "wb"); w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR)
    w.writeframes(b"".join(struct.pack("<h", max(-32767, min(32767, int(s * 32767)))) for s in samples))
    w.close()
    return base64.b64encode(bio.getvalue()).decode()

def read_f32_wav(data):
    # minimal float32 WAV reader (server output)
    pos = 12; fmt = None; raw = None
    while pos + 8 <= len(data):
        cid = data[pos:pos+4]; size = struct.unpack("<I", data[pos+4:pos+8])[0]
        body = data[pos+8:pos+8+size]
        if cid == b"fmt ": fmt = struct.unpack("<HHIIHH", body[:16])
        elif cid == b"data": raw = body
        pos += 8 + size + (size & 1)
    bits = fmt[5]
    if bits == 32:
        vals = struct.unpack("<%df" % (len(raw) // 4), raw)
    else:
        vals = [v / 32768.0 for v in struct.unpack("<%dh" % (len(raw) // 2), raw)]
    return list(vals)

def rms(x): return math.sqrt(sum(v * v for v in x) / max(1, len(x)))
def seg_slice(x, segs): return [x[i] for a, b in segs for i in range(int(a * SR), int(b * SR))]

def call_api(b64, state):
    req = urllib.request.Request("http://127.0.0.1:8787/api/process",
        data=json.dumps({"audioBase64": b64, "ext": "wav", "state": state}).encode(),
        headers={"Content-Type": "application/json"})
    r = json.load(urllib.request.urlopen(req, timeout=300))
    return read_f32_wav(base64.b64decode(r["audioBase64"])), r

def metrics(clean, noisy, proc):
    n = min(len(clean), len(proc))
    gap_o, gap_p = seg_slice(noisy[:n], GAPS), seg_slice(proc[:n], GAPS)
    sp_c, sp_p = seg_slice(clean[:n], SPEECH), seg_slice(proc[:n], SPEECH)
    err = [p - c for p, c in zip(sp_p, sp_c)]
    return {
        "gapReductionDb": (round(20 * math.log10(rms(gap_o) / max(rms(gap_p), 1e-9)), 2) if rms(gap_o) > 1e-9 else None),
        "speechSnrDb": round(10 * math.log10((rms(sp_c) ** 2) / max(rms(err) ** 2, 1e-18)), 2),
        "speechErrDbfs": round(20 * math.log10(max(rms(err), 1e-9)), 1),
    }

BASE = {"nrOn": True, "nrStrength": 85, "clickOn": False, "humOn": False,
        "deessOn": False, "levOn": False, "eqOn": False, "loudOn": False}

def main():
    rng = random.Random(1234)
    clean = clean_speech(rng)
    cases = {}
    for kind in ["hiss", "fan", "changing"]:
        cases[kind] = mix(clean, make_noise(kind, rng))
    cases["clean"] = list(clean)
    results = {}
    for name, noisy in cases.items():
        b64 = to_wav_b64(noisy)
        results[name] = {}
        for mode, extra in [
            ("subtract-auto", {"nrMode": "subtract"}),
            ("wiener-auto", {"nrMode": "wiener"}),
            ("subtract-manual", {"nrMode": "subtract", "nrProfile": {"start": 0.05, "end": 0.45, "sampleRate": SR, "channels": 1}}),
            ("wiener-manual", {"nrMode": "wiener", "nrProfile": {"start": 0.05, "end": 0.45, "sampleRate": SR, "channels": 1}}),
        ]:
            proc, resp = call_api(b64, {**BASE, **extra})
            results[name][mode] = {**metrics(clean, noisy, proc), "profileSource": resp.get("nrProfileSource")}
            print(name, mode, results[name][mode])
    with open(__file__.replace("measure_nr.py", "results.json"), "w") as f:
        json.dump(results, f, indent=2)
    print("wrote results.json")

if __name__ == "__main__":
    main()
