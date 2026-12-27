const GUIDES: [string, string[]][] = [
  ["Android stuck restarting", [
    "Charge for at least 30 minutes with a known good charger.",
    "Remove any SD card, then try Safe mode if the phone offers it.",
    "Open recovery (the buttons differ by model) and choose “Wipe cache partition” if listed.",
    "Ask the owner before any reset: it erases their data.",
    "If it still loops, check Diagnostics in bootloader mode and get the official firmware for the exact model."]],
  ["Android factory reset", [
    "Confirm ownership and that the owner knows the Google account on the phone.",
    "Back up first where the phone still starts.",
    "Use Settings, or recovery’s “Wipe data/factory reset”.",
    "Factory Reset Protection stays on. The owner must sign in afterwards."]],
  ["iPhone or iPad stuck", [
    "Connect it to the computer, then open Finder or Apple Devices.",
    "iPhone 8 or later: press Volume Up, press Volume Down, then hold the side button until the recovery screen.",
    "Choose “Update” first, which keeps data. “Restore” erases the device.",
    "Activation Lock stays on. The owner must sign in afterwards."]],
];

export default function Guide() {
  return (
    <div className="cards">
      {GUIDES.map(([title, steps]) => (
        <section key={title}><h2>{title}</h2><ol>{steps.map((s) => <li key={s}>{s}</li>)}</ol></section>
      ))}
    </div>
  );
}
