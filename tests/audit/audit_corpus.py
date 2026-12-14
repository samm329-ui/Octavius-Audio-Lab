#!/usr/bin/env python3
"""Critical-audit isolated corpus: ONLY the NR stage enabled via server
(gate/declick/hum/deess/lev/EQ/loudness/saturation all OFF), no normalization.
Speech proxy = harmonic bursts (SINE stacks are NOT valid speech for RNNoise;
labelled invalid for RNNoise speech metrics)."""
import base64, io, json, math, random, struct, urllib.request, wave

SR=48000; DUR=6.0; N=int(SR*DUR)
SPEECH=[(0.5,1.6),(2.2,3.4),(4.0,5.2)]
GAPS=[(0.05,0.45),(1.7,2.1),(3.5,3.9),(5.3,5.9)]

def clean_speech(rng):
    out=[0.0]*N
    for a,b in SPEECH:
        t0=a
        while t0<b:
            seg=min(rng.uniform(0.25,0.5), b-t0); f0=rng.uniform(90,180)
            for i in range(int(t0*SR), int((t0+seg)*SR)):
                t=i/SR; env=min(1.0,(t-t0)/0.03,(t0+seg-t)/0.03)
                v=0.30*math.sin(2*math.pi*f0*t)+0.18*math.sin(2*math.pi*f0*2.7*t)+0.10*math.sin(2*math.pi*f0*6.1*t)
                out[i]=v*max(0.0,env)
            t0+=seg+rng.uniform(0.04,0.12)
    return out

def make_noise(kind,rng):
    out=[0.0]*N
    if kind=="hiss":
        for i in range(N): out[i]=rng.uniform(-1,1)*0.035
    elif kind=="fan":
        acc=0.0
        for i in range(N):
            t=i/SR; acc+=(rng.uniform(-1,1)-acc)*0.02
            out[i]=acc*1.6+0.012*math.sin(2*math.pi*100*t)
    elif kind=="changing":
        for i in range(N):
            t=i/SR; amp=0.015+0.05*(0.5+0.5*math.sin(2*math.pi*0.4*t))
            out[i]=rng.uniform(-1,1)*amp
    elif kind=="wind":
        acc=0.0
        for i in range(N):
            t=i/SR; acc+=(rng.uniform(-1,1)-acc)*0.005
            gust=0.5+0.5*math.sin(2*math.pi*0.23*t)*math.sin(2*math.pi*0.071*t+1.3)
            out[i]=acc*2.2*gust
    return out

def mix(a,b): return [x+y for x,y in zip(a,b)]
def to_wav_b64(samples):
    bio=io.BytesIO(); w=wave.open(bio,"wb"); w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR)
    w.writeframes(b"".join(struct.pack("<h", max(-32767,min(32767,int(s*32767)))) for s in samples)); w.close()
    return base64.b64encode(bio.getvalue()).decode()
def read_f32(data):
    pos=12; fmt=None; raw=None
    while pos+8<=len(data):
        cid=data[pos:pos+4]; size=struct.unpack("<I",data[pos+4:pos+8])[0]; body=data[pos+8:pos+8+size]
        if cid==b"fmt ": fmt=struct.unpack("<HHIIHH",body[:16])
        elif cid==b"data": raw=body
        pos+=8+size+(size&1)
    bits=fmt[5]
    if bits==32: vals=struct.unpack("<%df"%(len(raw)//4),raw)
    else: vals=[v/32768.0 for v in struct.unpack("<%dh"%(len(raw)//2),raw)]
    return list(vals)
def rms(x): return math.sqrt(sum(v*v for v in x)/max(1,len(x)))
def seg(x,segs): return [x[i] for a,b in segs for i in range(int(a*SR),int(b*SR))]
def call(b64,state):
    req=urllib.request.Request("http://127.0.0.1:8787/api/process",data=json.dumps({"audioBase64":b64,"ext":"wav","state":state}).encode(),headers={"Content-Type":"application/json"})
    return read_f32(base64.b64decode(json.load(urllib.request.urlopen(req,timeout=600))["audioBase64"]))

ISO={"master":True,"nrOn":True,"nrStrength":85,"gateOn":False,"clickOn":False,"humOn":False,
     "deessOn":False,"levOn":False,"eqOn":False,"loudOn":False,"satOn":False,"manualRegions":[],"roomTone":None,"nrProfile":None}
rng=random.Random(1234); clean=clean_speech(rng)
import sys
only = sys.argv[1] if len(sys.argv)>1 else None
cases={k:mix(clean,make_noise(k,rng)) for k in ["hiss","fan","changing","wind"]}
cases["clean"]=list(clean)
if only: cases={k:v for k,v in cases.items() if k==only}
for name,noisy in cases.items():
    b64=to_wav_b64(noisy)
    for mode in ["subtract","wiener","rnnoise"]:
        p=call(b64,{**ISO,"nrMode":mode})
        n=min(len(clean),len(p))
        go,gp=rms(seg(noisy[:n],GAPS)),rms(seg(p[:n],GAPS))
        sc,sp=rms(seg(clean[:n],SPEECH)),rms(seg(p[:n],SPEECH))
        err=rms([a-b for a,b in zip(seg(p[:n],SPEECH),seg(clean[:n],SPEECH))])
        snr=10*math.log10((sc**2)/max(err**2,1e-18))
        gr = 20*math.log10(go/max(gp,1e-9)) if go>1e-9 else float('nan')
        print(f"{name:8s} {mode:9s} gapRed={gr:6.2f}dB speechSNR={snr:6.2f}dB speechRMSchange={20*math.log10(sp/max(sc,1e-9)):+6.2f}dB")
