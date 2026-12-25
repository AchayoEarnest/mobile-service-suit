import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Result = { path: string; complete: boolean; folders: { name: string; on_phone: number; copied: number }[] };

export default function Backup() {
  const [authorization, setAuthorization] = useState("");
  const [result, setResult] = useState<Result | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const start = async () => {
    setBusy(true); setError(""); setResult(null);
    try { setResult(await invoke<Result>("backup_android", { authorization })); }
    catch (e) { setError(String(e)); }
    setBusy(false);
  };

  return (
    <div className="form">
      <p className="empty">Copies photos, videos, music, documents and downloads from one Android phone.
        App data, messages and contacts are not included. Restoring to a phone is not built.</p>
      <label>Authorised by (owner or job number)
        <input value={authorization} disabled={busy} onChange={(e) => setAuthorization(e.target.value)} />
      </label>
      <button className="action" disabled={busy || !authorization.trim()} onClick={start}>
        {busy ? "Copying… keep the phone connected" : "Back up files"}
      </button>
      {error && <p role="alert">{error}</p>}
      {result && <>
        <h2>{result.complete ? "File counts match" : "Incomplete or nothing to copy"}</h2>
        <p>Saved in {result.path}</p>
        {result.folders.map((f) => <p key={f.name}>{f.name}: {f.copied} of {f.on_phone} files</p>)}
      </>}
      <p className="empty">For an iPhone, use Finder or Apple Devices to back up.</p>
    </div>
  );
}
