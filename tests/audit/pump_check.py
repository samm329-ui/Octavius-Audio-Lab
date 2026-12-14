import glob, math, struct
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

base=r"D:\Octavius Audio Lab\tests\audit\listening-phase2e"
files={
 "A_orig": base+r"\A_original.wav",
 "B_wienerFull": base+r"\B_wiener_candidateC.wav",
 "C_rnnoiseFull": base+r"\C_rnnoise_candidateC.wav",
 "1_full_rnnoise": base+r"\crackle-isolation\1_full_rnnoise_allstages_FULL.wav",
 "2_noDeclick": base+r"\crackle-isolation\2_full_minus_declick_FULL.wav",
 "3_noGate": base+r"\crackle-isolation\3_full_minus_gate_FULL.wav",
 "4_rnnoiseOnly": base+r"\crackle-isolation\4_hum_rnnoise_only_gainmatched_FULL.wav",
}
data={}
for k,p in files.items():
    sr,x=read_wav(p); data[k]=x.mean(axis=1)
sr=48000; n=int(0.5*sr)
def wins(m): return np.array([db(rms(m[s:s+n])) for s in range(0,len(m)-n+1,n)])
W={k:wins(m) for k,m in data.items()}
a=W["A_orig"]
# pause windows: original below -24 dBFS (0.5s windows), excluding loud speech
pause_idx=[i for i,v in enumerate(a) if v < -24]
print("pause windows (orig<-24dBFS):", [(round(i*0.5,1), round(float(a[i]),1)) for i in pause_idx])
print("\nwindow-by-window dBFS (A | B | Cfull | 3noGate | 4rnnoiseOnly)  [relative level changes vs A: speech loud win idx40]")
for i in range(len(a)):
    print(f"{i*0.5:5.1f}s A={a[i]:6.1f} B={W['B_wienerFull'][i]:6.1f} C={W['C_rnnoiseFull'][i]:6.1f} "
          f"noGate={W['3_noGate'][i]:6.1f} rnOnly={W['4_rnnoiseOnly'][i]:6.1f}  C-A={W['C_rnnoiseFull'][i]-a[i]:+.1f}")
# summary: median pause-window reduction per variant (level-matched files: A/B/C/D all -14 LUFS; iso gain matched)
for k in files:
    if k=="A_orig": continue
    reds=[a[i]-W[k][i] for i in pause_idx]
    loud_red=a[40]-W[k][40]
    print(f"{k:16s} median pause reduction={np.median(reds):.1f}dB  loudwin reduction={loud_red:.1f}dB  pause-speech contrast change={np.median(reds)-loud_red:+.1f}dB")
