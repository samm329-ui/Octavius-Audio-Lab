#!/usr/bin/env python3
"""Compare Phase-2D candidate B (Q30 before NR) vs C (Q15 before NR) WAVs."""
import json, math, struct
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
def rms(x): return float(np.sqrt((np.asarray(x)**2).mean()))

B=r"D:\Octavius Audio Lab\tests\audit\out-phase2d-B"
C=r"D:\Octavius Audio Lab\tests\audit\out-phase2d-C"
for name in ["full-wiener.wav","full-rnnoise.wav","hum+rnnoise+gate.wav","hum+wiener+gate.wav"]:
    sr,b=read_wav(B+"/"+name); _,c=read_wav(C+"/"+name)
    bm=b.mean(axis=1); cm=c.mean(axis=1); n=int(0.5*sr)
    loud=slice(40*n,41*n); quiet=slice(42*n,43*n)
    d=bm-cm
    print(f"{name}: B-vs-C diff loudwin={db(rms(d[loud])):.1f}dBFS (rel loud {db(rms(d[loud])/rms(bm[loud])):.1f}dB) "
          f"quietwin B={db(rms(bm[quiet])):.1f} C={db(rms(cm[quiet])):.1f} diffOverall={db(rms(d)):.1f}")
    # channel balance check on C
    print(f"   C channel RMS L/R diff: {db(rms(c[:,0]))-db(rms(c[:,1])):+.3f} dB; DC L={c[:,0].mean():.2e} R={c[:,1].mean():.2e}")
print("\nB metrics:", json.dumps(json.load(open(B+"/metrics.json"))["full-wiener"], indent=0)[:200])
