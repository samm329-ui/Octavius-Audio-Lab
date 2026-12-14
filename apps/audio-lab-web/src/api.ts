import type { FxState, ProcessResult } from "./types";

export const API_BASE = "http://127.0.0.1:8787";

export async function processAudio(payload: {
  demo?: boolean;
  audioBase64?: string;
  ext?: string;
  state: FxState;
}): Promise<ProcessResult> {
  const res = await fetch(`${API_BASE}/api/process`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  const data = (await res.json()) as ProcessResult & { error?: string };
  if (!res.ok || !data.ok) throw new Error(data.error ?? `server ${res.status}`);
  return data;
}

export function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader();
    r.onerror = () => reject(new Error("read failed"));
    r.onload = () => {
      const s = String(r.result ?? "");
      resolve(s.includes(",") ? s.split(",")[1] : s);
    };
    r.readAsDataURL(file);
  });
}

export function b64ToBlobUrl(b64: string, mime = "audio/wav"): string {
  const bin = atob(b64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  return URL.createObjectURL(new Blob([bytes], { type: mime }));
}

export function extOf(name: string): string {
  const m = name.toLowerCase().match(/\.([a-z0-9]+)$/);
  return m ? m[1] : "wav";
}
