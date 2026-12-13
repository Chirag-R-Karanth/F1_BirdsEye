# First replay • Bird’s Eye 0.4.0

## Install or upgrade

1. Visit the [v0.4.0 release](https://github.com/Chirag-R-Karanth/F1_BirdsEye/releases/tag/v0.4.0). Choose the Windows ZIP or Fedora RPM under **Assets**. GitHub’s source archives do not contain a compiled app.
2. Download SHA256SUMS alongside your package. Compare its entry to the SHA-256 hash from the appropriate command below. The packages are unsigned. A matching hash checks file integrity.
3. Close any running copy of Bird’s Eye. Follow the platform instructions below. Existing replay downloads stay in the .birds-eye folder under your user profile.

### Windows 10 or 11 • x64

Open PowerShell in the download folder and check the ZIP.

    Get-FileHash .\Birds-Eye-0.4.0-Windows-x64.zip -Algorithm SHA256

Use **Extract All** into a new folder, then run **birds-eye.exe**. Keep the included files together if you want to import early seasons. No installer or administrator rights are required. To uninstall, close the viewer and delete the extracted folder.

### Fedora 42 or later • x86-64

In the folder containing the RPM, verify and install the package.

    sha256sum birds-eye-0.4.0-1.x86_64.rpm
    sudo dnf install ./birds-eye-0.4.0-1.x86_64.rpm
    birds-eye

For an existing installation, use `sudo dnf upgrade ./birds-eye-0.4.0-1.x86_64.rpm`. You can also launch **F1 BirdsEye** from the applications menu. To remove the package, run `sudo dnf remove birds-eye`.

## Watch a position change

1. Start the app. Bahrain 2024 opens automatically. Use the title menu to switch races.
2. Press **R** and leave the speed at **1×**. Press **Space** if paused. For a shortcut, press the right arrow three times just after restarting.
3. Watch positions 7 and 8 around **00:34.5**. NOR moves up over PIA. The green up arrow and gold down arrow show direction. Press **M** to toggle instant row changes.
4. At **01:00**, pause. VER, LEC and RUS are part of a close group. Red **BATTLING** rows identify each participant once. The gap column measures distance in time to the leader. Pair intervals appear under **E → Battles**.
5. Click a driver to expand strategy. **F** toggles follow mode. Press **E** and select **Telemetry** for the last ten seconds of inputs and track conditions. Try **2025 → Japanese** for the second offline telemetry replay.
6. In **Pit plan**, select a compound and change the projected stop lap, pit loss and pace. Negative total time means the simulated stop saves time under those assumptions.

| Action | Control |
|---|---|
| Pause or resume | Space |
| Jump ten seconds | Left or right arrow |
| Change speed | Up or down arrow |
| Jump to a precise part of the replay | Click or drag the timeline |
| Toggle names or DRS highlights | L or D |
| Next safety-car lap, if available | S |
| Open or close Race Engineer | E |
| Toggle follow or instant tower changes | F or M |

## Troubleshooting

- **No movement on a jump** — Play through the position change. Seeking resets the tower. Press M once if rows still snap.
- **No battle badge** — Cars must be active, adjacent, on the same lap and separated by a positive interval of at most one second. A rounded zero is inconclusive.
- **Missing pedals** — Check the mode at the top. In a reconstructed race, use **E → Telemetry** for download options. See README.md for the optional 2021–22 importer.
- **Window does not open** — Check that you have an x64 desktop and current graphics drivers. Fedora requires a graphical session and a compatible Vulkan driver. Launch from a terminal to capture errors.
