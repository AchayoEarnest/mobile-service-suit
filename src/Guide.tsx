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
  ["Samsung firmware", [
    "Match the exact model code and region (CSC) from the phone.",
    "Use Smart Switch, or Odin on a Windows PC with firmware from a source you trust.",
    "In Odin, HOME_CSC is meant to keep data and CSC erases it. Back up either way.",
    "Never flash an older bootloader than the phone already has."]],
  ["Xiaomi, Redmi and POCO", [
    "Match the codename and region exactly.",
    "Use Xiaomi’s official flashing tool on Windows with a fastboot ROM.",
    "Keep the bootloader as it is: relocking with mismatched firmware can brick the phone."]],
  ["Tecno, Infinix and Itel", [
    "Identify the chipset (MediaTek or Unisoc) and exact model.",
    "Use the vendor’s flashing tool on Windows with matching official firmware.",
    "If the tool asks for authorisation, use an authorised service account. Do not use bypass tools."]],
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
