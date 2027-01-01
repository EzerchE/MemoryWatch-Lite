# MemoryWatch Lite v0.13.0

A lightweight Windows performance assistant. It learns which apps you switch between, checks memory pressure and can give Windows room to favor active work. Choose portable mode or install for your account. No account, service or browser extension.

[Download for Windows x64](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest/download/MemoryWatchLite.exe) · [Buy me a coffee](https://buymeacoffee.com/ezerche) · [Türkçe](https://github.com/EzerchE/MemoryWatch-Lite/blob/main/README.tr.md)

## One file, two ways to run

Exit any older monitor. Download **MemoryWatchLite.exe** to a writable local folder and run it without elevation. Windows 11 22H2 or later, x64 and the x64 Visual C++ runtime are required. The first download is not Authenticode signed. Compare its SHA-256 with the official release notes.

- **Portable** runs from the current folder and makes no startup entry. Each manual launch of the downloaded file offers the choice again.
- **Install for this user** copies the EXE to %LOCALAPPDATA%\MemoryWatchLite Desktop and runs that copy. Tick **Start at Windows sign-in** if desired. The installed copy opens directly.
- **Settings** contains sign-in, app learning, CPU alerts, memory hints and optional background assistance. In portable mode choose **Install and start at sign-in** to enable startup. Sign-in is persistent. Learning and alert controls apply to this session.
- **Status** shows CPU load, memory headroom, switch predictions, About and License. Opening the menu ends any temporary priority hints early.
- **Remove** by disabling sign-in from the installed copy, choosing **Exit** and deleting that EXE. Setup never overwrites existing files. Only confirmed, recognized older MemoryWatch startup entries can be migrated.

## Check and update

Upgrade from v0.12 or earlier manually once. Future versions use **Check and update** to verify a signed GitHub manifest and download the EXE directly. Only MemoryWatch restarts. Keep the filename unchanged. The helper uses Windows PowerShell 5.1 only on request. The release key is pinned inside the app. No scheduled background downloads. The update restores managed priorities before exiting and starts a fresh learning session.

If verification fails the running copy stays in place. If the replacement fails to launch or exits during startup, the helper attempts to restore the previous copy. If startup remains uncertain, it leaves the backup beside the EXE. Exit Live before recovering a backup manually. No update service, scheduled task or periodic network check is installed.

## Learning performance alerts

With learning enabled, Live compares system-wide CPU load between foreground switches to your session baseline. Eight valid intervals warm up the model. A warning needs at least three consecutive intervals spanning 15 seconds or more, each at 85% or higher and 20 percentage points above the current baseline. CPU warnings have a 30-minute cooldown. Windows can suppress notifications. When memory pressure is active, memory warnings take priority.

The menu shows the learned average and qualifying episodes. Quiet desktops with no app switches may miss a sustained load. A warning is a prompt to check Task Manager, not attribution to an app. No process is changed by an alert.

## Optional background assistance

Off by default. Under **Settings**, select **Choose a background app** and switch to a supported app within 30 seconds. Confirm the executable and process ID. Only choose an idle app with no ongoing work. Minimize all of its windows. Supported names include Notepad, Paint, Calculator, Photos, Character Map, SumatraPDF and IrfanView. Eligibility depends on executable name and Windows permissions.

When available RAM falls to 5% of physical capacity (threshold limited to 128–1024 MiB), Live checks the selected instance. It skips the current or predicted next app. After 15 seconds with unchanged CPU and I/O counters it can lower that process's memory priority for ten seconds. Activity, returning to the app or opening the menu requests early restoration. The cooldown is two minutes. Use **Remove** in the tray menu to forget the selection. Selection ends with the session.

Windows decides which pages to reclaim. Reading them back can cause delays. A forced monitor exit or failed restore can leave priority lowered until the target exits. Use normal Exit. The program never suspends apps, purges working sets or changes your power plan.

## Local learning and controls

Up to 24 normalized executable names and their switch patterns stay in RAM. The menu shows the leading next app and its weighted share. The threshold uses observed system-wide drops in available RAM. Background activity can influence it. No window titles, keystrokes, browsing history, telemetry or activity logs. Only manual updates contact GitHub and its download hosts. Support links open your browser only on request.

Unchecking **Automatic memory hints** stops the monitor's own temporary priority changes. Unchecking **Learn app switches** also removes the background selection and clears the session model. Restarting begins fresh.

The 1–2 MiB design target covers private resident memory. [Measurements](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.13.0/BENCHMARK.md) describe test conditions and limits. [Developer diagnostics](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.13.0/DIAGNOSTICS.md) remain in the source repository.

[Noncommercial license](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.13.0/LICENSE) · [Support development](https://buymeacoffee.com/ezerche)
