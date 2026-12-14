#!/usr/bin/env python3
"""Generate declick-first full-chain candidates (RNNoise + Wiener), measure
jitter/bands/pause windows vs previous Candidate C, save listening files."""
import base64, glob, json, math, os, struct, urllib.request
import numpy as np

def read_wav_bytes(data):
    pos=12; fmt=None; raw=None
    while pos+8<=len(data):
        cid=data[pos:pos+4]; size=struct.unpack("<I",data[pos+4:pos+8])[0]; body=data[pos+8:pos+8+size]
        if cid==b"fmt ": fmt=struct.unpack("<HHIIHH",body[:16])
        elif cid==b"data": raw=body
        pos+=8+size+(size&1)
    af,ch,sr,_b,_a,bits=fmt
    if af==65534: af=3
    vals=np.frombuffer(raw,dtype="<f4").astype(np.float64) if af==3 else np.frombuffer(raw,dtype="<i2").astype(np.float64)/32768
    return sr, vals.reshape(-1,ch)
def write_wav_f32(path, sr, x):
    x=np.asarray(x,dtype="<f4"); data=x.tobytes(); nch=x.shape[1]
    hdr=b"RIFF"+struct.pack("<I",36+len(data))+b"WAVE"+b"fmt "+struct.pack("<IHHIIHH",16,3,nch,sr,sr*nch*4,nch*4,32)+b"data"+struct.pack("<I",len(data))
    open(path,"wb").write(hdr+data)
def db(v): return 20*math.log10(max(float(v),1e-12))
def rms(v): return float(np.sqrt((np.asarray(v)**2).mean()))
BANDS={"20-120":(20,120),"120-400":(120,400),"400-1k":(400,1000),"1k-3k":(1000,3000),"3k-7k":(3000,7000),"7k-12k":(7000,12000),"12k+":(12000,24000)}
def band_shares(mono,sr):
    n=len(mono)//2048*2048; x=mono[:n].reshape(-1,2048)*np.hanning(2048)
    mag=(np.abs(np.fft.rfft(x,axis=1)).mean(axis=0))**2; fr=np.fft.rfftfreq(2048,1/sr); tot=mag.sum()
    return {k: round(10*math.log10(max(mag[(fr>=lo)&(fr<hi)].sum()/tot,1e-12)),1) for k,(lo,hi) in BANDS.items()}

mp3=glob.glob(r"C:\Users\jishu\Downloads\Recording noise-free vocals in Times Square *.mp3")[0]
b64=base64.b64encode(open(mp3,"rb").read()).decode()
FULL={"master":True,"nrOn":True,"nrStrength":85,"gateOn":True,"clickOn":True,"clickSens":50,"clickLarge":True,
 "humOn":True,"humHz":50,"deessOn":True,"levOn":True,"eqOn":True,"lowcut":True,"preset":"natural",
 "gains":[0,0,0,-1.5,-0.5,0,0,0,0,0],"warmth":0,"clarity":0,"air":0,"satOn":False,"satAmt":35,
 "loudOn":True,"loudTarget":-14,"manualRegions":[],"roomTone":None,"nrProfile":None,"audition":"cleaned"}
OUT=r"D:\Octavius Audio Lab\tests\audit\listening-phase2e\crackle-fix"
os.makedirs(OUT,exist_ok=True)
for mode in ["rnnoise","wiener"]:
    req=urllib.request.Request("http://127.0.0.1:8787/api/process",data=json.dumps({"audioBase64":b64,"ext":"mp3","state":{**FULL,"nrMode":mode}}).encode(),headers={"Content-Type":"application/json"})
    r=json.load(urllib.request.urlopen(req,timeout=900))
    sr,x=read_wav_bytes(base64.b64decode(r["audioBase64"])); mono=x.mean(axis=1)
    fr=np.array([db(rms(mono[i*480:(i+1)*480])) for i in range(len(mono)//480)])
    n=int(0.5*sr); wr=[db(rms(mono[s:s+n])) for s in range(0,len(mono)-n+1,n)]
    d2=np.abs(mono[1:-1]-0.5*(mono[:-2]+mono[2:]))
    print(f"{mode} declickFIRST: LUFS={r.get('lufsAfter'):.3f} TPexp={r.get('truePeakDbExported'):.3f} clicks={r.get('clicksRemoved')} "
          f"quiet21={wr[42]:.1f} loud20={wr[40]:.1f} jitter={np.std(np.diff(fr[1800:2050])):.2f} d2>0.05={int((d2>0.05).sum())}")
    print(f"   loud bands: {band_shares(mono[40*n:41*n],sr)}")
    print(f"   pause wins 7.5/9.0/9.5/12.5/15.0/21.0/24.0: {[round(wr[i],1) for i in [15,18,19,25,30,42,48]]}")
    write_wav_f32(os.path.join(OUT,f"full_{mode}_declickfirst_FULL.wav"), sr, x)
    write_wav_f32(os.path.join(OUT,f"full_{mode}_declickfirst_speech18-20.5.wav"), sr, x[int(18*sr):int(20.5*sr)])
    write_wav_f32(os.path.join(OUT,f"full_{mode}_declickfirst_trans20.8-22.3.wav"), sr, x[int(20.8*sr):int(22.3*sr)])
print("old Candidate C for comparison: rnnoise clicks=256 jitter=4.27 quiet=-95.8 | wiener clicks=163 jitter=4.08 quiet=-93.5")
print("wrote", OUT)
