import math, struct
import numpy as np

def read_wav(path):
    data=open(path,"rb").read(); pos=12; fmt=None; raw=None
    while pos+8<=len(data):
        cid=data[pos:pos+4]; size=struct.unpack("<I",data[pos+4:pos+8])[0]; body=data[pos+8:pos+8+size]
        if cid==b"fmt ": fmt=struct.unpack("<HHIIHH",body[:16])
        elif cid==b"data": raw=body
        pos+=8+size+(size&1)
    vals=np.frombuffer(raw,dtype="<f4").astype(np.float64)
    return vals.reshape(-1,2)

def db(x): return 20*math.log10(max(float(x),1e-12))

base=r"D:\Octavius Audio Lab\tests\audit\listening-phase2e"
for name in ["A_original.wav","B_wiener_candidateC.wav","C_rnnoise_candidateC.wav","D_reference_GFXMentor.wav"]:
    x=read_wav(base+"/"+name); mono=x.mean(axis=1)
    d=np.abs(np.diff(mono))
    # second derivative (click-ness) like declicker
    d2=np.abs(mono[1:-1]-0.5*(mono[:-2]+mono[2:]))
    print(f"{name}: peak={db(np.abs(mono).max()):.1f} maxDelta={d.max():.3f} "
          f"delta>0.1:{int((d>0.1).sum())} >0.05:{int((d>0.05).sum())} "
          f"d2 p99.9={np.percentile(d2,99.9):.4f} d2>0.05:{int((d2>0.05).sum())} d2>0.1:{int((d2>0.1).sum())}")
    # by excerpt: speech 18-20.5, transition 20.8-22.3, quiet 21-21.5
    for lab,(a,b) in {"speech18-20.5":(18,20.5),"trans20.8-22.3":(20.8,22.3),"quiet21-21.5":(21,21.5)}.items():
        i0,i1=int(a*48000),int(b*48000); seg=d2[i0:i1]
        print(f"   {lab}: d2>0.05:{int((seg>0.05).sum())} maxd2={seg.max():.3f} rms={db(np.sqrt((mono[i0:i1]**2).mean())):.1f}")
