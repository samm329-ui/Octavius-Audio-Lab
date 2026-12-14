#!/usr/bin/env python3
"""Generate stage-isolated RNNoise excerpts (speech 18-20.5s, level-matched
by constant gain to -14 LUFS) to pinpoint crackle source by listening."""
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
def call(b64,ext,state):
    req=urllib.request.Request("http://127.0.0.1:8787/api/process",data=json.dumps({"audioBase64":b64,"ext":ext,"state":state}).encode(),headers={"Content-Type":"application/json"})
    return json.load(urllib.request.urlopen(req,timeout=900))

OUT=r"D:\Octavius Audio Lab\tests\audit\listening-phase2e\crackle-isolation"
os.makedirs(OUT,exist_ok=True)
mp3=glob.glob(r"C:\Users\jishu\Downloads\Recording noise-free vocals in Times Square *.mp3")[0]
b64=base64.b64encode(open(mp3,"rb").read()).decode()
FULL={"master":True,"nrOn":True,"nrMode":"rnnoise","nrStrength":85,"gateOn":True,"clickOn":True,"clickSens":50,"clickLarge":True,
 "humOn":True,"humHz":50,"deessOn":True,"levOn":True,"eqOn":True,"lowcut":True,"preset":"natural",
 "gains":[0,0,0,-1.5,-0.5,0,0,0,0,0],"warmth":0,"clarity":0,"air":0,"satOn":False,"satAmt":35,
 "loudOn":True,"loudTarget":-14,"manualRegions":[],"roomTone":None,"nrProfile":None,"audition":"cleaned"}
ISO={"master":True,"nrOn":True,"nrMode":"rnnoise","nrStrength":85,"gateOn":False,"clickOn":False,"humOn":True,"humHz":50,
 "deessOn":False,"levOn":False,"eqOn":False,"loudOn":False,"satOn":False,"manualRegions":[],"roomTone":None,"nrProfile":None}

variants={}
# 1 full (reference = C artifact) - also capture declick locations
r=call(b64,"mp3",FULL); sr,x=read_wav_bytes(base64.b64decode(r["audioBase64"]))
variants["1_full_rnnoise_allstages"]=(x, r.get("lufsAfter"), r.get("clicksRemoved"), r.get("clickLocations"))
print("full clicks:", r.get("clicksRemoved"), "locs sample:", (r.get("clickLocations") or [])[:10])
# 2 full minus declick
r=call(b64,"mp3",{**FULL,"clickOn":False}); sr,x=read_wav_bytes(base64.b64decode(r["audioBase64"]))
variants["2_full_minus_declick"]=(x, r.get("lufsAfter"), r.get("clicksRemoved"), None)
# 3 full minus gate
r=call(b64,"mp3",{**FULL,"gateOn":False}); sr,x=read_wav_bytes(base64.b64decode(r["audioBase64"]))
variants["3_full_minus_gate"]=(x, r.get("lufsAfter"), r.get("clicksRemoved"), None)
# 4 hum+rnnoise only (no gate/declick/rest), gain matched to -14 LUFS
r=call(b64,"mp3",ISO); sr,x=read_wav_bytes(base64.b64decode(r["audioBase64"])); lufs=r.get("lufsAfter")
g=10**((-14.0-lufs)/20); variants["4_hum_rnnoise_only_gainmatched"]=(x*g, -14.0, 0, None)
print("iso lufs", lufs, "gain dB", 20*math.log10(g))

def db(v): return 20*math.log10(max(float(v),1e-12))
def rms(v): return float(np.sqrt((np.asarray(v)**2).mean()))
for name,(x,lufs,clicks,locs) in variants.items():
    mono=x.mean(axis=1)
    write_wav_f32(os.path.join(OUT,name+"_FULL.wav"), sr, x)
    i0,i1=int(18*sr),int(20.5*sr)
    write_wav_f32(os.path.join(OUT,name+"_speech18-20.5.wav"), sr, x[i0:i1])
    i0,i1=int(20.8*sr),int(22.3*sr)
    write_wav_f32(os.path.join(OUT,name+"_trans20.8-22.3.wav"), sr, x[i0:i1])
    fr=np.array([db(rms(mono[i*480:(i+1)*480])) for i in range(len(mono)//480)])
    print(f"{name}: LUFS={lufs} clicks={clicks} speechJitter={np.std(np.diff(fr[1800:2050])):.2f}dB")
    if locs:
        json.dump(locs, open(os.path.join(OUT,"declick_locations_full_rnnoise.json"),"w"))
        hist={}
        for t in locs: hist[int(t)]=hist.get(int(t),0)+1
        print("  repairs per second:", hist)
print("wrote", OUT)
