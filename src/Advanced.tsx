import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

const ACTIONS = {
  flash_pixel: "Flash Pixel factory image",
  update_ios: "Update iPhone from IPSW",
  restore_backup: "Restore Android backup",
};
type Action = keyof typeof ACTIONS;

export default function Advanced() {
  const [action, setAction] = useState<Action>("flash_pixel");
  const [form, setForm] = useState({ path: "", extra: "", authorization: "", confirmation: "" });
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  const labels = {
    path: action === "restore_backup" ? "Backup folder path" : "Firmware file path",
    ...(action === "restore_backup" ? {} : { extra: action === "flash_pixel" ? "Published SHA-256" : "Model identifier" }),
    authorization: "Authorised by (owner or job number)",
    confirmation: "Last 4 characters of the serial",
  };
  const keys = Object.keys(labels) as (keyof typeof form)[];

  const start = async () => {
    setBusy(true); setMessage("");
    try { setMessage(await invoke<string>("advanced", { action, ...form })); }
    catch (e) { setMessage(String(e)); }
    setBusy(false);
  };

  return (
    <div className="form">
      <p role="alert">Untested on real hardware. A failure can leave a device unusable. Use spare devices only.</p>
      <p>{(Object.keys(ACTIONS) as Action[]).map((a) => (
        <button key={a} className={a === action ? "action" : ""} disabled={busy}
          onClick={() => { setAction(a); setForm({ path: "", extra: "", authorization: "", confirmation: "" }); setMessage(""); }}>
          {ACTIONS[a]}
        </button>
      ))}</p>
      {keys.map((k) => (
        <label key={k}>{labels[k as keyof typeof labels]}
          <input value={form[k]} disabled={busy} onChange={(e) => setForm({ ...form, [k]: e.target.value })} />
        </label>
      ))}
      <button className="action" disabled={busy || keys.some((k) => !form[k].trim())} onClick={start}>
        {busy ? "Working… do not disconnect" : "Start"}
      </button>
      {message && <p role="status">{message}</p>}
    </div>
  );
}
