import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Entry = { id: number; manufacturer: string; model: string; region: string; version: string;
  source: string; path: string; published: boolean };
const FIELDS = ["manufacturer", "model", "region", "version", "source"] as const;
const BLANK = { manufacturer: "", model: "", region: "", version: "", source: "" };

export default function Library({ path, expected }: { path: string; expected: string }) {
  const [rows, setRows] = useState<Entry[]>([]);
  const [form, setForm] = useState(BLANK);
  const [query, setQuery] = useState("");
  const [status, setStatus] = useState<Record<number, string>>({});
  const [removing, setRemoving] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const load = () => invoke<Entry[]>("list_firmware").then(setRows);
  useEffect(() => { load().catch((e) => setError(String(e))); }, []);
  const act = async (work: () => Promise<unknown>) => {
    setBusy(true); setError("");
    try { await work(); await load(); } catch (e) { setError(String(e)); }
    setBusy(false);
  };
  const shown = rows.filter((r) =>
    FIELDS.map((f) => r[f]).join(" ").toLowerCase().includes(query.toLowerCase()));

  return (
    <>
      <h2>Add the file above to the library</h2>
      {FIELDS.map((f) => (
        <label key={f}>{f[0].toUpperCase() + f.slice(1)}{f === "region" && " (optional)"}
          <input value={form[f]} onChange={(e) => setForm({ ...form, [f]: e.target.value })} />
        </label>
      ))}
      <button className="action" disabled={busy || !path} onClick={() => act(async () => {
        await invoke("add_firmware", { entry: { ...form, path: path.trim() }, expected });
        setForm(BLANK);
      })}>{busy ? "Working…" : "Add to library"}</button>
      {error && <p role="alert">{error}</p>}
      <h2>Library</h2>
      <label>Search<input value={query} onChange={(e) => setQuery(e.target.value)} /></label>
      {shown.length === 0 ? <p className="empty">No matching firmware.</p> : (
        <div className="scroll"><table><tbody>{shown.map((r) => (
          <tr key={r.id} title={r.path}>
            <td>{r.manufacturer} {r.model} {r.region}</td><td>{r.version}</td><td>{r.source}</td>
            <td>{r.published ? "Matched published hash" : "Unverified"}{status[r.id] && `, ${status[r.id]}`}</td>
            <td>
              <button disabled={busy} onClick={() => act(async () => {
                const result = await invoke<string>("verify_firmware", { id: r.id });
                setStatus((s) => ({ ...s, [r.id]: result }));
              })}>Verify</button>{" "}
              <button disabled={busy} onClick={() => removing === r.id
                ? act(() => invoke("remove_firmware", { id: r.id }))
                : setRemoving(r.id)}>{removing === r.id ? "Confirm removal" : "Remove"}</button>
            </td>
          </tr>
        ))}</tbody></table></div>
      )}
    </>
  );
}
