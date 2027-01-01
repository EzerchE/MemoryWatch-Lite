# MemoryWatch Lite v0.12.0

A lightweight Windows performance assistant. It learns which apps you switch between, checks memory pressure and can give Windows room to favor active work. Portable by default. No account, service or browser extension.

[Download for Windows x64](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest) · [Buy me a coffee](https://buymeacoffee.com/ezerche) · [Türkçe](https://github.com/EzerchE/MemoryWatch-Lite/blob/main/README.tr.md)

## Start in one click

Exit any older monitor from its tray menu first. Verify SHA256SUMS.txt against the ZIP, extract it and run **MemoryWatchLite.exe** without elevation. Requires Windows 11 22H2 or later, x64 and the x64 Visual C++ runtime. The executable is unsigned.

- **Portable** — Use the tray icon to see available RAM, power source and local predictions. Exit from the menu. Portable mode creates no startup entry.
- **Install for this user** — Copies this EXE to %LOCALAPPDATA%\MemoryWatchLite and opens that folder. You can choose automatic startup separately. The portable session stays active until you exit it. Launch the installed copy next time.
- **Start at Windows sign-in** — Toggle this from the installed copy. It uses your account's Run key. Remove old shortcuts separately to avoid duplicate launches.
- **Upgrade or remove** — For removal, first turn off sign-in from the installed copy. Exit and delete just the installed EXE. For upgrades, exit and replace that EXE with the new one. Setup never overwrites an existing file.

## One-click GitHub updates

Choose **Check GitHub and install signed update** from the tray. One click authorizes download and restart if a newer stable version is available. Keep the original filename in a writable local directory. A successful restart clears the session model and any background selection. Live requests priority restoration before exiting.

The embedded helper runs only on demand with Windows PowerShell 5.1. It checks the release signature using a pinned public key and verifies both ZIP and executable hashes before closing Live. The initial EXE has no Windows Authenticode signature. Download your first copy directly from this repository. Versions before 0.12 require one manual upgrade.

If verification fails the running copy stays in place. If the replacement fails to launch or exits during startup, the helper attempts to restore the previous copy. If startup remains uncertain, it leaves the backup beside the EXE. Exit Live before recovering a backup manually. No update service, scheduled task or periodic network check is installed.

## Learning performance alerts

With learning enabled, Live compares system-wide CPU load between foreground switches to your session baseline. Eight valid intervals warm up the model. A warning needs at least three consecutive intervals spanning 15 seconds or more, each at 85% or higher and 20 percentage points above the current baseline. CPU warnings have a 30-minute cooldown. Windows can suppress notifications. When memory pressure is active, memory warnings take priority.

The menu shows the learned average and qualifying episodes. Quiet desktops with no app switches may miss a sustained load. A warning is a prompt to check Task Manager, not attribution to an app. No process is changed by an alert.

## Optional background assistance

Off by default. Choose **Choose a background app** and switch to a supported app within 30 seconds. Confirm the executable and process ID. Only choose an idle app with no ongoing work. Minimize all of its windows. Supported names include Notepad, Paint, Calculator, Photos, Character Map, SumatraPDF and IrfanView. Eligibility depends on executable name and Windows permissions.

When available RAM falls to 5% of physical capacity (threshold limited to 128–1024 MiB), Live checks the selected instance. It skips the current or predicted next app. After 15 seconds with unchanged CPU and I/O counters it can lower that process's memory priority for ten seconds. Activity, returning to the app or opening the menu requests early restoration. The cooldown is two minutes. Use **Remove** in the tray menu to forget the selection. Selection ends with the session.

Windows decides which pages to reclaim. Reading them back can cause delays. A forced monitor exit or failed restore can leave priority lowered until the target exits. Use normal Exit. The program never suspends apps, purges working sets or changes your power plan.

## Local learning and controls

Up to 24 normalized executable names and their switch patterns stay in RAM. The menu shows the leading next app and its weighted share. The threshold uses observed system-wide drops in available RAM. Background activity can influence it. No window titles, keystrokes, browsing history, telemetry or activity logs. Only manual updates contact GitHub and its download hosts. Support links open your browser only on request.

**Disable automatic memory hints** stops the monitor's own temporary priority changes. **Pause learning and clear history** also removes the background selection and clears the session model. Restarting begins fresh.

The 1–2 MiB design target covers private resident memory. [Measurements](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.12.0/BENCHMARK.md) describe test conditions and limits. [Developer diagnostics](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.12.0/DIAGNOSTICS.md) remain in the source repository.

[Noncommercial license](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.12.0/LICENSE) · [Support development](https://buymeacoffee.com/ezerche)
