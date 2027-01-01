# MemoryWatch Lite v0.16.0

A lightweight Windows assistant that learns app switching patterns, protects active work under memory pressure and checks foreground windows for repeated delays. The latest stall and possible contributing factors appear in **Status**.

[Download for Windows x64](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest/download/MemoryWatchLite.exe) · [Buy me a coffee](https://buymeacoffee.com/ezerche) · [Türkçe](https://github.com/EzerchE/MemoryWatch-Lite/blob/main/README.tr.md)

## One file, two ways to run

Exit any older monitor. Download **MemoryWatchLite.exe** to a writable local folder and run it without elevation. Windows 11 22H2 or later, x64 and the x64 Visual C++ runtime are required. The first download is not Authenticode signed. Compare its SHA-256 with the official release notes.

- **Portable** runs from the current folder and makes no startup entry. Each manual launch of the downloaded file offers the choice again.
- **Install for this user** copies the EXE to %LOCALAPPDATA%\MemoryWatchLite Desktop and runs that copy. Tick **Start at Windows sign-in** if desired. The installed copy opens directly.
- **Settings** contains sign-in, app learning, CPU alerts, memory hints, automatic optimization and exclusions. In portable mode choose **Install and start at sign-in** to enable startup. Sign-in is persistent. Learning and alert controls apply to this session.
- **Status** shows CPU load, memory headroom, switch predictions, About and License. Opening the menu ends any temporary priority hints early.
- **Remove** by disabling sign-in from the installed copy, choosing **Exit** and deleting that EXE. Setup never overwrites existing files. Only confirmed, recognized older MemoryWatch startup entries can be migrated.

## Check and update

Upgrade from v0.12 or earlier manually once. Future versions use **Check and update** to verify a signed GitHub manifest and download the EXE directly. Only MemoryWatch restarts. Keep the filename unchanged. The helper uses Windows PowerShell 5.1 only on request. The release key is pinned inside the app. No scheduled background downloads. The update restores managed priorities before exiting and starts a fresh learning session.

If verification fails the running copy stays in place. If the replacement fails to launch or exits during startup, the helper attempts to restore the previous copy. If startup remains uncertain, it leaves the backup beside the EXE. Exit Live before recovering a backup manually. No update service, scheduled task or periodic network check is installed.

## When an app briefly stops responding

Open **Status** to see the session count and latest incident. The last line for a stall shows the app when available, seconds since detection, resource clues and available RAM at confirmation. **Busy UI** means the window thread used at least 80% of one logical processor. **High CPU** means at least 85% system load. **Low RAM** uses the same 5% reserve described below. These clues can overlap. **Unclear** means no measured signal crossed a threshold or data was unavailable. None establishes a root cause.

With **Learn app switches** on, the monitor sends a [Windows WM_NULL message](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendmessagetimeoutw) about every two seconds during activity. Two 180 ms timeouts on the same foreground window, with a 300 ms pause, count as one episode. After 20 seconds without input it checks only the last input time every five seconds until activity resumes. Pausing learning clears the result and stops probing. No input content, window titles or incident files are collected.

Very short stalls between samples, a frozen tab inside a responsive browser and delays in inaccessible windows can go undetected. Probing never changes the app's priority. Browsers remain outside automatic optimization.

## Learning performance alerts

With learning enabled, Live compares system-wide CPU load between foreground switches to your session baseline. Eight valid intervals warm up the model. A warning needs at least three consecutive intervals spanning 15 seconds or more, each at 85% or higher and 20 percentage points above the current baseline. CPU warnings have a 30-minute cooldown. Windows can suppress notifications. When memory pressure is active, memory warnings take priority.

The menu shows the learned average and qualifying episodes. Quiet desktops with no app switches may miss a sustained load. A warning is a prompt to check Task Manager, not attribution to an app. No process is changed by an alert.

## Automatic background optimization

**Settings → Automatic optimization** is on by default. **Settings → Excluded apps** lets you check any supported app to protect it from background priority changes. Uncheck to allow future evaluation. Other programs, including browsers, IDEs, terminals and services, are outside the automatic list. Exclusion affects optimization. Switch learning has a separate control.

The monitor remembers one recently focused instance per supported executable, for up to 30 minutes. It recognizes standard Windows, WindowsApps and Program Files locations on drive C for Notepad, Paint, Calculator, Photos, Character Map, SumatraPDF and IrfanView. Unrecognized paths and permission failures are skipped. No continuous process scan runs.

No training step is needed. The local model starts with a two-minute grace period after you leave an app. After two observed returns it adapts the delay using recent return times. Rapid switches extend protection across apps. **Status** shows **Rapid switching** when the recent pace is high.

Returning within one minute of a confirmed hint adds extra protection for that app. Repeated quick returns increase it in three steps. Returning at least three minutes after a later hint reduces it by one step. Silence earns no credit. Uncertain focus or a detected sleep gap cancels pending observations. All learning stays in memory for this session. Return protection uses foreground events and no cloud model.

At low headroom (5% of RAM, bounded to 128–1024 MiB), a foreground change or Windows memory signal can start an idle check. All visible windows must be minimized. Live protects the active app and predicted next app. It checks process creation time and requires unchanged CPU and I/O counters for 15 seconds. Only one instance can receive a below-normal memory hint at once, for up to ten seconds under normal scheduling, with a two-minute cooldown. Returning to the app, activity, recovery or opening the menu requests restoration. **Status** shows idle checks and applied hints.

Changing the automatic switch or exclusions saves only a bit mask under HKCU\Software\MemoryWatchLite (BackgroundV1), including in portable mode. The selection applies to the current Windows user across launches. Pause learning to stop discovery and clear recent contexts. No activity history is written.

Windows decides which pages to reclaim. Reading them back can cause delays. A forced monitor exit or failed restore can leave priority lowered until the target exits. Use normal Exit. The program never suspends apps, purges working sets or changes your power plan.

## Local learning and controls

Up to 24 normalized executable names and their switch patterns stay in RAM. The menu shows the leading next app and its weighted share. The threshold uses observed system-wide drops in available RAM. Background activity can influence it. No window titles, keystrokes, browsing history, telemetry or activity logs. Only manual updates contact GitHub and its download hosts. Support links open your browser only on request.

Unchecking **Monitor memory hints** stops the monitor's own temporary priority changes. Unchecking **Learn app switches** also stops automatic optimization and clears the session model. Restarting begins fresh.

The 1–2 MiB design target covers private resident memory. [Measurements](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.16.0/BENCHMARK.md) describe test conditions and limits. [Developer diagnostics](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.16.0/DIAGNOSTICS.md) remain in the source repository.

[Noncommercial license](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.16.0/LICENSE) · [Support development](https://buymeacoffee.com/ezerche)
