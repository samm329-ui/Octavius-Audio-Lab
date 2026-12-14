#!/usr/bin/env python3
"""Phase 2E objective measurements on the level-matched listening artifacts."""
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
    vals=np.frombuffer(raw,dtype="<f4").astype(np.float64)
    return sr, vals.reshape(-1,ch)
def db(x): return 20*math.log10(max(float(x),1e-12))
def rms(x): return float(np.sqrt((np.asarray(x)**2).mean()))
BANDS={"20-120":(20,120),"120-400":(120,400),"400-1k":(400,1000),"1k-3k":(1000,3000),"3k-7k":(3000,7000),"7k-12k":(7000,12000),"12k+":(12000,24000)}
def band_shares(mono,sr):
    n=len(mono)//2048*2048; x=mono[:n].reshape(-1,2048)*np.hanning(2048)
    mag=(np.abs(np.fft.rfft(x,axis=1)).mean(axis=0))**2; fr=np.fft.rfftfreq(2048,1/sr); tot=mag.sum()
    return {k: round(10*math.log10(max(mag[(fr>=lo)&(fr<hi)].sum()/tot,1e-12)),1) for k,(lo,hi) in BANDS.items()}

base=r"D:\Octavius Audio Lab\tests\audit\listening-phase2e"
out={}
for name in ["A_original.wav","B_wiener_candidateC.wav","C_rnnoise_candidateC.wav","D_reference_GFXMentor.wav"]:
    sr,x=read_wav(base+"/"+name); mono=x.mean(axis=1); n=int(0.5*sr)
    corr=float(np.corrcoef(x[:,0],x[:,1])[0,1]) if x.shape[1]==2 else None
    out[name]={"frames":len(mono),"durationSec":round(len(mono)/sr,3),
      "overallRmsDbfs":round(db(rms(mono)),2),"peakDbfs":round(db(np.abs(mono).max()),2),
      "quiet21s":round(db(rms(mono[42*n:43*n])),2),
      "quietEarly100ms":round(db(rms(mono[int(21*sr):int(21.1*sr)])),2),
      "quietLate100ms":round(db(rms(mono[int(21.4*sr):int(21.5*sr)])),2),
      "loud20sRms":round(db(rms(mono[40*n:41*n])),2),
      "loudBands":band_shares(mono[40*n:41*n],sr),
      "lrBalanceDb":round(db(rms(x[:,0]))-db(rms(x[:,1])),3),"lrCorr":round(corr,4),
      "dc":float(np.abs(mono.mean()))}
    print(name, json.dumps(out[name]))
json.dump(out, open(base+"/objective.json","w"), indent=1)
