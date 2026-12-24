import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type Row = { id: number; serial: string; model: string; operation: string;
  status: string; simulated: boolean; started_at: string };

export default function App() {
  const [rows, setRows] = useState<Row[]>([]);
  const [error, setError] = useState("");
  const load = () => invoke<Row[]>("history").then(setRows).catch((e) => setError(String(e)));
  useEffect(() => { load(); }, []);
  const test = () => invoke("run_mock").then(load).catch((e) => setError(String(e)));

  return (
    <main>
      <h1>Service history</h1>
      {import.meta.env.DEV && <button onClick={test}>Run a mock operation</button>}
      {error && <p role="alert">{error}</p>}
      {rows.length === 0 ? <p>No operations yet.</p> : (
        <table><tbody>
          {rows.map((r) => (
            <tr key={r.id}>
              <td>{r.started_at} UTC</td><td>{r.model}{r.simulated && " (simulated)"}</td>
              <td>{r.serial}</td><td>{r.operation}</td><td>{r.status}</td>
            </tr>
          ))}
        </tbody></table>
      )}
    </main>
  );
}
