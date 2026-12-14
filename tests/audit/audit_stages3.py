import base64, glob, json, math, struct, urllib.request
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

mp3=glob.glob(r"C:\Users\jishu\Downloads\Recording noise-free vocals in Times Square *.mp3")[0]
b64=base64.b64encode(open(mp3,"rb").read()).decode()
def meas(label, st):
    req=urllib.request.Request("http://127.0.0.1:8787/api/process",data=json.dumps({"audioBase64":b64,"ext":"mp3","state":st}).encode(),headers={"Content-Type":"application/json"})
    r=json.load(urllib.request.urlopen(req,timeout=900))
    sr,x=read_wav_bytes(base64.b64decode(r["audioBase64"])); mono=x.mean(axis=1)
    n=int(0.5*sr); wr=[db(rms(mono[s:s+n])) for s in range(0,len(mono)-n+1,n)]
    print(f"{label:34s} overall={db(rms(mono)):6.1f} quiet21s={wr[42]:6.1f} quiet21.0-21.1={db(rms(mono[int(21*sr):int(21.1*sr)])):.1f} quiet21.4-21.5={db(rms(mono[int(21.4*sr):int(21.5*sr)])):.1f}")

base={"master":True,"nrOn":True,"nrStrength":85,"gateOn":False,"clickOn":False,"deessOn":False,"levOn":False,"eqOn":False,"loudOn":False,"satOn":False,"manualRegions":[],"roomTone":None,"nrProfile":None}
meas("wiener iso", {**base,"nrMode":"wiener","humOn":False})
meas("wiener iso +hum", {**base,"nrMode":"wiener","humOn":True,"humHz":50})
meas("rnnoise iso +hum", {**base,"nrMode":"rnnoise","humOn":True,"humHz":50})
meas("rnnoise iso (no hum)", {**base,"nrMode":"rnnoise","humOn":False})
