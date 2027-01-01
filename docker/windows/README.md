# Test IRYS on Windows 11 from Linux

This optional [dockur/windows](https://github.com/dockur/windows) guest runs under KVM. It has a separate Compose project and persistent disk. The usual build and CI jobs never start it. Windows installation, driver setup and visual acceptance are manual.

## Start the guest

Use a trusted x86-64 Linux workstation with Docker Engine, Compose 2.24+ or newer, Node.js, KVM and TUN. The guest uses 4 vCPUs, 8 GB of RAM and a 64 GB virtual disk. Allow additional space for installation media. First boot downloads Windows. Use a Windows license appropriate for your test environment.

From the repository root run

```sh
npm run vm:check
npm run vm:up
npm run vm:status
```

Open [the local console](http://127.0.0.1:8006). Allow setup and restarts to finish. Container status alone cannot tell you when the desktop is ready. For startup logs use `docker compose -f docker/compose.windows.yml logs --tail 80 windows`.

- Start through `vm:up` to generate the login for `IrysTest` in `.windows-vm/guest.env`. Keep this file with the VM. Changing it after setup does not reset the Windows password. Docker administrators can inspect the container environment.
- The console has no application login. Keep it on loopback and avoid port forwarding. RDP is unpublished. The container receives KVM, TUN and NET_ADMIN access.
- Use one checkout per guest. The Compose project and volume names are shared across worktrees. The shared drive exposes only `.windows-vm/share` as read-only.

## Install a build and add a display

1. Use an existing IRYS installer or download a release. Run `npm run vm:stage -- "/path/to/IRYS-setup.exe"` on Linux. MSI files also work. Compare the printed SHA-256 with `Get-FileHash` in Windows if multiple builds have similar names.
2. In the guest, open **Shared** on the desktop or drive **Z:**. Copy the installer and `test-monitors.ps1` to a local folder and install IRYS there using the installer defaults. If the drive is missing, wait for Windows networking and check the [upstream sharing instructions](https://github.com/dockur/windows#how-do-i-share-files-with-the-host).
3. In Windows, get the signed x64 **Virtual Driver Control** package from the [Virtual Display Driver releases](https://github.com/VirtualDrivers/Virtual-Display-Driver/releases/latest). Follow the [driver setup guide](https://github.com/VirtualDrivers/Virtual-Display-Driver#quick-start) as administrator. Add one virtual display. If Windows rejects the driver, record the error and driver version. Keep signature enforcement enabled.
4. In **Settings → System → Display**, keep the console display primary, select **Extend these displays** and apply. Start with a 1920 × 1080 secondary display. Avoid RDP during verification because the session can change the display layout.

## Check coverage

Close sensitive content on **all guest displays**. From the folder containing the reviewed script, run these in Windows PowerShell. The first command prints the display bounds and fails on a count mismatch. The second saves a PNG per display under the guest's Pictures folder after a delay.

```powershell
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\test-monitors.ps1 -Expected 2
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\test-monitors.ps1 -Expected 2 -CaptureAfter 10
```

During the delay, start an Overlay break from IRYS. Review both images on the primary display, even if the browser console shows only one screen. Check edge coverage, countdown alignment and dismissal using the [Windows multi-monitor checklist](../../docs/baseline/irys-desktop-app/irys-desktop-app.useguide.md#windows-multi-monitor-checklist). Repeat with the secondary display left of the primary and with different scaling. For a single-display control, disable the extra output and use `-Expected 1`.

Record the IRYS revision, Windows and driver versions, resolution, scale, layout and observed results. Inspect captures before sharing. A successful script run only confirms enumeration and optional capture. Blank captures, unsupported virtual adapters and inaccessible secondary controls need investigation. Keep physical GPU, cable hot-plug and hardware-specific behavior marked unverified.

## Stop and resume

Use `npm run vm:down` for a graceful shutdown. Allow up to two minutes. The Docker volume retains Windows, installed drivers and screenshots. Run `npm run vm:up` to resume. Avoid deleting the volume or guest credentials while you still need this environment.
