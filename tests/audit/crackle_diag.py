import math, struct
import numpy as np

def read_wav(path):
    data=open(path,"rb").read(); pos=12; fmt=None; raw=None
    while pos+8<=len(data):
        cid=data[pos:pos+4]; size=struct.unpack("<I",data[pos+4:pos+8])[0]; body=data[pos+8:pos+8+size]
        if cid==b"fmt ": fmt=struct.unpack("<HHIIHH",body[:16])
        elif cid==b"data": raw=body
        pos+=8+size+(size&1)
    af,ch,sr,_b,_a,bits=fmt
    if af==65534: af=3
    vals=np.frombuffer(raw,dtype="<f4").astype(np.float64) if af==3 else np.frombuffer(raw,dtype="<i2").astype(np.float64)/32768
    return sr, vals.reshape(-1,ch)

def db(x): return 20*math.log10(max(float(x),1e-12))
def frame_rms_db(mono, sr, win_ms=10):
    w=int(sr*win_ms/1000); n=len(mono)//w
    return np.array([db(np.sqrt((mono[i*w:(i+1)*w]**2).mean())) for i in range(n)])
def hf_jitter(mono, sr):
    # 7-12kHz band energy per 10ms frame via FFT on 480-sample hops of 960 windows: cheap proxy via diff filter
    hp = np.diff(mono, prepend=0)  # emphasizes HF
    return frame_rms_db(hp, sr)

def analyze(label, path):
    sr,x = read_wav(path); mono=x.mean(axis=1)
    fr = frame_rms_db(mono, sr)
    # speech region frames 18.0-20.5s -> indices 1800-2050
    sp = fr[1800:2050]
    jitter = np.std(np.diff(sp))
    hf = hf_jitter(mono, sr)
    hf_sp = hf[1800:2050]; hf_pause = hf[2100:2150]  # 21.0-21.5 pause
    d2 = np.abs(mono[1:-1]-0.5*(mono[:-2]+mono[2:]))
    # spectral flux: mean |STFT mag diff| normalized, speech region, hop 512 win 2048 every frame sampled
    win=np.hanning(2048); flux=[]
    prev=None
    for s in range(int(18*sr), int(20.5*sr)-2048, 512):
        mag=np.abs(np.fft.rfft(mono[s:s+2048]*win))
        if prev is not None: flux.append(float(np.mean(np.abs(mag-prev))))
        prev=mag
    print(f"{label:34s} speechEnvJitter={jitter:.2f}dB HFjitterSpeech={np.std(np.diff(hf_sp)):.2f} HFpauseRMS={db(10**(hf_pause/20).mean()):.1f} "
          f"flux={np.mean(flux):.2f} d2>0.05={int((d2>0.05).sum())} pauseRMS={fr[2100:2150].mean():.1f}")

C=r"D:\Octavius Audio Lab\tests\audit\out-phase2d-C"
analyze("orig (iso)", C+"/original.wav")
analyze("rnnoise+gate (no hum)", C+"/rnnoise+gate.wav")
analyze("rnnoise-only (no hum/gate)", C+"/rnnoise-only.wav")
analyze("hum+rnnoise (no gate)", C+"/hum+rnnoise.wav")
analyze("hum+rnnoise+gate", C+"/hum+rnnoise+gate.wav")
analyze("wiener-only", C+"/wiener-only.wav")
analyze("hum+wiener+gate", C+"/hum+wiener+gate.wav")
analyze("full-wiener (Candidate C)", C+"/full-wiener.wav")
analyze("full-rnnoise (Candidate C)", C+"/full-rnnoise.wav")
analyze("C artifact (level-matched copy)", r"D:\Octavius Audio Lab\tests\audit\listening-phase2e\C_rnnoise_candidateC.wav")
analyze("B artifact (wiener)", r"D:\Octavius Audio Lab\tests\audit\listening-phase2e\B_wiener_candidateC.wav")
analyze("D reference", r"D:\Octavius Audio Lab\tests\audit\listening-phase2e\D_reference_GFXMentor.wav")
