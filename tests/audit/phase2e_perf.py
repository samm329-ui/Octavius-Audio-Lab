#!/usr/bin/env python3
"""Phase 2E §5 performance: wall time of server calls (wiener iso, rnnoise iso,
full wiener, full rnnoise) x2 each on the 26.7 s stereo MP3, plus server
process peak working set read via PowerShell after the calls."""
import base64, glob, json, subprocess, time, urllib.request

mp3 = glob.glob(r"C:\Users\jishu\Downloads\Recording noise-free vocals in Times Square *.mp3")[0]
b64 = base64.b64encode(open(mp3,"rb").read()).decode()
DUR_MIN = 1281742/48000/60.0
ISO={"master":True,"nrOn":True,"nrStrength":85,"gateOn":False,"clickOn":False,"humOn":False,"deessOn":False,
 "levOn":False,"eqOn":False,"loudOn":False,"satOn":False,"manualRegions":[],"roomTone":None,"nrProfile":None}
FULL={"master":True,"nrOn":True,"nrStrength":85,"gateOn":True,"clickOn":True,"clickSens":50,"clickLarge":True,
 "humOn":True,"humHz":50,"deessOn":True,"levOn":True,"eqOn":True,"lowcut":True,"preset":"natural",
 "gains":[0,0,0,-1.5,-0.5,0,0,0,0,0],"warmth":0,"clarity":0,"air":0,"satOn":False,"satAmt":35,
 "loudOn":True,"loudTarget":-14,"manualRegions":[],"roomTone":None,"nrProfile":None}
configs=[("wiener-iso (NR only)",{**ISO,"nrMode":"wiener"}),
         ("rnnoise-iso (NR only)",{**ISO,"nrMode":"rnnoise"}),
         ("full-wiener (Candidate C)",{**FULL,"nrMode":"wiener"}),
         ("full-rnnoise (Candidate C)",{**FULL,"nrMode":"rnnoise"})]
out={}
for label,st in configs:
    times=[]
    for i in range(2):
        req=urllib.request.Request("http://127.0.0.1:8787/api/process",
            data=json.dumps({"audioBase64":b64,"ext":"mp3","state":st}).encode(),
            headers={"Content-Type":"application/json"})
        t0=time.time(); r=json.load(urllib.request.urlopen(req,timeout=900)); dt=time.time()-t0
        times.append(round(dt*1000)); print(f"{label} run{i+1}: {dt*1000:.0f} ms  LUFS={r.get('lufsAfter')}")
    out[label]={"wallMsRuns":times,"secPerMinuteInput":round(min(times)/1000/DUR_MIN,2)}
# peak working set of the (long-lived) server process after these calls
ps = subprocess.run(["powershell","-NoProfile","-Command",
  "(Get-Process octavius-audio-lab-server).PeakWorkingSet64"], capture_output=True, text=True)
peak = int(ps.stdout.strip() or 0)
out["serverPeakWorkingSetMiB"] = round(peak/1048576,1)
print("server PeakWorkingSet64 MiB:", out["serverPeakWorkingSetMiB"])
json.dump(out, open(r"D:\Octavius Audio Lab\tests\audit\listening-phase2e\perf.json","w"), indent=1)
print(json.dumps(out,indent=1))
