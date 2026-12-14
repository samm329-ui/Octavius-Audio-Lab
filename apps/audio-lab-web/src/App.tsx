import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { b64ToBlobUrl, extOf, fileToBase64, processAudio } from "./api";
import { EqSlider, Knob, LedToggle, PresetSelect, Segmented, VuMeter } from "./components";
import { levelMatchGain } from "./levelMatch";
import { BANDS, DEFAULT_STATE, FACTORY_PRESETS, type FxState, type PresetDef, type ProcessResult } from "./types";
import { Waveform } from "./Waveform";

const SETTINGS_KEY = "octavius-audio-lab.settings.v1";
const CUSTOM_KEY = "octavius-audio-lab.eqPresets.v1";
const THEME_KEY = "octavius-audio-lab.theme";

function loadSettings(): FxState {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    if (raw) return { ...DEFAULT_STATE, ...(JSON.parse(raw) as FxState) };
  } catch { /* ignore */ }
  return DEFAULT_STATE;
}
function loadCustom(): PresetDef[] {
  try { return JSON.parse(localStorage.getItem(CUSTOM_KEY) ?? "[]") as PresetDef[]; } catch { return []; }
}
function matchPreset(gains: number[], lowcut: boolean, all: PresetDef[]): string {
  const hit = all.find((p) => p.lowcut === lowcut && p.gains.every((g, i) => Math.abs(g - (gains[i] ?? 0)) < 0.01));
  return hit ? hit.value : "custom";
}

export default function App() {
  const [fx, setFx] = useState<FxState>(loadSettings);
  const [mode, setMode] = useState<"basic" | "advanced">("basic");
  const [view, setView] = useState<"wave" | "spec">("wave");
  const [file, setFile] = useState<File | null>(null);
  const [fileB64, setFileB64] = useState<string | null>(null);
  const [result, setResult] = useState<ProcessResult | null>(null);
  const [procUrl, setProcUrl] = useState<string | null>(null);
  const [origUrl, setOrigUrl] = useState<string | null>(null);
  const [playing, setPlaying] = useState(false);
  const [loop, setLoop] = useState(false);
  const [before, setBefore] = useState(false);
  const [zoom, setZoom] = useState(1);
  const [manual, setManual] = useState(false);
  const [pendingRegion, setPendingRegion] = useState<[number, number] | null>(null);
  const [status, setStatus] = useState("Loading sample…");
  const [error, setError] = useState<string | null>(null);
  const [processing, setProcessing] = useState(false);
  const [customPresets, setCustomPresets] = useState<PresetDef[]>(loadCustom);
  const [eqName, setEqName] = useState("");
  const [saveNote, setSaveNote] = useState("");
  const [guideOpen, setGuideOpen] = useState(false);
  const [supportOpen, setSupportOpen] = useState(false);
  const [dark, setDark] = useState(() => localStorage.getItem(THEME_KEY) === "dark");
  const [recording, setRecording] = useState(false);
  const [playFrac, setPlayFrac] = useState(0);
  const [past, setPast] = useState<FxState[]>([]);
  const [future, setFuture] = useState<FxState[]>([]);
  const [fileLabel, setFileLabel] = useState("Sample voice");

  const audioRef = useRef<HTMLAudioElement>(null);
  const vuLevel = useRef(0);
  const ppmRef = useRef<HTMLDivElement>(null);
  const analyserRef = useRef<AnalyserNode | null>(null);
  const fxRef = useRef(fx);
  fxRef.current = fx;
  const lastCommitted = useRef<FxState>(fx);
  const procToken = useRef(0);
  const recorderRef = useRef<MediaRecorder | null>(null);
  const recChunks = useRef<Blob[]>([]);

  const presets = useMemo(() => [...FACTORY_PRESETS, ...customPresets.map((p) => ({ ...p, name: `★ ${p.name}` }))], [customPresets]);
  const listeningProcessed = fx.master && !before;
  const listenUrl = listeningProcessed ? procUrl : origUrl;

  useEffect(() => {
    document.documentElement.dataset.theme = dark ? "dark" : "light";
    localStorage.setItem(THEME_KEY, dark ? "dark" : "light");
  }, [dark]);

  const patch = useCallback((p: Partial<FxState>) => setFx((prev) => ({ ...prev, ...p })), []);
  const patchGains = useCallback((gains: number[]) => {
    setFx((prev) => ({ ...prev, gains, preset: matchPreset(gains, prev.lowcut, [...FACTORY_PRESETS, ...customPresets]) }));
  }, [customPresets]);

  // history: snapshot pre-change state after a pause in editing
  useEffect(() => {
    const t = setTimeout(() => {
      if (JSON.stringify(fx) !== JSON.stringify(lastCommitted.current)) {
        setPast((p) => [...p.slice(-49), lastCommitted.current]);
        setFuture([]);
        lastCommitted.current = fx;
      }
    }, 800);
    return () => clearTimeout(t);
  }, [fx]);

  const undo = useCallback(() => {
    setPast((p) => {
      if (!p.length) return p;
      const prev = p[p.length - 1];
      setFuture((f) => [...f, fxRef.current]);
      lastCommitted.current = prev;
      setFx(prev);
      return p.slice(0, -1);
    });
  }, []);
  const redo = useCallback(() => {
    setFuture((f) => {
      if (!f.length) return f;
      const next = f[f.length - 1];
      setPast((p) => [...p, fxRef.current]);
      lastCommitted.current = next;
      setFx(next);
      return f.slice(0, -1);
    });
  }, []);

  const runProcess = useCallback(async (demo: boolean, b64: string | null, ext: string, state: FxState) => {
    const token = ++procToken.current;
    setProcessing(true);
    try {
      const res = await processAudio(demo ? { demo: true, state } : { audioBase64: b64 ?? undefined, ext, state });
      if (procToken.current !== token) return;
      setResult(res);
      setProcUrl((old) => { if (old) URL.revokeObjectURL(old); return b64ToBlobUrl(res.audioBase64); });
      setOrigUrl((old) => { if (old && !file) URL.revokeObjectURL(old); return file ? old : b64ToBlobUrl(res.origAudioBase64); });
      setError(null);
      const manualNote = state.manualRegions.length > 0
        ? ` · manual ${res.manualFilledRegions ?? 0}/${state.manualRegions.length} filled${(res.manualFilledRegions ?? 0) < state.manualRegions.length ? " (set room tone first)" : ""}`
        : "";
      setStatus(`Ready · ${res.durationSec.toFixed(1)}s · ${res.sampleRate / 1000} kHz · ${res.channels}ch · ${res.clicksRemoved} clicks removed · Loudness ${res.lufsBefore.toFixed(1)} → ${res.lufsAfter.toFixed(1)} LUFS · TP ${(res.truePeakDbExported ?? res.truePeakDbAfter ?? NaN).toFixed(1)} dBTP${manualNote}`);
    } catch (e) {
      if (procToken.current !== token) return;
      setError(e instanceof Error ? e.message : String(e));
      setStatus("Processing failed — is the Rust server running on port 8787?");
    } finally {
      if (procToken.current === token) setProcessing(false);
    }
  }, [file]);

  // initial demo + debounced reprocess on state/file change
  const firstRun = useRef(true);
  useEffect(() => {
    if (firstRun.current) {
      firstRun.current = false;
      void runProcess(true, null, "wav", fxRef.current);
      return;
    }
    const t = setTimeout(() => { void runProcess(!file, fileB64, file ? extOf(file.name) : "wav", fxRef.current); }, 550);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [fx, fileB64]);

  // audio source switching + level match (position preserved across swaps)
  const pendingSeek = useRef<number | null>(null);
  const resumePlay = useRef(false);
  useEffect(() => {
    const a = audioRef.current;
    if (!a || !listenUrl) return;
    if (a.src !== listenUrl) {
      pendingSeek.current = a.currentTime || 0;
      resumePlay.current = !a.paused;
      a.src = listenUrl;
    }
    a.volume = !listeningProcessed && result
      ? levelMatchGain(result.lufsBefore, result.lufsAfter, fx.match)
      : 1;
  }, [listenUrl, listeningProcessed, fx.match, result]);

  // analyser + VU/PPM loop
  useEffect(() => {
    let raf = 0;
    const tick = () => {
      const a = analyserRef.current;
      if (a && audioRef.current && !audioRef.current.paused) {
        const data = new Float32Array(a.fftSize);
        a.getFloatTimeDomainData(data);
        let rms = 0;
        for (const v of data) rms += v * v;
        rms = Math.sqrt(rms / data.length);
        vuLevel.current = Math.min(1, rms * 2.4);
        if (ppmRef.current) ppmRef.current.style.transform = `scaleX(${Math.min(1, rms * 3.2)})`;
      } else {
        vuLevel.current *= 0.92;
        if (ppmRef.current) ppmRef.current.style.transform = `scaleX(${vuLevel.current * 0.7})`;
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, []);

  const ensureAnalyser = () => {
    if (analyserRef.current || !audioRef.current) return;
    try {
      const ctx = new AudioContext();
      const src = ctx.createMediaElementSource(audioRef.current);
      const an = ctx.createAnalyser();
      an.fftSize = 1024;
      src.connect(an); an.connect(ctx.destination);
      analyserRef.current = an;
    } catch { /* playback still works without metering */ }
  };

  const togglePlay = async () => {
    const a = audioRef.current;
    if (!a) return;
    ensureAnalyser();
    if (a.paused) { try { await a.play(); } catch { /* needs user gesture/source */ } }
    else a.pause();
  };

  const pickFile = async (f: File) => {
    setError(null);
    setFile(f);
    setFileLabel(f.name.replace(/\.[^.]+$/, ""));
    setOrigUrl((old) => { if (old) URL.revokeObjectURL(old); return URL.createObjectURL(f); });
    try { setFileB64(await fileToBase64(f)); } catch { setError("Could not read that file."); }
    setStatus(`Loaded ${f.name} — processing…`);
  };

  const toggleRecord = async () => {
    if (recording) { recorderRef.current?.stop(); return; }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const rec = new MediaRecorder(stream);
      recChunks.current = [];
      rec.ondataavailable = (e) => { if (e.data.size) recChunks.current.push(e.data); };
      rec.onstop = async () => {
        stream.getTracks().forEach((t) => t.stop());
        setRecording(false);
        const blob = new Blob(recChunks.current, { type: rec.mimeType || "audio/webm" });
        const f = new File([blob], `recording.${(rec.mimeType.split("/")[1] ?? "webm").split(";")[0]}`, { type: blob.type });
        await pickFile(f);
      };
      recorderRef.current = rec;
      rec.start();
      setRecording(true);
      setStatus("Recording raw audio (browser noise filters off). Press Stop when done.");
    } catch {
      setError("Microphone access was denied or unavailable in this browser context.");
    }
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement;
      const typing = ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName);
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") { e.preventDefault(); if (e.shiftKey) redo(); else undo(); return; }
      if (typing) return;
      if (e.code === "Space" && t.tagName !== "BUTTON") { e.preventDefault(); void togglePlay(); }
      if (e.key.toLowerCase() === "b") patch({ master: !fxRef.current.master });
      if (e.key === "Escape" && manual) setManual(false);
      if (e.key === "+" || e.key === "=") setZoom((z) => Math.min(16, z * 2));
      if (e.key === "-") setZoom((z) => Math.max(1, z / 2));
      if (e.key === "0") setZoom(1);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [undo, redo, manual, patch]);

  useEffect(() => {
    const prevent = (e: DragEvent) => e.preventDefault();
    const onDrop = (e: DragEvent) => {
      e.preventDefault();
      const f = e.dataTransfer?.files?.[0];
      if (f) void pickFile(f);
    };
    window.addEventListener("dragover", prevent);
    window.addEventListener("drop", onDrop);
    return () => { window.removeEventListener("dragover", prevent); window.removeEventListener("drop", onDrop); };
  }, []);

  const applyPreset = (value: string) => {
    const def = presets.find((p) => p.value === value);
    if (!def) return;
    patch({ preset: value, gains: [...def.gains], lowcut: def.lowcut, warmth: 0, clarity: 0, air: 0 });
  };

  const saveCustomPreset = () => {
    const name = eqName.trim();
    if (!name) return;
    const next: PresetDef[] = [...customPresets.filter((p) => p.name !== name), { value: `c:${name}`, name, gains: [...fx.gains], lowcut: fx.lowcut }];
    setCustomPresets(next);
    localStorage.setItem(CUSTOM_KEY, JSON.stringify(next));
    patch({ preset: `c:${name}` });
    setEqName("");
    setSaveNote(`Saved preset “★ ${name}”.`);
  };

  const downloadName = `${fileLabel || "voice"}-Cleaned.wav`;
  const duration = result?.durationSec ?? audioRef.current?.duration ?? 0;

  return (
    <div className={`wrap${mode === "advanced" ? " mode-advanced" : ""}`}>
      <header>
        <div className="hdr-left">
          <h1 className="clean">clean</h1>
          <div className="seg" role="group" aria-label="Basic or advanced controls">
            <button type="button" className="segbtn" aria-pressed={mode === "basic"} title="The essentials: noise, voice preset, loudness" onClick={() => setMode("basic")}>Basic</button>
            <button type="button" className="segbtn" aria-pressed={mode === "advanced"} title="Every control: 10-band EQ, saturation, sensitivity…" onClick={() => setMode("advanced")}>Advanced</button>
          </div>
        </div>
        <div className="hdr-right">
          <button type="button" className="mini" onClick={() => setGuideOpen(true)}>Guide</button>
          <button type="button" className="mini" onClick={() => setSupportOpen(true)}>♡ Support</button>
          <button type="button" className="mini" aria-label="Switch light or dark" title="Light / dark" onClick={() => setDark(!dark)}>☀ {dark ? "Light" : "Dark"}</button>
          <div className="unitlab">Voice cleanup unit · Model C-01<br />by Octavius</div>
        </div>
      </header>

      <section className="screenpanel" aria-label="Player">
        <div className="screenkeys">
          {mode === "advanced" ? (
            <div className="seg viewselt" role="group" aria-label="Waveform or spectrum">
              <button type="button" className="segbtn" aria-pressed={view === "wave"} title="Show the waveform" onClick={() => setView("wave")}>Waveform</button>
              <button type="button" className="segbtn" aria-pressed={view === "spec"} title="Show frequencies over time (spectrogram)" onClick={() => setView("spec")}>Spectrum</button>
            </div>
          ) : <span />}
          <div className="zoomkeys">
            <span className="sklab">Zoom</span>
            <button type="button" className="mini" aria-label="Zoom out" onClick={() => setZoom((z) => Math.max(1, z / 2))}>−</button>
            <span className="zoomlev">{zoom}×</span>
            <button type="button" className="mini" aria-label="Zoom in" title="Zoom in (+) · scroll sideways to move" onClick={() => setZoom((z) => Math.min(16, z * 2))}>+</button>
            <button type="button" className="mini" title="Show the whole file (0)" onClick={() => setZoom(1)}>Fit</button>
          </div>
        </div>
        <div className="screenrow">
          <div className={`lcd${before || !fx.master ? " grey" : ""}`}>
            <Waveform
              peaks={fx.audition === "residual" && !before && result?.residualPeaks ? result.residualPeaks : (result?.peaks ?? [])}
              origPeaks={result?.origPeaks ?? []} spectrum={result?.spectrum ?? []}
              spectrogram={result?.spectrogram ?? null} clicks={result?.clicks ?? []}
              view={view} zoom={zoom} playFrac={playFrac} duration={duration || 3}
              grey={before || !fx.master} manualMode={manual}
              regions={pendingRegion ? [...fx.manualRegions, pendingRegion] : fx.manualRegions}
              onSeekFrac={(f) => { const a = audioRef.current; if (a && a.duration) a.currentTime = f * a.duration; setPlayFrac(f); }}
              onRegion={(r) => setPendingRegion(r)}
              onRemoveRegion={(i) => {
                if (i < fx.manualRegions.length) patch({ manualRegions: fx.manualRegions.filter((_, j) => j !== i) });
                else setPendingRegion(null);
              }}
            />
          </div>
          <div className="meters">
            <div className="vuwrap"><VuMeter levelRef={vuLevel} /></div>
            <div className="ppmtrack" aria-hidden="true"><div ref={ppmRef} className="ppmfill" /></div>
            <div className="outlab">
              <span>Output</span>
              <span>{result ? `${result.lufsAfter.toFixed(1)} LUFS` : "-- LUFS"}</span>
              <span className={(result?.peakDbAfter ?? -99) >= -0.05 ? "peakred" : ""}>{result ? `${result.peakDbAfter.toFixed(1)} dB` : "-- dB"}</span>
            </div>
            <div className="outlab" title="True peak of the exported file (inter-sample), measured after encode/decode">
              <span>True peak</span>
              <span>{result?.truePeakDbExported != null ? `${result.truePeakDbExported.toFixed(1)} dBTP` : "-- dBTP"}</span>
            </div>
          </div>
        </div>
        <audio
          ref={audioRef} loop={loop} preload="auto"
          onPlay={() => setPlaying(true)} onPause={() => setPlaying(false)}
          onTimeUpdate={(e) => { const a = e.currentTarget; if (a.duration) setPlayFrac(a.currentTime / a.duration); }}
          onLoadedMetadata={(e) => {
            const a = e.currentTarget;
            if (pendingSeek.current !== null && a.duration) {
              a.currentTime = Math.min(pendingSeek.current, Math.max(0, a.duration - 0.05));
              pendingSeek.current = null;
              if (resumePlay.current) { resumePlay.current = false; void a.play().catch(() => undefined); }
            }
            if (a.duration) setPlayFrac(a.currentTime / a.duration);
          }}
        />
        <div className="transport">
          <button type="button" className="key sq play" aria-label={playing ? "Pause" : "Play"} onClick={() => void togglePlay()}>{playing ? "❚❚" : "▶"}</button>
          <button type="button" className="key sq" aria-label="Stop" onClick={() => { const a = audioRef.current; if (a) { a.pause(); a.currentTime = 0; } }}>■</button>
          <button type="button" className="key" aria-pressed={loop} title="Loop: start again from the beginning when playback ends" onClick={() => setLoop(!loop)}>↺ Loop</button>
          <button type="button" className="key" aria-checked={fx.master} role="switch" title="Effects on/off: quick before/after (shortcut B)" onClick={() => patch({ master: !fx.master })}>{fx.master ? "✕ Effects ON" : "Effects OFF"}</button>
          <button type="button" className="key sq" aria-label="Undo" title="Undo (Ctrl/Cmd+Z)" disabled={!past.length} onClick={undo}>↶</button>
          <button type="button" className="key sq" aria-label="Redo" title="Redo (Shift+Ctrl/Cmd+Z)" disabled={!future.length} onClick={redo}>↷</button>
          <button type="button" className="key" aria-pressed={manual} title="Manual clean: remove a sound the automatic cleanup missed" onClick={() => setManual(!manual)}>✎ Manual clean</button>
          <span className="spacer" />
          <button type="button" className="key" title="Record from your microphone" onClick={() => void toggleRecord()}>
            <span className={`recdot${recording ? " recording" : ""}`} />{recording ? "Stop" : "Rec"}
          </button>
          <label className="key" style={{ cursor: "pointer" }} title="Load a recording or video">
            Open file
            <input type="file" accept="audio/*,video/*,.wav,.mp3,.m4a,.flac,.ogg" hidden onChange={(e) => { const f = e.target.files?.[0]; if (f) void pickFile(f); e.target.value = ""; }} />
          </label>
        </div>
        <div className="statusline" role="status" aria-live="polite">
          {processing ? "Processing… " : ""}{error ? <span className="err">{error}</span> : status}
        </div>
        <div className="hintline">
          {file ? `${file.name}` : "Sample voice"} — Drop an audio or video file anywhere (WAV, MP3, M4A, MP4, MOV)
        </div>
      </section>

      {manual && (
        <section className="mchelp" aria-label="Manual clean help">
          <h3>Manual clean</h3>
          <p>For a sound the automatic cleanup missed: a mouth click, a tap, a cough, a phone buzz.</p>
          <ol>
            <li><b>Find it:</b> press the <b>zoom +</b> key above the screen (top right). A click shows as a thin spike (or a vertical line in Spectrum).</li>
            <li><b>Drag across it</b> on the screen. That part is replaced with the room's own silence.</li>
            <li><b>Play to check.</b> Click a marked (red striped) part to remove it, or press Undo.</li>
          </ol>
          <div className="row">
            <Segmented ariaLabel="Before or after" value={before ? "before" : "after"}
              options={[{ label: "Before", value: "before" }, { label: "After", value: "after" }]}
              onChange={(v) => setBefore(v === "before")} />
            <button type="button" className="mini" aria-pressed={fx.match} onClick={() => patch({ match: !fx.match })}>Before level-match</button>
            <span className="note">
              {pendingRegion
                ? `Selected ${pendingRegion[0].toFixed(1)}–${pendingRegion[1].toFixed(1)}s — `
                : "Drag on the waveform to select a region. "}
              {fx.roomTone
                ? `Room tone set (${fx.roomTone[0].toFixed(1)}–${fx.roomTone[1].toFixed(1)}s). `
                : "No room tone set — replacements will not be filled. "}
              {fx.manualRegions.length} region(s) queued for replacement.
            </span>
            <button type="button" className="mini" disabled={!pendingRegion} onClick={() => { if (pendingRegion) { patch({ roomTone: pendingRegion }); setPendingRegion(null); } }}>Set Room Tone</button>
            <button type="button" className="mini" disabled={!pendingRegion} onClick={() => { if (pendingRegion) { patch({ nrProfile: { start: pendingRegion[0], end: pendingRegion[1], sampleRate: result?.sampleRate ?? 48000, channels: result?.channels ?? 1 } }); setPendingRegion(null); } }}>Set Noise Profile</button>
            <button type="button" className="mini" disabled={!pendingRegion || !fx.roomTone} onClick={() => { if (pendingRegion) { patch({ manualRegions: [...fx.manualRegions, pendingRegion] }); setPendingRegion(null); } }}>Replace with Room Tone</button>
            <button type="button" className="mini" onClick={() => patch({ manualRegions: [] })}>Clear marks</button>
            <button type="button" className="key" onClick={() => setManual(false)}>Done</button>
          </div>
        </section>
      )}

      {mode === "basic" ? (
        <section className="panel easy" aria-label="Basic controls">
          <div className="ecell">
            <LedToggle label="Noise" on={fx.nrOn} onChange={(v) => patch({ nrOn: v })} />
            <Knob label="Strength" value={fx.nrStrength} min={0} max={100} def={85}
              format={(v) => `${Math.round(v)}%`} onChange={(v) => patch({ nrStrength: v })} />
          </div>
          <div className="ecell">
            <div className="sublab">Voice</div>
            <PresetSelect presets={presets} value={fx.preset} onChange={applyPreset} />
            <div className="leds">
              <LedToggle label="Clicks" on={fx.clickOn} onChange={(v) => patch({ clickOn: v })} />
              <LedToggle label="De-esser" on={fx.deessOn} onChange={(v) => patch({ deessOn: v })} />
              <LedToggle label="Leveler" on={fx.levOn} onChange={(v) => patch({ levOn: v })} />
            </div>
          </div>
          <div className="ecell">
            <div className="sublab">Loudness</div>
            <Segmented ariaLabel="Loudness target" value={fx.loudTarget}
              options={[{ label: "−14 LUFS", sub: "YouTube · Reels", value: -14 }, { label: "−16 LUFS", sub: "Podcast", value: -16 }]}
              onChange={(v) => patch({ loudTarget: v, loudOn: true })} />
            <p className="note">YouTube, Instagram or podcast level</p>
          </div>
          <div className="ecell dl">
            <button type="button" className="dlbtn" disabled={!procUrl || processing}
              onClick={() => { if (procUrl) { const a = document.createElement("a"); a.href = procUrl; a.download = downloadName; a.click(); } }}>
              download wav
            </button>
            <p className="dlname">{procUrl ? downloadName : ""}</p>
          </div>
        </section>
      ) : (
        <section className="panel rack" aria-label="Advanced controls">
          <div className="rackcol">
            <div className="colhead"><h2>cleanup</h2><span>01</span></div>
            <div className="knobboxes">
              <div className="knobbox">
                <LedToggle label="Noise" on={fx.nrOn} onChange={(v) => patch({ nrOn: v })} />
                <Knob label="Strength" small value={fx.nrStrength} min={0} max={100} def={85}
                  format={(v) => `${Math.round(v)}%`} onChange={(v) => patch({ nrStrength: v })} />
                <Segmented ariaLabel="Noise reduction algorithm" value={fx.nrMode}
                  options={[{ label: "Subtract", value: "subtract" }, { label: "Wiener", value: "wiener" }, { label: "RNNoise", value: "rnnoise" }]}
                  onChange={(v) => patch({ nrMode: v })} />
                <div className="switchrow">
                  <button type="button" className="mini" disabled={!pendingRegion}
                    title="Use the region selected in Manual Clean as the noise profile"
                    onClick={() => { if (pendingRegion) { patch({ nrProfile: { start: pendingRegion[0], end: pendingRegion[1], sampleRate: result?.sampleRate ?? 48000, channels: result?.channels ?? 1 } }); setPendingRegion(null); } }}>
                    Learn Noise Profile
                  </button>
                  <button type="button" className="mini" onClick={() => patch({ nrProfile: null })}>Automatic</button>
                </div>
                <p className="note" role="status">
                  Profile: {result?.nrProfileSource ?? "auto"}
                  {result?.nrProfileDurationSec ? ` · ${(result.nrProfileDurationSec).toFixed(1)}s` : ""}
                  {result?.nrReductionDb != null ? ` · −${result.nrReductionDb.toFixed(1)} dB in profile range` : ""}
                  {result?.speechLeakageDb != null ? ` · speech leak ${result.speechLeakageDb.toFixed(1)} dB` : ""}
                  {!pendingRegion ? " · drag a noise-only region in Manual Clean to learn manually" : ""}
                </p>
                {result?.nrProfileSpectrumDb?.length ? <ProfileSpark data={result.nrProfileSpectrumDb} /> : null}
              </div>
              <div className="knobbox">
                <LedToggle label="Clicks" on={fx.clickOn} onChange={(v) => patch({ clickOn: v })} />
                <Knob label="Sensitivity" small value={fx.clickSens} min={0} max={100} def={50}
                  format={(v) => `${Math.round(v)}%`} onChange={(v) => patch({ clickSens: v })} />
                <Segmented ariaLabel="Click size" value={fx.clickLarge ? "large" : "small"}
                  options={[{ label: "Small", value: "small" }, { label: "Large", value: "large" }]}
                  onChange={(v) => patch({ clickLarge: v === "large" })} />
              </div>
            </div>
            <div className="leds">
              <LedToggle label="De-esser" on={fx.deessOn} onChange={(v) => patch({ deessOn: v })} />
              <LedToggle label="Leveler" on={fx.levOn} onChange={(v) => patch({ levOn: v })} />
              <LedToggle label="Hum" on={fx.humOn} onChange={(v) => patch({ humOn: v })} />
              <LedToggle label="Gate" on={fx.gateOn} onChange={(v) => patch({ gateOn: v })} />
            </div>
            <div className="finish">
              <div className="sublab">Loudness</div>
              <Segmented ariaLabel="Loudness target" value={fx.loudTarget}
                options={[{ label: "−14 LUFS", sub: "YouTube · Reels", value: -14 }, { label: "−16 LUFS", sub: "Podcast", value: -16 }]}
                onChange={(v) => patch({ loudTarget: v, loudOn: true })} />
              <div className="switchrow">
                <span className="lab">Audition</span>
                <Segmented ariaLabel="Audition" value={before ? "original" : fx.audition}
                  options={[{ label: "Original", value: "original" }, { label: "Cleaned", value: "cleaned" }, { label: "Residual", value: "residual" }]}
                  onChange={(v) => {
                    if (v === "original") setBefore(true);
                    else { setBefore(false); patch({ audition: v }); }
                  }} />
              </div>
              <div className="switchrow">
                <span className="lab">Hum filter</span>
                <Segmented ariaLabel="Hum frequency" value={fx.humHz}
                  options={[{ label: "50 Hz", value: 50 }, { label: "60 Hz", value: 60 }]}
                  onChange={(v) => patch({ humHz: v })} />
              </div>
            </div>
          </div>

          <div className="rackcol">
            <div className="colhead"><h2>voice eq</h2><span>02</span></div>
            <div className="fxcard">
              <LedToggle label="Equalizer" on={fx.eqOn} onChange={(v) => patch({ eqOn: v })} />
              <div className="sublab">EQ preset · click to choose</div>
              <PresetSelect presets={presets} value={fx.preset} onChange={applyPreset} />
              <div className="lcrow">
                <button type="button" className="mini" aria-pressed={fx.lowcut} title="Cut rumble below 80 Hz" onClick={() => { const lc = !fx.lowcut; patch({ lowcut: lc, preset: matchPreset(fx.gains, lc, presets) }); }}>
                  <span className={`leddot${fx.lowcut ? "" : ""}`} style={fx.lowcut ? { background: "var(--led)", boxShadow: "0 0 8px var(--led)" } : undefined} /> Low cut
                </button>
              </div>
              <EqCurve gains={fx.gains} spectrum={result?.spectrum ?? []} />
              <div className="speclegend"><span><i className="sw before" />before</span><span><i className="sw after" />after</span><span>line = eq</span></div>
              <div className="knobs">
                <Knob label="Warmth" small value={fx.warmth} min={-6} max={6} def={0} format={(v) => `${v > 0 ? "+" : ""}${Math.round(v * 10) / 10} dB`} onChange={(v) => patch({ warmth: v })} />
                <Knob label="Clarity" small value={fx.clarity} min={-6} max={6} def={0} format={(v) => `${v > 0 ? "+" : ""}${Math.round(v * 10) / 10} dB`} onChange={(v) => patch({ clarity: v })} />
                <Knob label="Air" small value={fx.air} min={-6} max={6} def={0} format={(v) => `${v > 0 ? "+" : ""}${Math.round(v * 10) / 10} dB`} onChange={(v) => patch({ air: v })} />
              </div>
              <div className={`satrow${fx.satOn ? "" : " dimmed"}`}>
                <LedToggle label="Saturation" on={fx.satOn} onChange={(v) => patch({ satOn: v })} />
                <Knob label="Drive" small value={fx.satAmt} min={0} max={100} def={35} format={(v) => `${Math.round(v)}%`} onChange={(v) => patch({ satAmt: v })} />
                <span className="note">Tape warmth — keep it low for speech (20–40%).</span>
              </div>
            </div>
          </div>

          <div className="rackcol">
            <div className="colhead"><h2>10-band eq</h2><span>03</span></div>
            <div className="fxcard">
              <div className="geq" role="group" aria-label="10-band equalizer">
                {BANDS.map((f, i) => (
                  <EqSlider key={f} freq={f >= 1000 ? `${f / 1000}k` : String(f)} value={fx.gains[i] ?? 0}
                    onChange={(v) => { const g = [...fx.gains]; g[i] = v; patchGains(g); }} />
                ))}
              </div>
              <div className="eqsave">
                <input type="text" value={eqName} maxLength={24} placeholder="Preset name" aria-label="Preset name"
                  onChange={(e) => setEqName(e.target.value)} />
                <button type="button" className="mini" onClick={saveCustomPreset}>Save</button>
                {fx.preset.startsWith("c:") && (
                  <button type="button" className="mini" onClick={() => {
                    const next = customPresets.filter((p) => p.value !== fx.preset);
                    setCustomPresets(next); localStorage.setItem(CUSTOM_KEY, JSON.stringify(next));
                    patch({ preset: "custom" });
                  }}>Delete</button>
                )}
              </div>
            </div>
            <div className="exportbox">
              <button type="button" className="dlbtn" disabled={!procUrl || processing}
                onClick={() => { if (procUrl) { const a = document.createElement("a"); a.href = procUrl; a.download = downloadName; a.click(); } }}>
                download wav
              </button>
              <p className="dlname">{procUrl ? downloadName : ""}</p>
              <div className="savebar">
                <button type="button" className="mini" onClick={() => { localStorage.setItem(SETTINGS_KEY, JSON.stringify(fx)); setSaveNote("Saved. These settings will load next time."); }}>Save my settings</button>
                <button type="button" className="mini" onClick={() => { localStorage.removeItem(SETTINGS_KEY); setFx(DEFAULT_STATE); lastCommitted.current = DEFAULT_STATE; setSaveNote("Back to factory settings."); }}>Default</button>
              </div>
              <p className="note" role="status">{saveNote}</p>
            </div>
          </div>
        </section>
      )}

      <p className="hintline">
        <kbd>Space</kbd> = play/pause · <kbd>B</kbd> = effects on/off · <kbd>Ctrl/⌘+Z</kbd> = undo · click the screen to move the playhead · drag knobs up/down, double-click to reset
      </p>

      <footer className="foot">
        <span>Your audio and video are processed on your computer and never uploaded.</span>
        <button type="button" className="mini" onClick={() => setSupportOpen(true)}>Support ♥</button>
        <span>© Octavius Audio Lab</span>
      </footer>

      {guideOpen && (
        <div className="overlay" role="dialog" aria-modal="true" aria-label="User guide" onClick={() => setGuideOpen(false)}>
          <div className="dialog" onClick={(e) => e.stopPropagation()}>
            <h2>Clean your first recording in four steps</h2>
            <ol>
              <li><b>Open your recording.</b> Press Open file, or drop a file anywhere on the page. WAV, MP3, M4A, MP4 and MOV work — audio is extracted from video automatically. Or press Rec to record from your microphone.</li>
              <li><b>Wait a moment, then listen.</b> Noise, clicks and hum are removed, the voice is balanced and loudness is set automatically. Press Play (or <kbd>Space</kbd>).</li>
              <li><b>Compare before and after.</b> Press Effects (or <kbd>B</kbd>) while it plays to hear the original at matched level.</li>
              <li><b>Choose a sound and download.</b> Pick a Voice preset and a Loudness target, then press download wav.</li>
            </ol>
            <p><b>Basic</b> shows only what most people need. <b>Advanced</b> opens every control plus the Spectrum view. <b>Your audio never leaves your computer</b> — processing runs in the local Rust core.</p>
            <button type="button" className="key" onClick={() => setGuideOpen(false)}>Close</button>
          </div>
        </div>
      )}
      {supportOpen && (
        <div className="overlay" role="dialog" aria-modal="true" aria-label="Support" onClick={() => setSupportOpen(false)}>
          <div className="dialog" onClick={(e) => e.stopPropagation()}>
            <h2>Support Octavius Audio Lab</h2>
            <p>This is a local-first tool: recordings are processed on your own computer by the Rust core and are never uploaded.</p>
            <p>If something sounds wrong, try lowering Noise Strength first — if the voice turns watery, back it off. Check the output level against −14 LUFS (social) or −16 LUFS (podcast).</p>
            <button type="button" className="key" onClick={() => setSupportOpen(false)}>Close</button>
          </div>
        </div>
      )}
    </div>
  );
}

/** Learned noise-profile spectrum sparkline (dB, log-frequency). */
function ProfileSpark({ data }: { data: number[] }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const cv = ref.current; if (!cv) return;
    const ctx = cv.getContext("2d"); if (!ctx) return;
    const W = cv.width, H = cv.height;
    ctx.clearRect(0, 0, W, H);
    ctx.strokeStyle = "rgba(150,90,20,.9)"; ctx.lineWidth = 1.6;
    ctx.beginPath();
    data.forEach((db, i) => {
      const x = (i / Math.max(1, data.length - 1)) * W;
      const y = H - 3 - ((Math.max(-72, Math.min(0, db)) + 72) / 72) * (H - 8);
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    });
    ctx.stroke();
    ctx.fillStyle = "rgba(120,90,40,.75)"; ctx.font = "8px ui-monospace, monospace";
    ctx.fillText("learned noise spectrum", 2, 9);
  }, [data]);
  return <canvas ref={ref} width={220} height={44} style={{ width: "100%", height: 44 }} role="img" aria-label="Learned noise profile spectrum" />;
}

/** EQ response curve (RBJ peaking magnitude, summed in dB) over the spectrum. */
function EqCurve({ gains, spectrum }: { gains: number[]; spectrum: number[] }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const cv = ref.current; if (!cv) return;
    const ctx = cv.getContext("2d"); if (!ctx) return;
    const W = cv.width, H = cv.height;
    ctx.fillStyle = "#17130f"; ctx.fillRect(0, 0, W, H);
    ctx.strokeStyle = "rgba(255,255,255,.14)";
    for (let i = 1; i < 4; i++) { ctx.beginPath(); ctx.moveTo(0, (H / 4) * i); ctx.lineTo(W, (H / 4) * i); ctx.stroke(); }
    ctx.fillStyle = "rgba(255,255,255,.6)"; ctx.font = "10px ui-monospace, monospace";
    ctx.fillText("+12", 4, 14); ctx.fillText("-12", 4, H - 6);
    if (spectrum.length) {
      ctx.strokeStyle = "rgba(200,195,185,.85)"; ctx.lineWidth = 1.4;
      ctx.beginPath();
      spectrum.forEach((db, i) => {
        const x = (i / (spectrum.length - 1)) * W;
        const y = H - 6 - ((Math.max(-72, Math.min(0, db)) + 72) / 72) * (H - 14);
        const yy = Math.max(2, Math.min(H - 2, y));
        if (i === 0) ctx.moveTo(x, yy); else ctx.lineTo(x, yy);
      });
      ctx.stroke();
    }
    const magDb = (freq: number) => gains.reduce((acc, g, i) => {
      if (!g) return acc;
      const sr = 48000, f0 = BANDS[i], w0 = (2 * Math.PI * f0) / sr, alpha = Math.sin(w0) / (2 * 1.41);
      const A = Math.pow(10, g / 40);
      const b = [1 + alpha * A, -2 * Math.cos(w0), 1 - alpha * A];
      const a = [1 + alpha / A, -2 * Math.cos(w0), 1 - alpha / A];
      const w = (2 * Math.PI * freq) / sr;
      const num = b[0] + b[1] * Math.cos(w) + b[2] * Math.cos(2 * w);
      const den = a[0] + a[1] * Math.cos(w) + a[2] * Math.cos(2 * w);
      void num; void den;
      // proper magnitude via complex arithmetic
      const c = Math.cos(w), s = Math.sin(w);
      const nr = b[0] + b[1] * c + b[2] * (2 * c * c - 1);
      const ni = -b[1] * s - b[2] * 2 * s * c;
      const dr = a[0] + a[1] * c + a[2] * (2 * c * c - 1);
      const di = -a[1] * s - a[2] * 2 * s * c;
      const mag = Math.sqrt(nr * nr + ni * ni) / Math.max(1e-9, Math.sqrt(dr * dr + di * di));
      return acc + 20 * Math.log10(Math.max(1e-6, mag));
    }, 0);
    ctx.strokeStyle = "#ffffff"; ctx.lineWidth = 2.2;
    ctx.beginPath();
    for (let x = 0; x <= W; x += 4) {
      const f = 20 * Math.pow(1000, x / W);
      const y = H / 2 - (magDb(f) / 12) * (H / 2);
      if (x === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    }
    ctx.stroke();
  }, [gains, spectrum]);
  return <canvas ref={ref} width={520} height={120} className="eqcurve" role="img" aria-label="EQ response curve with the voice spectrum behind it" />;
}
