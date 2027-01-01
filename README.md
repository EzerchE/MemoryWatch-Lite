# MemoryWatch Lite

A small Windows x64 monitor for answering a practical question. **Which apps are using physical RAM when the machine runs low?**

[Download the portable ZIP](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest) · [Buy me a coffee](https://buymeacoffee.com/ezerche) · [Türkçe](README.tr.md)

## Start in read-only mode

1. Extract the ZIP to a new, writable folder for your account. Use Windows 11 22H2 or later with current updates and the x64 Visual C++ runtime. The binaries are unsigned. Compare the ZIP's SHA-256 with the release checksum.
2. Run **MemoryWatchLite.exe** without administrator rights. It runs without a window. Open **apps-v5.csv** in a text editor or run **View.ps1** in PowerShell for a summary. The first sample appears immediately, then every 30 seconds. If a spreadsheet locks the CSV, close it. After three consecutive sample or write failures the monitor exits.
3. Run **StopWatch.exe** to exit. Use it before switching modes or moving files. Delete the extracted folder to uninstall. No installer, service, scheduled task or automatic startup entry is created.

The default executable only observes. It groups Chrome, Edge, Firefox and Edge WebView2 processes by name in the current Windows session.

## Optional components in v0.6.0

**Tray.exe** runs the read-only monitor with a native notification area icon. Choose it instead of another monitor mode. Hover for available memory, click for status or exit. Teal indicates normal memory and amber indicates pressure. A quiet Windows notification is requested after two consecutive readings below 1024 MiB. Alerts are limited to one per pressure episode and at least 30 minutes apart. Windows can suppress notifications. The default monitor needs no tray process.

### Chrome and Chromium-based Edge

The independent Manifest V3 extension uses the browser's [tabs.discard API](https://developer.chrome.com/docs/extensions/reference/api/tabs#method-discard). It works without the Windows executable. Other Chromium browsers must support the same APIs. Only Chrome for Testing and Microsoft Edge were exercised. This integration does not change Firefox or Safari.

1. Extract the release. In **chrome://extensions** or **edge://extensions**, enable Developer mode if allowed, choose **Load unpacked** and select the **chrome** folder. Keep that folder in place.
2. Open a disposable HTTP or HTTPS page. Click the extension and choose **Select this page**. Switch to another tab in the same window, reopen the extension within two minutes, check the hostname and choose **Unload selected page**. Cancel to keep it loaded.
3. Return to the original tab to reload it. Remove the extension from the extensions page to uninstall.

**Unsaved state can be lost.** Never select projects, calls, work in progress or pages you cannot reload. The checks cannot recognize all state, including custom editors or background jobs. The extension refuses active targets at release, protected or grouped tabs, pinned tabs, audible pages, incognito, document changes and common forms, frames and media. Browser policies may block this operation. It never chooses a different tab automatically.

There is no background worker or permanent site access. The popup uses activeTab, scripting and storage. A single hostname, time, random token and tab, window and document IDs remain in browser session storage until use, cancellation, expiry check or session end. The selection expires after two minutes. A temporary isolated script checks for common edits and navigation. The extension sends nothing to the monitor.

### WebView2 for developers

The [WinForms adapter](webview2/README.md) lets a cooperating host release a hidden, explicitly disposable control after a grace period and rebuild it on demand. It cannot change existing third-party applications. See [measurements and limits](BENCHMARK.md).

## WebView2 launchers in v0.3.0

**View.ps1** shows the WebView2 total followed by a breakdown from **webview-hosts.csv**. Each row groups processes by the first non-WebView2 parent executable in the current session. The breakdown is already included in the total. The [WebView2 process model](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model) allows sharing across apps, so a launcher can be a broker or serve several clients.

The local file includes lowercase launcher names even for apps outside your watch list. It excludes paths, PIDs and command lines. Missing parents, inconsistent creation times, unsupported names and overflow go to **[unresolved]**. Limits per sample are 256 WebView2 processes, 16 levels and 32 distinct launcher names. The same name rules apply as for extra groups below. Keep both CSV files private.

To track up to 12 additional programs, copy **extra-apps.example.txt** to **extra-apps.txt** next to the executable. Enter one executable name per line without the .exe suffix, then restart the monitor. Use UTF-8, up to 2048 bytes, 63 characters per name. Start with an ASCII letter or digit. Letters, digits, spaces, periods, underscores and hyphens are supported. Blank lines and lines starting with # are ignored. Invalid input returns exit code 17. Extra groups are always read-only.

## Reading the measurements

| Column | Meaning |
| --- | --- |
| availableMiB, pressure | Available system RAM. Pressure begins below 1024 MiB and ends at 1536 MiB or above. |
| privateWSKiB | Private physical memory resident for the group, excluding shared pages. |
| commitKiB | Private committed memory. Do not add this to the working set. |
| delta5minMiB, deltaValid | Change over ten sample intervals. Ignore the delta until deltaValid is 1. Long sleeps or process restarts can distort comparisons. |
| helpers, helperWSKiB | Eligible helper count and resident private memory in Adaptive mode. |
| lowered, loweredWSKiB | Helpers with a lower priority set by this program and their current memory footprint. These figures do not measure bytes saved. |

A group is marked **large_under_pressure** when it occupies at least 10% of usable RAM during pressure. **growing** flags an increase of 128 MiB or more in roughly five minutes. **growing_under_pressure** combines growth and pressure. **partial** means a process could not be measured. **absent** means the group was not found. A growth flag alone cannot diagnose a leak.

## Investigating possible leaks

Look for **suspects** in View.ps1 or the CSV. All modes track private commit separately for each PID and creation time. A warning requires six completed five-minute windows with at least eight observations each. Each window minimum must rise at least 8 MiB above the preceding one and the total rise must reach 128 MiB. A fresh process, a lost sample sequence or a gap over 65 seconds restarts tracking. A fall below the most recent completed floor clears the signal.

**observed** counts process histories covered on this sample (256 slots across groups). **maxFloorGrowthMiB** is the largest qualifying rise in the group. These are heuristics. Legitimate caches can grow steadily and slow leaks can escape detection. Repeat the same workload, allow it to idle and confirm with an application profiler before diagnosing a leak. No process is terminated or trimmed because of a warning.

## Optional adaptive mode

Run **Adaptive.exe** instead of the default monitor. It can lower the memory priority of idle crash-reporting and storage helpers in standard machine-wide Chrome, Edge and WebView2 installations on the C drive. It checks process identity, role and CPU and I/O counters. Supported helpers must be idle across at least 60 seconds and have normal memory priority. It never empties working sets, closes tabs or terminates processes.

The change from 5 to 4 is a hint to the Windows memory manager. Results depend on workload. On activity, pressure recovery or a normal stop, the program attempts to restore priorities it changed. A forced termination can leave hints in place until the helper exits. Detection uses a Windows native command-line query for supported executables. If unavailable, role detection fails closed. One public monitor runs per Windows session.

## Optional working set reclamation

**Reclaim.exe** is an experimental alternative to Adaptive.exe. Use it only if you accept the possibility of extra page faults or a delay when a helper becomes active. Start only one mode. StopWatch.exe stops the running public mode. The public builds do not update a previously installed copy.

Reclaim mode includes adaptive hints. It can also ask [Windows to trim a working set](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-emptyworkingset) for at most one qualifying helper per 30-second pass. This requires less than 1024 MiB available RAM, an eligible crash or storage helper with this program's priority hint, at least 2 MiB of private resident memory and 180 seconds of unchanged CPU and I/O counters. Eligible helpers are ranked by their recent footprint and the application's previous results. The monitor rechecks identity and activity on a separate handle. No main browser process, renderer, custom group or global standby list is targeted.

A helper has a 30-minute cooldown. If at least half of the initial drop returns at follow-up, it is skipped for the rest of that monitored process history. A process restart clears that helper's history. Application feedback is restored separately from local storage.

| Event field | Interpretation |
| --- | --- |
| candidateApp, priorTrials, scoreKiB | Selected application or WebView2 launcher, completed observations for that profile and its ranking score. A selection can fail the final activity check. |
| deferred | Otherwise eligible helpers filtered by history, backoff or missing profile identity. |
| checks5m, at5mKiB | Completed 300–335 second checks and the part of the initial drop still visible at that point. |
| minRetainedKiB | Sum of each completed check's smallest observed decrease over the interval, capped at the immediate decrease. |
| trims, dropKiB | Successful calls and immediate private working set decrease on this pass. |
| followups, retainedKiB | Checks at 60–95 seconds and the part of the original drop still visible, capped at the initial drop. |
| reboundKiB, errors | Amount that returned on those checks and failed access, trim or post-read attempts. |

Check the event rows in View.ps1. The application RAM columns are sampled before that pass's trim. A missing follow-up is inconclusive. The counters are observations, not cumulative savings. Windows can retain pages in cache, page them back in, or trim them independently. Commit is unchanged. A small helper may never qualify. See [test methods and results](BENCHMARK.md).

## Local history and memory allocation in v0.5.0

Reclaim writes completed five-minute results to **history-v1.mwl** beside the executable. Run it again from the same private folder after a restart. To move between compatible releases, stop the monitor and copy this one file to the new private folder. To reset learning, stop Reclaim and remove the file. Older releases kept learning only in memory and have no saved summaries to import.

- The file stores the profile identifier (including the launcher name for WebView2), trial count, estimated retention, consecutive weak results and UTC update time. It is local, unencrypted and at most 2732 bytes. Keep it private along with the CSV logs. It has no PIDs, command lines, paths or raw samples.
- Reclaim checks the version, length, checksum and fields, then restores profiles up to 30 days old. It reconstructs the remaining application backoff from elapsed wall time. Future timestamps are skipped. Per-process observations, pending checks and idle timers always start fresh. Old summaries are omitted on the next successful save.
- Updates are flushed to a new temporary file then replaced in the same directory. View.ps1 shows how many profiles were restored. In **apps-v5.csv**, stateStatus 0 means disabled, 1 means ready, 2 means session-only after a read failure, and 3 means a write will be retried. An unreadable file is left unchanged. Move it aside after stopping Reclaim to start fresh.
- All monitor modes now commit pages for the process table as needed. After each pass they pack live records and return unused full pages to Windows. Capacity can grow again up to 256 entries. This reduces the monitor's own footprint while demand stays lower.

## How learning works

Only **Reclaim.exe** uses the policy. It keeps a separate in-memory profile for Chrome, Edge and each of up to 32 WebView2 launcher names. Unresolved or excess launchers are skipped for trimming. A shared WebView2 group can have multiple profiles. The local app CSV reports the chosen launcher on decision rows and group totals on follow-up rows. Older CSVs remain untouched.

1. Take the smallest private working set in the helper's six most recent samples. A brief spike cannot win the ranking. Require at least 2 MiB throughout.
2. Start with a weight of 50%. After a trim, sample every 30 seconds for five minutes. Divide the smallest observed drop by the pre-trim footprint. This conservative fraction captures temporary rebounds even if the final reading is low again.
3. Use the first result directly, then give each new result and the previous estimate equal weight. Rank by the six-sample minimum times the weight, with a 10% weight floor. The score is a comparison value. It cannot predict free system RAM.
4. Block new trims for the same profile during observation. After two consecutive results below 25%, pause that profile for 30 minutes. Missing the early or final check, a gap over 65 seconds or losing the process prevents learning from that attempt. The profile lock on an incomplete observation expires after about 335 seconds.

The model cannot separate Windows' own paging from a trim in live use. The benchmark compares against untreated processes. The monitor never trains from CSV logs.

## Privacy and development

No network requests or telemetry. Each CSV contains local timestamps, application group names and numerical statistics. It starts over at approximately 1 MiB. Keep logs private. Do not attach raw logs to public issues. Command lines are never written to the log. No driver is installed.

Build from a fresh checkout in PowerShell with stable Rust for x86_64-pc-windows-msvc. Run **.\build.ps1** then **.\test.ps1** with the public monitor stopped. The build uses the Rust-supplied linker. The smoke tests run in an isolated temporary directory. SelfTest.exe tests the priority round trip on itself.

[Windows memory counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2) · [Memory priority](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/ns-processthreadsapi-memory_priority_information)

## License and support

Source available for noncommercial use under the [MemoryWatch Lite Noncommercial License](LICENSE). You may study, modify and share it under those terms. Commercial use and monetized derivatives require prior written permission. This is a custom license.

[Support the official project on Buy Me a Coffee](https://buymeacoffee.com/ezerche). Donations are optional.
