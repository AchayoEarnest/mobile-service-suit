import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Section = { title: string; items: [string, string][] };

export default function Diagnostics() {
  const [report, setReport] = useState<Section[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const check = async () => {
    setBusy(true);
    setError("");
    setReport([]);
    try { setReport(await invoke<Section[]>("diagnose")); }
    catch (e) { setError(`Diagnostics failed: ${e}`); }
    setBusy(false);
  };

  return (
    <>
      <p className="empty">Read-only Android checks. Nothing on the phone is changed.</p>
      <button className="action" onClick={check} disabled={busy}>
        {busy ? "Checking…" : "Run diagnostics"}
      </button>
      {error && <p role="alert">{error}</p>}
      {report.map((s) => (
        <section key={s.title}>
          <h2>{s.title}</h2>
          <div className="scroll"><table><tbody>
            {s.items.map(([label, value]) => <tr key={label}><th>{label}</th><td>{value}</td></tr>)}
          </tbody></table></div>
        </section>
      ))}
    </>
  );
}
