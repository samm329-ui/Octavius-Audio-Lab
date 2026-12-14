import json, math
import numpy as np
import struct

def read_wav(path):
    data = open(path,"rb").read(); pos=12; fmt=None; raw=None
    while pos+8<=len(data):
        cid=data[pos:pos+4]; size=struct.unpack("<I",data[pos+4:pos+8])[0]; body=data[pos+8:pos+8+size]
        if cid==b"fmt ": fmt=struct.unpack("<HHIIHH",body[:16])
        elif cid==b"data": raw=body
        pos+=8+size+(size&1)
    af,ch,sr,_b,_a,bits=fmt
    if af==65534: af=3
    vals=np.frombuffer(raw,dtype="<f4").astype(np.float64) if af==3 else np.frombuffer(raw,dtype="<i2").astype(np.float64)/32768
    return sr, vals.reshape(-1,ch)

sr, x = read_wav(r"D:\Octavius Audio Lab\apps\rnnoise-eval\out-real-fixed2\orig.wav")
mono = x.mean(axis=1)
WIN=2048; HOP=512
win = np.hanning(WIN)
starts = list(range(0, len(mono), HOP))
rms = []
for s in starts:
    seg = mono[s:s+WIN]
    rms.append(float(np.sqrt((seg**2).sum())))  # reducer uses sum (not mean)
rms = np.array(rms)
order = np.argsort(rms)
take = max(1, len(starts)//5)
sel = sorted(order[:take].tolist())
print(f"frames={len(starts)} selected={take} sel frame RMS(sum) median={np.median(rms[sel]):.3f} mean={rms[sel].mean():.3f}")
print(f"sel time range: {starts[sel[0]]/sr:.2f}s .. {starts[sel[-1]]/sr:.2f}s")
times = [starts[k]/sr for k in sel]
# histogram by second
hist = {}
for t in times: hist[int(t)] = hist.get(int(t),0)+1
print("selected frames per second:", hist)
# replicate profile median magnitude
mags = []
for k in sel:
    seg = mono[starts[k]:starts[k]+WIN]
    seg = np.pad(seg, (0, WIN-len(seg)))
    mags.append(np.abs(np.fft.rfft(seg*win))[:1025])
prof_mag = np.median(np.array(mags), axis=0)
prof_pow = prof_mag**2 * 1.4427
BANDS = {"20-120":(20,120),"120-400":(120,400),"400-1k":(400,1000),"1k-3k":(1000,3000),"3k-7k":(3000,7000),"7k-12k":(7000,12000),"12k+":(12000,24000)}
frq = np.fft.rfftfreq(WIN, 1/sr)
def band_means(P):
    return {k: float(P[(frq>=lo)&(frq<hi)].mean()) for k,(lo,hi) in BANDS.items()}
prof_b = band_means(prof_pow)
print("\nprofile band power dB:", {k: round(10*math.log10(max(v,1e-20)),1) for k,v in prof_b.items()})

def actual_between(a,b,label):
    seg = mono[int(a*sr):int(b*sr)]
    ps=[]
    for s in range(0, max(1,len(seg)-WIN), HOP):
        ps.append(np.abs(np.fft.rfft(seg[s:s+WIN]*win))**2)
    if not ps: return
    ab = band_means(np.mean(ps,axis=0))
    print(f"\n{label} [{a}-{b}s] RMS={20*math.log10(max(float(np.sqrt((seg**2).mean())),1e-12)):.1f} dBFS")
    for k in BANDS:
        print(f"  {k:7s} actual={10*math.log10(max(ab[k],1e-20)):7.1f} profileErr={10*math.log10(max(prof_b[k],1e-20)/max(ab[k],1e-20)):+6.1f} dB")

# quietest 0.5s windows (non overlapping) excluding near 21s
n=int(0.5*sr)
wr=[(float(np.sqrt((mono[s:s+n]**2).mean())), s/sr) for s in range(0,len(mono)-n+1,n)]
wr.sort()
print("\nquietest 0.5s windows:", [(round(t,1), round(20*math.log10(max(r,1e-12)),1)) for r,t in wr[:8]])
actual_between(21.0,21.5,"anomalous quiet window")
for r,t in wr[:3]:
    actual_between(t, t+0.5, "quietest window")
# selected frames' own actual mean power (should match profile closely by construction, median vs mean)
sel_ps = np.mean(np.array(mags)**2, axis=0)
ab = band_means(sel_ps)
print("\nselected-frames MEAN power vs profile (median-based):")
for k in BANDS:
    print(f"  {k:7s} actualMean={10*math.log10(max(ab[k],1e-20)):7.1f} profileErr={10*math.log10(max(prof_b[k],1e-20)/max(ab[k],1e-20)):+6.1f} dB")
# verify metrics.json profile matches replication
mj = json.load(open(r"D:\Octavius Audio Lab\apps\rnnoise-eval\out-real-fixed2\metrics.json"))
print("\nmetrics.json bandProfilePower:", [round(float(v),6) for v in mj["wienerDiag"]["bandProfilePower"]])
print("python replicated band profile power:", [round(float(prof_b[k]),6) for k in BANDS])
