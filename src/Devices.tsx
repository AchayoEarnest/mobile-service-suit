import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Device = { serial: string; name: string; mode: string; os: string };
type Scan = { devices: Device[]; notes: string[] };

export default function Devices() {
  const [scan, setScan] = useState<Scan | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    let stopped = false;
    let timer = 0;
    // The next scan starts only after the last one ends.
    const poll = async () => {
      try {
        const result = await invoke<Scan>("scan_devices");
        if (!stopped) { setScan(result); setError(""); }
      } catch (e) {
        if (!stopped) { setScan(null); setError(`Device scan failed: ${e}`); }
      }
      if (!stopped) timer = window.setTimeout(poll, 4000);
    };
    poll();
    return () => { stopped = true; clearTimeout(timer); };
  }, []);

  if (error) return <p role="alert">{error}</p>;
  if (!scan) return <p className="empty">Looking for devices…</p>;
  return (
    <>
      {scan.notes.map((n) => <p key={n} className="empty">{n}</p>)}
      {scan.devices.length === 0
        ? <p className="empty">No devices found. Connect one with a data cable.</p>
        : <div className="scroll"><table>
            <thead><tr><th>Device</th><th>Serial</th><th>Mode</th><th>System</th></tr></thead>
            <tbody>{scan.devices.map((d, i) => (
              <tr key={i}><td>{d.name}</td><td>{d.serial}</td><td>{d.mode}</td><td>{d.os || "–"}</td></tr>
            ))}</tbody>
          </table></div>}
    </>
  );
}
