import { Fragment, useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ClipboardList, Activity, Download, HardDrive, LifeBuoy, RotateCcw, Upload, History, LayoutDashboard, Smartphone } from "lucide-react";
import Devices from "./Devices";
import Diagnostics from "./Diagnostics";
import Firmware from "./Firmware";
import Restore from "./Restore";
import Backup from "./Backup";
import Sideload from "./Sideload";
import Guide from "./Guide";
import Advanced from "./Advanced";
import ErrorBoundary from "./ErrorBoundary";
import Jobs from "./Jobs";
import "./App.css";

type Row = { id: number; serial: string; model: string; operation: string;
  status: string; error: string | null; simulated: boolean; started_at: string };
type Stats = { succeeded: number; failed: number; simulated: number };

const PAGES = [
  { name: "Dashboard", icon: LayoutDashboard, about: "Your workshop at a glance" },
  { name: "Jobs", icon: ClipboardList, about: "Repairs from intake to collection" },
  { name: "Devices", icon: Smartphone, about: "Phones and tablets connected by USB" },
  { name: "Firmware", icon: HardDrive, about: "Check and organise firmware files" },
  { name: "iOS restore", icon: RotateCcw, about: "Check an IPSW and record the restore" },
  { name: "Backup", icon: Download, about: "Copy shared Android files to this computer" },
  { name: "OTA sideload", icon: Upload, about: "Send an official update from recovery" },
  { name: "Advanced", icon: Upload, about: "Flashing, iPhone update and backup restore" },
  { name: "Diagnostics", icon: Activity, about: "Read-only Android checks" },
  { name: "Recovery guide", icon: LifeBuoy, about: "Bootloop and reset steps through official methods" },
  { name: "Service history", icon: History, about: "Records and reports" },
] as const;
type Page = (typeof PAGES)[number]["name"];

const THEMES = { dark: "Matrix green", amber: "Amber CRT", cyan: "Cyber cyan",
  crimson: "Red team", violet: "Synth violet", light: "Paper (light)" };

const GROUPS: Record<string, string> = { Jobs: "Workbench", "OTA sideload": "Writes to device", Diagnostics: "Support" };

function initialTheme(): string {
  try {
    const saved = localStorage.getItem("theme");
    if (saved && Object.prototype.hasOwnProperty.call(THEMES, saved)) return saved;
  } catch { /* storage unavailable */ }
  return matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

const localTime = (utc: string) => new Date(utc.replace(" ", "T") + "Z").toLocaleString();

function HistoryTable({ rows }: { rows: Row[] }) {
  if (!rows.length) return <p className="empty">No operations recorded yet.</p>;
  return (
    <div className="scroll"><table>
      <thead><tr>{["Time", "Device", "Serial", "Operation", "Result"].map((h) => <th key={h}>{h}</th>)}</tr></thead>
      <tbody>{rows.map((r) => (
        <tr key={r.id}>
          <td>{localTime(r.started_at)}</td>
          <td>{r.model}{r.simulated && <span className="tag">Simulated</span>}</td>
          <td>{r.serial}</td><td>{r.operation}</td>
          <td title={r.error ?? undefined}><span className={`pill ${r.status}`}>{r.status}</span></td>
        </tr>
      ))}</tbody>
    </table></div>
  );
}

export default function App() {
  const [page, setPage] = useState<Page>("Dashboard");
  const [theme, setTheme] = useState(initialTheme);
  const [rows, setRows] = useState<Row[]>([]);
  const [stats, setStats] = useState<Stats | null>(null);
  const [error, setError] = useState("");
  const [connected, setConnected] = useState<number>();
  useEffect(() => {
    if (page !== "Dashboard") return;
    setConnected(undefined);
    invoke<{ devices: unknown[] }>("scan_devices")
      .then((s) => setConnected(s.devices.length)).catch(() => setConnected(undefined));
  }, [page]);

  const load = useCallback(async () => {
    try {
      setRows(await invoke<Row[]>("history"));
      setStats(await invoke<Stats>("stats"));
      setError("");
    } catch (e) { setError(`Could not read service history: ${e}`); }
  }, []);
  useEffect(() => { load(); }, [load]);
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    try { localStorage.setItem("theme", theme); } catch { /* not saved */ }
  }, [theme]);

  const [saved, setSaved] = useState("");
  const save = (format: "csv" | "pdf") => invoke<string>("export_report", { format })
    .then((path) => { setSaved(`Saved to ${path}`); setError(""); })
    .catch((e) => { setSaved(""); setError(`Export failed: ${e}`); });

  const mock = () => invoke("run_mock").then(load).catch((e) => setError(String(e)));

  return (
    <div className="app">
      <nav>
        <strong>Service Suite</strong>
        {PAGES.map(({ name, icon: Icon }) => (
          <Fragment key={name}>
          {GROUPS[name] && <span className="group">{GROUPS[name]}</span>}
          <button aria-current={page === name ? "page" : undefined} onClick={() => setPage(name)}>
            <Icon size={18} />{name}
          </button>
          </Fragment>
        ))}
        <label className="themes">Theme
          <select value={theme} onChange={(e) => setTheme(e.target.value)}>
            {Object.entries(THEMES).map(([id, name]) => <option key={id} value={id}>{name}</option>)}
          </select>
        </label>
      </nav>
      <main>
        <header>
          <div><h1>{page}</h1><p>{PAGES.find((p) => p.name === page)?.about}</p></div>
          {import.meta.env.DEV && page === "Dashboard" && <button className="action" onClick={mock}>Run a mock operation</button>}
        </header>
        <ErrorBoundary key={page}>
        {error && <p role="alert">{error}</p>}
        {page === "Dashboard" && <>
          <dl className="stats">
            {([["Connected devices", connected], ["Successful operations", stats?.succeeded], ["Failed operations", stats?.failed],
              ["Simulated runs", stats?.simulated]] as const).map(([label, n]) => (
              <div key={label}><dt>{label}</dt><dd>{n ?? "–"}</dd></div>
            ))}
          </dl>
          <h2>Recent activity</h2>
          <HistoryTable rows={rows.slice(0, 5)} />
        </>}
        {page === "Service history" && <>
          <p>
            <button className="action" onClick={() => save("csv")}>Export CSV</button>{" "}
            <button className="action" onClick={() => save("pdf")}>Export PDF</button>
          </p>
          {saved && <p className="empty" role="status">{saved}</p>}
          <HistoryTable rows={rows} />
        </>}
        {page === "Devices" && <Devices />}
        {page === "Jobs" && <Jobs />}
        {page === "Firmware" && <Firmware />}
        {page === "Diagnostics" && <Diagnostics />}
        {page === "iOS restore" && <Restore />}
        {page === "Backup" && <Backup />}
        {page === "Advanced" && <Advanced />}
        {page === "Recovery guide" && <Guide />}
        {page === "OTA sideload" && <Sideload />}
        </ErrorBoundary>
      </main>
    </div>
  );
}
