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

BANDS={"20-120":(20,120),"120-400":(120,400),"400-1k":(400,1000),"1k-3k":(1000,3000),"3k-7k":(3000,7000),"7k-12k":(7000,12000),"12k+":(12000,24000)}
def band_pow_mean(mono,sr,a,b):
    seg=mono[int(a*sr):int(b*sr)]; win=np.hanning(2048); ps=[]
    for s in range(0,max(1,len(seg)-2048),512):
        ps.append(np.abs(np.fft.rfft(seg[s:s+2048]*win))**2)
    P=np.mean(ps,axis=0); frq=np.fft.rfftfreq(2048,1/sr)
    return [float(P[(frq>=lo)&(frq<hi)].mean()) for lo,hi in BANDS.values()]

base=r"D:\Octavius Audio Lab\apps\rnnoise-eval\out-synth-fixed2"
sr,x=read_wav(base+"/orig.wav"); mono=x.mean(axis=1)
actual=band_pow_mean(mono,sr,0.05,0.45)  # hiss-only gap, stationary
mj=json.load(open(base+"/metrics.json"))
prof=mj["wienerDiag"]["bandProfilePower"]
print("SYNTHETIC stationary hiss: profile vs actual gap [0.05-0.45s] band power (dB scale), err=profile-actual")
for k,a,p in zip(BANDS,actual,prof):
    print(f"  {k:7s} actual={10*math.log10(max(a,1e-20)):7.1f} profile={10*math.log10(max(p,1e-20)):7.1f} err={10*math.log10(max(p,1e-20)/max(a,1e-20)):+5.1f} dB")
print("wienerDiag synth:", json.dumps({k:mj["wienerDiag"][k] for k in ["meanGainDb","medianGainDb","pctGe3db","pctGe6db","pctGe10db","pctGe15db","speechWeightedMeanGainDb","noiseWeightedMeanGainDb","speechMeanGainDb","noiseMeanGainDb"]}))
