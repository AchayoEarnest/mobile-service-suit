import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Job = { id: number; reference: string; customer: string; phone: string; device: string;
  fault: string; status: string; notes: string; created_at: string; work: string[] };
const STATUSES = ["Received", "Diagnosing", "Waiting", "Ready", "Collected"];
const BLANK = { customer: "", phone: "", device: "", fault: "" };

function Card({ job, onError }: { job: Job; onError: (e: string) => void }) {
  const [status, setStatus] = useState(job.status);
  const [notes, setNotes] = useState(job.notes);
  const [saved, setSaved] = useState(true);
  const [file, setFile] = useState("");
  const receipt = () => invoke<string>("job_receipt", { id: job.id })
    .then((path) => { setFile(path); onError(""); }).catch((e) => onError(String(e)));
  const save = () => invoke("update_job", { id: job.id, status, notes })
    .then(() => { setSaved(true); onError(""); }).catch((e) => onError(String(e)));

  return (
    <section>
      <h2>{job.reference} · {job.device}</h2>
      <p>{job.customer}{job.phone && ` · ${job.phone}`}<br />{job.fault}</p>
      <label>Status
        <select value={status} onChange={(e) => { setStatus(e.target.value); setSaved(false); }}>
          {STATUSES.map((s) => <option key={s}>{s}</option>)}
        </select>
      </label>
      <label>Notes<input value={notes} onChange={(e) => { setNotes(e.target.value); setSaved(false); }} /></label>
      {job.work.map((w, i) => <p key={i} className="empty">{w}</p>)}
      <button disabled={saved} onClick={save}>{saved ? "Saved" : "Save"}</button>{" "}
      <button disabled={!saved} onClick={receipt}>Receipt PDF</button>
      {file && <p className="hash" role="status">Saved to {file}</p>}
    </section>
  );
}

export default function Jobs() {
  const [jobs, setJobs] = useState<Job[]>([]);
  const [form, setForm] = useState(BLANK);
  const [query, setQuery] = useState("");
  const [error, setError] = useState("");

  const load = () => invoke<Job[]>("list_jobs").then(setJobs).catch((e) => setError(String(e)));
  useEffect(() => { load(); }, []);
  const add = async () => {
    try { await invoke("add_job", form); setForm(BLANK); setError(""); await load(); }
    catch (e) { setError(String(e)); }
  };
  const shown = jobs.filter((j) =>
    [j.reference, j.customer, j.phone, j.device, j.status].join(" ").toLowerCase().includes(query.toLowerCase()));

  return (
    <>
      <div className="form">
        {(Object.keys(BLANK) as (keyof typeof BLANK)[]).map((k) => (
          <label key={k}>{{ customer: "Customer", phone: "Phone number (optional)", device: "Device", fault: "Fault reported" }[k]}
            <input value={form[k]} onChange={(e) => setForm({ ...form, [k]: e.target.value })} />
          </label>
        ))}
        <button className="action" onClick={add}>Create job</button>
        <p className="empty">Type the job number, such as JOB-0001, in “Authorised by” on other pages to link that work here.</p>
      </div>
      {error && <p role="alert">{error}</p>}
      <label>Search jobs<input value={query} onChange={(e) => setQuery(e.target.value)} /></label>
      <div className="cards">{shown.map((j) => <Card key={j.id} job={j} onError={setError} />)}</div>
      {shown.length === 0 && <p className="empty">No jobs to show.</p>}
    </>
  );
}
