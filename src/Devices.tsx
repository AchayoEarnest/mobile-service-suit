import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Device = { serial: string; name: string; mode: string; os: string };
type Scan = { devices: Device[]; notes: string[] };

function nextStep(mode: string) {
  if (mode === "USB only") return "Turn on USB debugging to read this phone.";
  if (mode === "ADB: unauthorized") return "Unlock the phone and tap Allow.";
  if (mode === "ADB: device") return "Ready for Diagnostics and Backup.";
  if (mode === "Normal") return "Use iOS restore to check an IPSW.";
  if (mode === "Recovery" || mode === "DFU") return "Open Finder or Apple Devices to update or restore.";
  if (mode === "Fastboot") return "Ready for Diagnostics.";
  return "Check the phone’s screen for instructions.";
}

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
        : <div className="cards">{scan.devices.map((d, i) => (
            <section key={i} className="device">
              <span className="pill">{d.mode}</span>
              <h2>{d.name}</h2>
              <dl>
                <dt>Serial</dt><dd>{d.serial}</dd>
                <dt>System</dt><dd>{d.os || "Not available"}</dd>
              </dl>
              <p className="empty">{nextStep(d.mode)}</p>
            </section>
          ))}</div>}
    </>
  );
}
