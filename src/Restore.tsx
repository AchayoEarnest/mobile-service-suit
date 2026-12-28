import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import ErrorHelp from "./ErrorHelp";

type Ipsw = { version: string; build: string; products: string[]; compatible: boolean };

export default function Restore() {
  const [path, setPath] = useState("");
  const [product, setProduct] = useState("");
  const [authorization, setAuthorization] = useState("");
  const [result, setResult] = useState<Ipsw | null>(null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");

  useEffect(() => {
    invoke<string | null>("apple_product").then((p) => p && setProduct(p)).catch(() => {});
    const listening = getCurrentWebview().onDragDropEvent((e) => {
      if (e.payload.type === "drop" && e.payload.paths[0]) { setPath(e.payload.paths[0]); setResult(null); }
    });
    return () => { listening.then((stop) => stop()); };
  }, []);

  const act = async (work: () => Promise<void>) => {
    setBusy(true); setMessage("");
    try { await work(); } catch (e) { setMessage(String(e)); }
    setBusy(false);
  };
  const record = (succeeded: boolean) => act(async () => {
    await invoke("record_restore", { product, authorization, succeeded });
    setMessage("Recorded in service history.");
  });
  const field = (label: string, value: string, set: (v: string) => void, clears = true) => (
    <label>{label}<input value={value} disabled={busy}
      onChange={(e) => { set(e.target.value); if (clears) setResult(null); }} /></label>
  );

  return (
    <div className="form">
      <p className="empty">Check an IPSW, then restore with Apple’s own tool. This app does not restore the device.</p>
      {field("IPSW file path (or drop the file here)", path, setPath)}
      {field("Model identifier, such as iPhone14,5. Check it carefully.", product, setProduct)}
      <button className="action" disabled={busy || !path || !product} onClick={() => act(async () => {
        setResult(null);
        setResult(await invoke<Ipsw>("inspect_ipsw", { path, product }));
      })}>{busy ? "Working…" : "Check IPSW"}</button>
      {result && <>
        <h2>{result.compatible ? "Model is listed" : "Blocked: model is not listed"}</h2>
        <p>Version {result.version}, build {result.build}. Supports: {result.products.join("; ")}</p>
        <button disabled={busy} onClick={() => act(async () => {
          setMessage(await invoke<string>("signing_status", { product, build: result.build }));
        })}>Check signing status online</button>
      </>}
      {result?.compatible && <>
        <h2>Restore with Apple’s tool</h2>
        <ol>
          <li>Back up first. A restore erases the device.</li>
          <li>Confirm the owner knows their Apple Account password. Activation Lock stays on.</li>
          <li>Connect the device. On a Mac open Finder; on Windows open Apple Devices.</li>
          <li>Select it, then Option-click (Shift-click on Windows) “Restore” and choose this file.</li>
          <li>Apple’s tool checks signing. If it refuses, this version may no longer be signed.</li>
        </ol>
        {field("Authorised by (owner or job number)", authorization, setAuthorization, false)}
        <p>When the tool finishes, keep the device connected and record what you saw:</p>
        <button className="action" disabled={busy || !authorization} onClick={() => record(true)}>Restore succeeded</button>{" "}
        <button disabled={busy || !authorization} onClick={() => record(false)}>Restore failed</button>
      </>}
      {message && <p role="status">{message}</p>}
      <ErrorHelp />
    </div>
  );
}
