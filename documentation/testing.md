# Real-device test checklist

Use a spare device where possible. Record each result in `compatibility.md`. Never note serials or IMEIs.

## No extra phone needed

1. Every sidebar page opens in both themes.
2. Devices: unplug the iPhone; the row disappears. Reconnect; it returns.
3. Firmware: add a small .zip to the library, then Verify shows “intact”. Move the file; Verify shows “missing”.
4. Firmware: the checker shows “Blocked” for that .zip.
5. Service history: export CSV and PDF and open both.
6. Diagnostics: shows adb and fastboot versions.

## Spare Android phone

1. Devices: before accepting the prompt it shows “unauthorized”; afterwards, model and version.
2. Diagnostics: compare model, Android version, battery and storage with the phone’s Settings.
3. Backup: compare file counts, then open several copied files.
4. Disconnect during a backup: it must report incomplete or an error.

## OTA sideload (spare phone only)

It is locked. To unlock for one development session:

    SUITE_ALLOW_UNTESTED_WRITES=1 npm run tauri dev

1. A wrong hash, or a package for another device, must be refused.
2. Then send a matching official OTA and confirm the version on the phone.
3. History should show “unconfirmed” until you check the phone.

## Advanced page (spare devices only)

Unlock as for sideload. Try each refusal first (wrong hash, wrong model, locked bootloader), then the action.

## Do not test on a phone you rely on

Restores erase the device. Flashing is not built.
