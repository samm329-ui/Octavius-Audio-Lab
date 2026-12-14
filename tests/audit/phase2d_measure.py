#!/usr/bin/env python3
"""Phase 2D §5 full-chain measurements on the owner's MP3 (exact same source).
Usage: phase2d_measure.py <outdir>   (server must be running on 8787)
Configs: original / rnnoise-only / rnnoise+gate / hum+rnnoise /
hum+rnnoise+gate / full-wiener / full-rnnoise. Saves WAVs to outdir.
"""
import base64, glob, json, math, os, struct, sys, urllib.request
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
def db(x): return 20*math.log10(max(float(x),1e-12))
def rms(x): return float(np.sqrt((np.asarray(x)**2).mean()))
BANDS={"20-120":(20,120),"120-400":(120,400),"400-1k":(400,1000),"1k-3k":(1000,3000),"3k-7k":(3000,7000),"7k-12k":(7000,12000),"12k+":(12000,24000)}
def band_shares(mono,sr):
    n=len(mono)//2048*2048; x=mono[:n].reshape(-1,2048)*np.hanning(2048)
    mag=(np.abs(np.fft.rfft(x,axis=1)).mean(axis=0))**2; fr=np.fft.rfftfreq(2048,1/sr); tot=mag.sum()
    return {k: round(10*math.log10(max(mag[(fr>=lo)&(fr<hi)].sum()/tot,1e-12)),1) for k,(lo,hi) in BANDS.items()}

outdir=sys.argv[1] if len(sys.argv)>1 else "out-phase2d"
os.makedirs(outdir, exist_ok=True)
mp3=glob.glob(r"C:\Users\jishu\Downloads\Recording noise-free vocals in Times Square *.mp3")[0]
b64=base64.b64encode(open(mp3,"rb").read()).decode()
ISO={"master":True,"nrOn":True,"nrStrength":85,"gateOn":False,"clickOn":False,"humOn":False,
     "deessOn":False,"levOn":False,"eqOn":False,"loudOn":False,"satOn":False,"manualRegions":[],"roomTone":None,"nrProfile":None,"audition":"cleaned"}
FULL={"master":True,"nrOn":True,"nrStrength":85,"gateOn":True,"clickOn":True,"clickSens":50,"clickLarge":True,
 "humOn":True,"humHz":50,"deessOn":True,"levOn":True,"eqOn":True,"lowcut":True,"preset":"natural",
 "gains":[0,0,0,-1.5,-0.5,0,0,0,0,0],"warmth":0,"clarity":0,"air":0,"satOn":False,"satAmt":35,
 "loudOn":True,"loudTarget":-14,"match":True,"manualRegions":[],"roomTone":None,"nrProfile":None,"audition":"cleaned"}
configs=[
 ("original", None),
 ("rnnoise-only", {**ISO,"nrMode":"rnnoise"}),
 ("rnnoise+gate", {**ISO,"nrMode":"rnnoise","gateOn":True}),
 ("hum+rnnoise", {**ISO,"nrMode":"rnnoise","humOn":True,"humHz":50}),
 ("hum+rnnoise+gate", {**ISO,"nrMode":"rnnoise","humOn":True,"humHz":50,"gateOn":True}),
 ("wiener-only", {**ISO,"nrMode":"wiener"}),
 ("hum+wiener+gate", {**ISO,"nrMode":"wiener","humOn":True,"humHz":50,"gateOn":True}),
 ("full-wiener", {**FULL,"nrMode":"wiener"}),
 ("full-rnnoise", {**FULL,"nrMode":"rnnoise"}),
]
results={}
for label, st in configs:
    if st is None:
        req=urllib.request.Request("http://127.0.0.1:8787/api/process",data=json.dumps({"audioBase64":b64,"ext":"mp3","state":{"master":False}}).encode(),headers={"Content-Type":"application/json"})
        r=json.load(urllib.request.urlopen(req,timeout=900)); raw=base64.b64decode(r["origAudioBase64"])
        lufs=None; tp=None
    else:
        req=urllib.request.Request("http://127.0.0.1:8787/api/process",data=json.dumps({"audioBase64":b64,"ext":"mp3","state":st}).encode(),headers={"Content-Type":"application/json"})
        r=json.load(urllib.request.urlopen(req,timeout=900)); raw=base64.b64decode(r["audioBase64"])
        lufs=r.get("lufsAfter"); tp=r.get("truePeakDbExported")
    open(os.path.join(outdir,label+".wav"),"wb").write(raw)
    sr,x=read_wav_bytes(raw); mono=x.mean(axis=1); n=int(0.5*sr)
    wr=[db(rms(mono[s:s+n])) for s in range(0,len(mono)-n+1,n)]
    q_early=db(rms(mono[int(21*sr):int(21.1*sr)])); q_late=db(rms(mono[int(21.4*sr):int(21.5*sr)]))
    loud=band_shares(mono[40*n:41*n],sr)
    results[label]={"lufs":lufs,"truePeakExported":tp,"overallRms":round(db(rms(mono)),2),
      "peak":round(db(np.abs(mono).max()),2),"quiet21s":round(wr[42],2),"quietEarly":round(q_early,2),"quietLate":round(q_late,2),
      "loud20sRms":round(wr[40],2),"loudBands":loud,"clicks":r.get("clicksRemoved")}
    print(f"{label:20s} LUFS={lufs} TP={tp} overall={db(rms(mono)):.1f} peak={db(np.abs(mono).max()):.1f} "
          f"quiet21={wr[42]:.1f} (early {q_early:.1f} late {q_late:.1f}) loud20={wr[40]:.1f} bands={loud}")
json.dump(results, open(os.path.join(outdir,"metrics.json"),"w"), indent=1)
print("wrote", outdir)
