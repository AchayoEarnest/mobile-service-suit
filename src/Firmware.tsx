import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import Library from "./Library";

type Check = { file: string; codename: string | null; build: string | null; sha256: string; problems: string[] };

export default function Firmware() {
  const [path, setPath] = useState("");
  const [expected, setExpected] = useState("");
  const [result, setResult] = useState<Check | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    const listening = getCurrentWebview().onDragDropEvent((e) => {
      if (e.payload.type === "drop" && e.payload.paths[0]) {
        setPath(e.payload.paths[0]);
        setResult(null);
      }
    });
    return () => { listening.then((stop) => stop()); };
  }, []);

  const check = async () => {
    setBusy(true); setError(""); setResult(null);
    try { setResult(await invoke<Check>("check_firmware", { path, expected })); }
    catch (e) { setError(String(e)); }
    setBusy(false);
  };

  return (
    <div className="form">
      <p className="empty">Check a Pixel factory image. Drop the .zip on this window. Nothing is flashed.</p>
      <label>File path
        <input value={path} disabled={busy} onChange={(e) => { setPath(e.target.value); setResult(null); }} />
      </label>
      <label>Published SHA-256
        <input value={expected} disabled={busy} onChange={(e) => { setExpected(e.target.value); setResult(null); }} />
      </label>
      <button className="action" onClick={check} disabled={busy || !path}>
        {busy ? "Checking…" : "Check firmware"}
      </button>
      {error && <p role="alert">{error}</p>}
      {result && <>
        <h2>{result.problems.length ? "Blocked" : "Checks passed"}</h2>
        {result.problems.map((p) => <p key={p} role="alert">{p}</p>)}
        <p>{result.file}<br />Device: {result.codename ?? "unknown"}, build: {result.build ?? "unknown"}</p>
        <p className="hash">SHA-256: {result.sha256}</p>
      </>}
      <Library path={path} expected={expected} />
    </div>
  );
}
