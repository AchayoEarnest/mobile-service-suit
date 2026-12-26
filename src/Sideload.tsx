import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export default function Sideload() {
  const [form, setForm] = useState({ path: "", expected: "", authorization: "", confirmation: "" });
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  const labels = { path: "OTA .zip file path", expected: "Published SHA-256",
    authorization: "Authorised by (owner or job number)", confirmation: "Last 4 characters of the serial" };

  const start = async () => {
    setBusy(true); setMessage("");
    try { setMessage(await invoke<string>("sideload_ota", form)); }
    catch (e) { setMessage(String(e)); }
    setBusy(false);
  };

  return (
    <div className="form">
      <p role="alert">Untested on real hardware. Use only a spare phone you can afford to lose.</p>
      <p className="empty">On the phone, open recovery and choose “Apply update from ADB”.</p>
      {(Object.keys(labels) as (keyof typeof labels)[]).map((k) => (
        <label key={k}>{labels[k]}
          <input value={form[k]} disabled={busy} onChange={(e) => setForm({ ...form, [k]: e.target.value })} />
        </label>
      ))}
      <button className="action" disabled={busy || Object.values(form).some((v) => !v.trim())} onClick={start}>
        {busy ? "Sending… do not disconnect" : "Send update to phone"}
      </button>
      {message && <p role="status">{message}</p>}
    </div>
  );
}
