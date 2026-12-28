import { useState } from "react";

// Summarised from Apple Support articles 102561 and 108308.
const GROUPS: [number[], string, string][] = [
  [[9, 4005, 4013, 4014], "The device disconnected or did not respond.",
    "Update the computer, force restart the device and choose Update before Restore. Then try another cable, port or computer."],
  [[10], "The computer’s software is too old for this device.", "Update macOS, iTunes or the Apple Devices app."],
  [[17, 1638, 3000, 3002, 3004, 3013, 3014, 3015, 3194, 3200], "Apple’s servers could not be reached, or the build is not allowed.",
    "Check the network and security software. Use a currently signed version."],
  [[2000, 2001, 2002, 2005, 2006, 2009], "USB connection problem.", "Change the cable and port, then try another computer. Check security software."],
  [[1015], "Modified software, or an attempt to install an older version.", "Restore the latest version using recovery mode."],
  [[1671], "The computer is still downloading software.", "Wait for the download to finish, then retry."],
  [[4037], "The device is locked.", "Unlock it and try again."],
  [[53], "Possible hardware fault.", "Have the hardware checked by Apple or an authorised service provider."],
];

export default function ErrorHelp() {
  const [code, setCode] = useState("");
  const match = GROUPS.find(([codes]) => codes.includes(Number(code.trim())));
  return (
    <>
      <h2>Restore error help</h2>
      <label>Error number<input inputMode="numeric" value={code} onChange={(e) => setCode(e.target.value)} /></label>
      {match && <p><strong>{match[1]}</strong><br />{match[2]}</p>}
      {code.trim() && !match && <p className="empty">Not in this list. Search the number on Apple Support.</p>}
    </>
  );
}
