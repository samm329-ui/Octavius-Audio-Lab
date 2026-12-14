#!/usr/bin/env python3
"""Phase 2E: reproducibility runs (Candidate C full chain, frozen) +
level-matched listening artifacts A-D + residuals + excerpts.
Output: tests/audit/listening-phase2e/ + manifest.json
Level matching: constant gain only (no EQ/dynamics) for A and D to the
same -14.0 LUFS target the full chain uses; B/C are server full-chain
outputs as-is. LUFS values taken from server lufsAfter measurements.
"""
import base64, glob, hashlib, json, math, os, struct, sys, time, urllib.request
import numpy as np

OUT = sys.argv[1] if len(sys.argv) > 1 else r"D:\Octavius Audio Lab\tests\audit\listening-phase2e"
os.makedirs(OUT, exist_ok=True)

def call_api(b64, ext, state):
    req = urllib.request.Request("http://127.0.0.1:8787/api/process",
        data=json.dumps({"audioBase64": b64, "ext": ext, "state": state}).encode(),
        headers={"Content-Type": "application/json"})
    t0 = time.time()
    r = json.load(urllib.request.urlopen(req, timeout=900))
    return r, time.time() - t0

def read_wav_bytes(data):
    pos=12; fmt=None; raw=None
    while pos+8<=len(data):
        cid=data[pos:pos+4]; size=struct.unpack("<I",data[pos+4:pos+8])[0]; body=data[pos+8:pos+8+size]
        if cid==b"fmt ": fmt=struct.unpack("<HHIIHH",body[:16])
        elif cid==b"data": raw=body
        pos+=8+size+(size&1)
    af,ch,sr,_b,_a,bits=fmt
    if af==65534: af=3
    if af==3 and bits==32: vals=np.frombuffer(raw,dtype="<f4").astype(np.float64)
    elif bits==16: vals=np.frombuffer(raw,dtype="<i2").astype(np.float64)/32768.0
    elif bits==24:
        a=np.frombuffer(raw,dtype=np.uint8).reshape(-1,3).astype(np.int32)
        v=a[:,0]|(a[:,1]<<8)|(a[:,2]<<16); v=np.where(v&0x800000, v-0x1000000, v)
        vals=v.astype(np.float64)/8388608.0
    else: raise ValueError((af,bits))
    return sr, vals.reshape(-1,ch)

def write_wav_f32(path, sr, x):
    x = np.asarray(x, dtype="<f4")
    data = x.tobytes()
    nch = x.shape[1] if x.ndim==2 else 1
    hdr = b"RIFF" + struct.pack("<I", 36+len(data)) + b"WAVE"
    hdr += b"fmt " + struct.pack("<IHHIIHH", 16, 3, nch, sr, sr*nch*4, nch*4, 32)
    hdr += b"data" + struct.pack("<I", len(data))
    open(path,"wb").write(hdr+data)

def db(x): return 20*math.log10(max(float(x),1e-12))
def rms(x): return float(np.sqrt((np.asarray(x)**2).mean()))

FULL={"master":True,"nrOn":True,"nrStrength":85,"gateOn":True,"clickOn":True,"clickSens":50,"clickLarge":True,
 "humOn":True,"humHz":50,"deessOn":True,"levOn":True,"eqOn":True,"lowcut":True,"preset":"natural",
 "gains":[0,0,0,-1.5,-0.5,0,0,0,0,0],"warmth":0,"clarity":0,"air":0,"satOn":False,"satAmt":35,
 "loudOn":True,"loudTarget":-14,"match":True,"manualRegions":[],"roomTone":None,"nrProfile":None,"audition":"cleaned"}
ISO_OFF={"master":True,"nrOn":False,"gateOn":False,"clickOn":False,"humOn":False,"deessOn":False,
 "levOn":False,"eqOn":False,"loudOn":False,"satOn":False,"manualRegions":[],"roomTone":None,"nrProfile":None}

mp3=glob.glob(r"C:\Users\jishu\Downloads\Recording noise-free vocals in Times Square *.mp3")[0]
mp3_b64=base64.b64encode(open(mp3,"rb").read()).decode()
manifest={"targetLufs":-14.0, "reproRuns":{}, "perfMs":{}}

# --- §2 reproducibility: 3 runs each of full-wiener / full-rnnoise (Candidate C, frozen)
sources={}
for mode in ["wiener","rnnoise"]:
    runs=[]
    for i in range(3):
        r,dt = call_api(mp3_b64,"mp3",{**FULL,"nrMode":mode})
        raw=base64.b64decode(r["audioBase64"])
        sr,x=read_wav_bytes(raw); mono=x.mean(axis=1); n=int(0.5*sr)
        wr=[db(rms(mono[s:s+n])) for s in range(0,len(mono)-n+1,n)]
        runs.append({"run":i+1,"sha256":hashlib.sha256(raw).hexdigest()[:16],"bytes":len(raw),
          "frames":len(mono),"lufsAfter":r.get("lufsAfter"),"truePeakDbExported":r.get("truePeakDbExported"),
          "clicks":r.get("clicksRemoved"),"quiet21s":round(wr[42],2),"loud20s":round(wr[40],2),
          "peakDbfs":round(db(np.abs(mono).max()),2),"wallMs":round(dt*1000),
          "lrBalanceDb":round(db(rms(x[:,0]))-db(rms(x[:,1])),3) if x.shape[1]==2 else None,
          "samplesAtOrAbove0999":int((np.abs(x)>=0.999).sum())})
        if i==0: sources[mode]=(sr,x,raw)
        print(f"repro {mode} run{i+1}: sha={runs[-1]['sha256']} LUFS={r.get('lufsAfter'):.4f} TPexp={r.get('truePeakDbExported'):.3f} quiet={wr[42]:.2f} frames={len(mono)} wall={dt*1000:.0f}ms")
    manifest["reproRuns"][mode]=runs

sr_orig_holder = sources["wiener"][0]
# --- A: original, LUFS measured via all-off server pass, then constant-gain matched
rA,_ = call_api(mp3_b64,"mp3",{**ISO_OFF})
srA, xA = read_wav_bytes(base64.b64decode(rA["audioBase64"]))
lufsA = rA.get("lufsAfter"); gainA_db = -14.0 - lufsA; gA = 10**(gainA_db/20)
xA_m = xA * gA
print(f"A original LUFS={lufsA:.3f} gain={gainA_db:+.3f} dB peakAfter={db(np.abs(xA_m).max()):.2f}")

# --- D: GFXMentor reference, LUFS measured via all-off server pass, constant-gain matched
ref_path = r"C:\Users\jishu\Downloads\Recording_noise-free_vocals_in_Times_Square_-Cleaned.wav"
ref_b64 = base64.b64encode(open(ref_path,"rb").read()).decode()
rD,_ = call_api(ref_b64,"wav",{**ISO_OFF})
srD, xD = read_wav_bytes(base64.b64decode(rD["audioBase64"]))
lufsD = rD.get("lufsAfter"); gainD_db = -14.0 - lufsD; gD = 10**(gainD_db/20)
xD_m = xD * gD
print(f"D reference LUFS={lufsD:.3f} gain={gainD_db:+.3f} dB peakAfter={db(np.abs(xD_m).max()):.2f}")

srB, xB = sources["wiener"][0], sources["wiener"][1]
srC, xC = sources["rnnoise"][0], sources["rnnoise"][1]
assert srA==srB==srC==srD==48000
write_wav_f32(os.path.join(OUT,"A_original.wav"), srA, xA_m)
write_wav_f32(os.path.join(OUT,"B_wiener_candidateC.wav"), srB, xB)
write_wav_f32(os.path.join(OUT,"C_rnnoise_candidateC.wav"), srC, xC)
write_wav_f32(os.path.join(OUT,"D_reference_GFXMentor.wav"), srD, xD_m)

# --- Residuals: A(matched) - B, A(matched) - C (removed-signal audition)
def resid(a,b):
    n=min(len(a),len(b)); return a[:n]-b[:n]
write_wav_f32(os.path.join(OUT,"residual_wiener.wav"), srA, resid(xA_m,xB))
write_wav_f32(os.path.join(OUT,"residual_rnnoise.wav"), srA, resid(xA_m,xC))
print(f"lengths A={len(xA)} B={len(xB)} C={len(xC)} D={len(xD)}")

# --- Excerpts (from each level-matched full file)
excerpts={"speech":(18.0,20.5),"transition":(20.8,22.3),"noise_only_pause":(21.0,21.5)}
files={"A":xA_m,"B":xB,"C":xC,"D":xD_m}
for tag,(a,b) in excerpts.items():
    i0,i1=int(a*srA),int(b*srA)
    for k,x in files.items():
        write_wav_f32(os.path.join(OUT,f"excerpt_{tag}_{k}.wav"), srA, x[i0:i1])
    print(f"excerpt {tag} {a}-{b}s from A: rms={db(rms(xA_m[i0:i1].mean(axis=1))):.1f} dBFS")

manifest["levelMatch"]={"A_originalLufs":lufsA,"A_gainDb":gainA_db,"D_referenceLufs":lufsD,"D_gainDb":gainD_db,
  "B_lufs":manifest["reproRuns"]["wiener"][0]["lufsAfter"],"C_lufs":manifest["reproRuns"]["rnnoise"][0]["lufsAfter"],
  "method":"constant gain only for A/D to -14.0 LUFS; B/C as exported by full chain (loudness target -14)"}
manifest["lengths"]={"A":len(xA),"B":len(xB),"C":len(xC),"D":len(xD)}
manifest["excerpts"]={k:list(v) for k,v in excerpts.items()}
json.dump(manifest, open(os.path.join(OUT,"manifest.json"),"w"), indent=1)
print("wrote artifacts to", OUT)
