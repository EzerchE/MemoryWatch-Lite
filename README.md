# MemoryWatch Lite v0.69.0

A lightweight Windows assistant written in Rust. It learns your plugged-in and battery routines separately, reduces its own work during quiet periods and tries to restore temporary background priorities during bursts.

[Download for Windows x64](https://github.com/EzerchE/MemoryWatch-Lite/releases/latest/download/MemoryWatchLite.exe) · [Buy me a coffee](https://buymeacoffee.com/ezerche) · [Türkçe](https://github.com/EzerchE/MemoryWatch-Lite/blob/main/README.tr.md)

## Automatic threshold selection

**Status → Details** shows completed comparisons for the current foreground profile, the category using an F1 choice and the active thresholds. The two counts refer to growth and freezes, respectively. Learning continues locally across restarts.

For each category the monitor scores six possible thresholds against the same observed outcomes. Growth candidates cover 48 to 128 MiB in 16 MiB steps at the first eligible point in a streak. For freezes, two rising replies from 32 through 79 ms during unusual demand start a 15-second comparison. The lower reply determines which latency floors from 32 to 72 ms in 8 ms steps would have warned at that point. The comparison uses existing observations and issues no extra actions. A later live warning can still occur.

Each profile keeps up to 20 completed comparisons per category. Selection needs at least 12 observations spanning two UTC dates with at least three events and three non-events. F1 balances precision and recall. Switching requires an improvement of at least five percentage points over the current threshold. A clear incumbent can also be retained. The eight-outcome adjustment below applies while evidence is insufficient. After 14 days without a completed comparison in a category, its comparison history expires on load or the next valid observation.

Each completed comparison uses four bits for the number of thresholds crossed and whether the event followed. The additional 480 bytes across 16 profiles include selection and date information. Existing v0.68.0 scores are retained. Scores on past observations do not guarantee future accuracy.

## How reliable are the warnings?

**Status → Details** reports two measures separately for growth and freezes. Precision shows how many scored warnings came true. Recall shows the share of observable events warned about in time. The panel also shows misses. A dash means the denominator is zero. If there are no scored outcomes, the row stays hidden.

- **Growth** is evaluated once per streak. The first opportunity requires three successive increases of at least 8 MiB each, at least 48 MiB total and a rise above baseline of at least 48 MiB and 10%. A further 8 MiB on the next complete sample of the same group counts as continuation. A warning at the opportunity is a hit if growth continues and a false alarm otherwise. Continuation without that warning is a miss, even if a later sample triggers a warning. Caches can also grow this way.
- **Freeze** requires a confirmed foreground stall within 15 seconds of a forecast. An unwarned stall counts as missed only with two successful probes in the previous 15 seconds in the same observed context. A false alarm requires at least two successful probes during the window and a successful observation at or after its end. Window switches, lost context, excessive gaps and interrupted measurements cancel pending assessments.
- **Short-term adjustment** uses the last eight scored outcomes per category per profile. Every two more false alarms than misses raise the corresponding floor by 16 MiB or 8 ms. Two more misses than false alarms lower it one step below default. Bounds are 48–128 MiB and 32–72 ms. The relative growth check and independent slow-window protection stay active.

The monitor reuses existing probes. Events outside observed intervals may go undetected. v0.67.0 results still inform thresholds until they roll off. Displayed metrics start with v0.68.0 because earlier versions did not track misses.

## Early warnings for app groups

**Status → Details** shows learned profiles and current risks. A possible leak includes the group root PID and growth in private committed memory. Repeated growth can also come from caches. Check the app's activity before closing anything. MemoryWatch never closes the app or empties its working set.

By default the monitor looks for three successive increases of at least 8 MiB each, at least 64 MiB total, and a rise above the learned level by at least 64 MiB and 10%. The same observed members must remain together over intervals of 15–45 seconds. Growth can request up to 135 seconds of follow-up on the existing schedule once per ten minutes. Gaps, small leaks and missing processes can hide a trend.

After four samples, an unusually busy foreground group with elevated CPU, read activity or private resident RAM and two rising replies in the default 40–79 ms range can pause optional work for up to 15 seconds. This is a precaution. Slow responses and actual stalls have separate safeguards.

Up to 16 local profiles share 1,056 bytes in the history record. They store an unencrypted executable path fingerprint combined with size class and foreground state, day, count and smoothed CPU, read, private resident and commit values. Known paths may be matched. Profiles aged 14 days or more are ignored on load. Member identities, growth streaks and response timings stay in memory.

## How much does the whole app use?

**Status → Details** shows the foreground process group when one is visible in a recent scan. Otherwise it shows the largest observed group by private resident memory. The line includes the executable name, process count, private RAM, CPU as a percentage of one logical processor, busiest GPU engine and read KiB/s. CPU can exceed 100%. A dash means GPU data is unavailable. Partial readings can occur during warm-up or when processes appear, exit or deny access.

During incident and startup scans the monitor follows up to 16 parent links in the same Windows session. It checks process creation order and executable path fingerprints. Separate instances stay separate. This covers common browser and Electron trees with the same executable. A WebView2 child can also join its host across an executable boundary. Missing parents and generic launchers can split a tree. GPU use is combined within each engine, then the highest engine total is shown.

Identified members are protected from individual priority changes for up to 45 seconds after a scan. During simultaneous CPU and RAM pressure, foreground group demand helps rank verified actions on other eligible apps. A confirmed foreground stall or two consecutive replies of at least 80 ms request a scan on the existing schedule. For a resource-intensive foreground group, the monitor pauses optional discovery and app interventions while responses are slow. Two replies of 30 ms or less, a window switch or timeout clear the slow-response signal. Group membership stays in memory.

## Which app is contributing?

Under sustained pressure, **Status → Details** can show a leading process or service for each affected resource. The monitor matches process ID and creation time across consecutive scans, smooths the measurements and requires two qualifying intervals of 15–45 seconds. The scores expire after 45 seconds. A large process can be useful and the displayed leader may be protected from changes.

| Signal | Minimum in both intervals |
|---|---|
| CPU | 25% of one logical processor |
| GPU | 10% on the process's busiest measured engine |
| Read I/O | 1 MiB/s of process reads while the system volume is under pressure |
| RAM | 64 MiB private resident memory, in 8 MiB steps |

Read I/O includes cached and network activity. It cannot identify physical disk traffic on its own. Only the first 384 accessible process rows can be sampled. The current process trends remain in memory. The existing local history retains verified intervention outcomes.

When CPU and RAM are both constrained, the monitor compares eligible CPU and memory actions. It weights verified past benefit on the current power source by recent demand. High GPU or read activity protects a process from new changes. System-wide graphics or disk pressure still pauses app changes. Foreground protection, exclusions, idle checks and automatic rollback remain in effect. The monitor may leave every app unchanged.

## What is under pressure?

**Status → Details** shows CPU load, the busiest measured GPU engine and any sustained CPU, GPU, disk or memory pressure. Several resources can appear together. A dash means the counter is unavailable or still warming up. A busy resource alone cannot prove what slowed down an application.

The existing energy check looks for two consecutive intervals at 85% CPU, 90% GPU or below the device's RAM reserve. Windows low-memory events act immediately. Two consecutive slow system-volume read intervals or repeated expensive paging can activate disk protection. This covers reads and paging only. The Rust monitor reads [Windows GPU Engine counters](https://learn.microsoft.com/en-us/windows/win32/direct3dtools/pix/articles/timing-captures/pix-timing-captures) without a separate sensor app. It sums matched process times per engine over 15–45 seconds. Short peaks and new or disappearing contexts may be missed. Very large or unsupported counter sets are skipped.

Under sustained pressure the monitor requests EcoQoS for itself when enabled and skips optional app discovery. CPU and RAM paths retain eligibility, user exclusions and rollback checks. New background calibration pauses. When GPU or disk pressure overlaps other signals, the monitor requests restoration of temporary app changes and pauses further ones. It leaves GPU clocks, fans, storage settings and the power plan alone.

## Did EcoQoS help beyond natural cooling?

After a completed eight-second thermal hint, MemoryWatch Lite looks for one similar interval 90–270 seconds after the original baseline, during the existing cooldown. It observes the same minimized process with read-only access and leaves its automatic QoS setting unchanged. It never turns off Windows thermal protection to create a comparison.

**Status → Details** shows raw changes while unmatched. With a match, it shows the change during treatment minus the change without treatment for temperature, average CPU frequency and foreground reply time. If both intervals cool by 2 °C, the net change is zero. A positive reply-time difference means slower responses. Frequency covers the sampling interval containing the hint. This comparison cannot prove causation.

Both observations require the same power source, Windows thermal zone and foreground window. Starting temperatures must be within 2 °C, frequency within 10%, system load within 10 percentage points, process demand within 20 percentage points of one logical CPU and mean baseline replies within 15 ms. Each energy interval lasts 15–30 seconds and the two durations must be within four seconds. A confirmed foreground stall ends the observation early.

Only matched cooling of at least 2 °C both in absolute and net terms can lower caution. Frequency must hold within a 5% loss and replies may slow by at most 10 ms on both measures. A rise of 2 °C, a frequency loss over 15% or a slowdown of at least 30 ms can raise caution immediately. The same adverse signal counts once. Favorable, mixed and adverse pairs move caution by −1, +1 and +2 steps. Minimum waits are 5, 15, 60, 120 and 240 minutes.

The existing local history gains 288 bytes. Each recognized app has separate AC and battery counts, caution level and last evaluation time. These survive restart and expire after 14 days without a new assessment. Pending comparisons, process identities and window handles remain in memory. Clearing learning history removes these scores too.

## Which app might be contributing to heat?

During a Windows thermal limit with a live zone reading, or at a zone temperature of 85 °C or higher, **Status → Details** can show the leading sustained CPU user. The percentage refers to one logical processor. Two consecutive intervals of 15–45 seconds must each reach 25%. This is a clue. Graphics, cooling, ambient temperature and other processes may also contribute. Component readings from optional tools remain informational.

Only a recognized minimized app with a verified CPU benefit profile on the current power source can receive a temporary EcoQoS hint. The CPU evidence must reach 50% in both intervals and persist during a separate two-second check without I/O. Services, unknown apps, protected activity and failed checks are excluded. The thermal path leaves CPU priority class, memory priority, fans and Windows power settings alone.

The monitor requests restoration after eight seconds or sooner if a check fails. It preserves external QoS changes and retries failed restoration while running. A crash can interrupt cleanup. The next thermal attempt waits at least five minutes. **Settings** lets you disable background optimization or exclude an app. The confidence profile comes from earlier CPU trials. It cannot establish a temperature reduction.

## Comparing heat decisions before a delay

**Status → Details** shows warning precision and a conservative lower bound. For example, one confirmed warning out of one gives 100% precision but only a 20% lower bound. No scored warnings means no percentage. The lower bound summarizes past results and cannot tell you the chance of overheating right now.

When load and frequency fall together, the app compares warning now with waiting one sample. It keeps the early warning while learning. A delay becomes eligible only after eight consecutive favorable comparisons for the same zone and power profile. A rise that repeats, reaches 85 °C or triggers a matched Windows thermal limit counts against delay. A missed onset after a delay disables further delays for that resident profile this session.

During heat protection the monitor reduces its own work and pauses optional app discovery. Windows-reported limits and the 85 °C guard bypass the comparison. [Test cases and limitations](BENCHMARK.md)

## Adaptive heat forecasts

**Status** distinguishes predicted heat risk from a thermal limit reported by Windows. **Details** shows the current forecast threshold, observed onsets, hits, false alarms and misses. Precision is the share of scored warnings followed by a thermal limit within 60 seconds. It stays hidden until there is a scored warning. A quiet session cannot establish accuracy.

The monitor learns separate plugged-in and battery profiles for Windows thermal zones. After three qualifying onsets it uses the average temperature observed at the start of throttling. Misses make the forecast more sensitive and false alarms make it less sensitive. The forecast threshold stays between 65 and 85 °C. The independent 85 °C guard remains in place.

Only matched Windows counters train the model. An ambiguous event or interrupted observation cannot count as a hit. The app reduces its own work during heat risk and leaves fan curves, processor limits and the power plan alone. A zone may cover multiple components. Its forecast threshold is an estimate, not a manufacturer's safety limit.

The local history uses 80 bytes for thermal profiles. It stores aggregates for up to two zones per power source. Old history is read automatically. Use the existing learning pause and clear action to remove it.

## Component temperatures

If the Windows zone is unavailable, Status shows the first available CPU, GPU, board I/O or SSD reading with its own label. Details lists all groups. A dash indicates missing data. If a CPU reading is missing, a running [Core Temp](https://www.alcpu.com/CoreTemp/developers.html) instance with accessible shared memory can supply the hottest absolute core temperature. Distance-to-limit mode is unsupported. A running GPU-Z can also supply GPU temperature through its local shared memory. HWiNFO matching now covers more GPU labels and Fahrenheit readings. No vendor utility is installed automatically. Without a Windows zone, component readings remain informational and zone forecasts are unavailable.

Open **Status → Details** to see CPU, GPU, SSD and board I/O temperatures in °C. The highest valid reading in each group is shown with its source. A dash means no reliable reading. An anonymous thermal zone such as TZ01 stays separate. Board I/O may include a socket or voltage regulator sensor.

- **Win** uses the Windows graphics driver and the solid-state system volume. **zone** requires an explicit component label from firmware.
- **HWiNFO** works without CSV. If you already run HWiNFO, enable **Shared Memory Support** in its settings. The monitor reads the local [SM2 interface](https://www.hwinfo.com/forum/threads/shared-memory-interface-v2.1032/) automatically. No HWiNFO installation is required for native Windows readings. The optional provider has its own resource costs.
- **LHM** is optional. If [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases/tag/v0.9.6) is already running in your session with daily logging enabled, MemoryWatch Lite looks for today's unnumbered CSV next to its EXE on a fixed local drive. Use a logging interval below one minute. Session-numbered logs are unsupported. Logging adds disk writes and the other app has its own resource cost.
- MemoryWatch Lite never starts the logger, installs a sensor driver or opens a web server. Component readings are for display only. Automatic heat protection still uses Windows thermal zones. [Sources and limits](COMPRESSION.md#component-readings)

## What does each check cost?

**Status → Details** shows the monitor thread’s smoothed CPU cost in thousands of cycles for workload and dependency checks, app discovery, the final service sampling pass and thermal queries. Zero means no usable sample yet. Repeated expensive checks that produce no actionable signal can defer optional work. Fresh risk signals take precedence. No extra monitoring thread, timer or log is required.

Windows power status and automatic resume messages shorten the next routine wait and allow a fresh thermal probe on the next energy sample. Existing foreground events and memory notifications remain active. [Policy and Windows sources](COMPRESSION.md) · [Measurements](BENCHMARK.md)

## Automatic check intervals

During active use, three consecutive fast window replies without warning signs can stretch routine checks to four seconds. After five, a cheap memory and CPU check can replace one full analysis when the last disk samples were quiet. Full checks normally resume within eight seconds. After two idle polls the next idle check can be 15 seconds away. Repeated empty discovery scans back off from 30 to 60 and then 120 seconds when no tracked process needs observation.

A foreground change or Windows memory pressure transition brings the next routine check forward to within two seconds. Pending stall confirmations and priority restoration have independent deadlines. **Status → Details** shows the current active and idle settings. Short stalls between samples may go unseen. These decisions use session counters and add no timer, service or history record. [Measurements and limits](BENCHMARK.md)

## Does keeping normal memory priority help?

The Rust monitor can compare two returns to the same app on the same power source. After a completed temporary reduction and a measured return, it can leave priority unchanged during a later eligible window. The next return is scored only if memory conditions, time away after the window and probe timing are similar. **Status → Details** shows the latest matched window reply times when available.

A reply at least 16 ms faster at normal priority earns protection if process reads and page faults stay within tolerance. The monitor skips memory reductions for that app and power source for one day, or seven days after repeated wins. A flat or slower reply clears the streak. No result can authorize a new reduction. Comparisons are observational and may take days to collect. [How matching works](COMPRESSION.md)

## Keeping frequently reused apps responsive

The monitor remembers typical volume read latency, estimated paging demand and return patterns for up to 24 apps. After repeated slow returns during costly paging, it can leave the app’s memory priority alone within three minutes of its expected return. **Status → Details** shows a restored disk profile and an eligible app when available. Windows still decides which pages stay resident. No files are read ahead or pinned.

These summaries add 204 bytes to local history. They reuse existing checkpoints and require a matching RAM size class. A week since the last save halves confidence. After 14 days without a save the new summaries are ignored. The app must be seen and left again in the new session. Disable learning to erase the history.

## Timing and virtual memory

**Status → Details** now shows average read latency on the Windows volume, its learned usual value, system-wide pages read per second and estimated paging cost. Two consecutive expensive intervals can add up to 60 seconds to the memory priority idle threshold. The estimate combines volume and system counters and may include mapped files or other drives. [Method and limits](COMPRESSION.md)

**Status → Details** shows system commit utilization and remaining commit capacity, page file usage and capacity, and the extra idle time required for memory and CPU priority trials. Measurements depend on Windows API availability. Commit covers system-wide promises of memory. The page file figures are separate, and do not represent SSD throughput.

A slow foreground reply adds up to 60 seconds to the usual application idle threshold. Compression activity can add a further 60 seconds for memory trials. These waits are rechecked during candidate evaluation and active trials. Exploratory changes pause after a confirmed stall or when commit reaches 95%. All existing safeguards remain in force. The monitor never resizes the page file, changes the power plan, forces paging or restarts Windows.

A single 384-entry table now replaces two scan buffers. The compression sampler normally uses one spare page and can skip a reading to respect the memory budget. [Design, evidence and related projects](COMPRESSION.md)
## Learning from misses

For each source app, the monitor scores the last eight next-app guesses before updating its model. With at least four results and fewer than half correct, it withholds the prediction from RAM planning. Another miss halves the weight of old transitions. Silent scoring continues so accuracy can recover. The likely next app stays protected during relearning. When actual returns differ from predicted times, the memory protection window widens by the smoothed error, up to 120 seconds on either side.

**Status → Details** shows recent accuracy and return timing error when available. Windows compression CPU can now be read even when direct process queries are unavailable. The monitor takes a bounded temporary process accounting snapshot on existing wakeups, keeps only the compression process sample and releases the buffer. It skips the sample when the memory budget is too small. No elevation, new service or continuous polling. [Method and limitations](COMPRESSION.md)
## Predicting when to leave memory alone

A priority change can slow the next app switch. The monitor now learns how long you usually stay away from each app and samples the first eligible window reply when you return. Two visits are required before a predicted return can defer a memory hint. The protection window widens when a larger RAM drop is expected or compression work is expensive. These signals can prevent or end a memory priority change. They never authorize one or bypass the existing eligibility checks.

**Status → Details** separates the local packed-row update cost from Windows Memory Compression CPU. Windows data requires two matching, readable process observations. A missing or expired counter is shown as unavailable. The return probe times a window message within five seconds of switching back. A zero reading can reflect clock resolution. It does not measure full application readiness.

Only aggregate return timings survive restart. Live windows and pending probes expire. They reuse existing foreground events, window probes and diagnostic scans. There is no new timer, service or process. [Method and thresholds](COMPRESSION.md) · [Live measurements](BENCHMARK.md)

## When can an app be optimized automatically?

Repeated interventions still require verified benefits. The same app and resource (CPU or memory) need improved comparisons followed by successful returns on at least two separate UTC days in the last 14 days on the current power source. The latest trial must have a successful return, with no flat or adverse return day in the window. A short-term net score of two or more, current pressure and all existing safety checks are also required. A missing return or inconclusive new trial stops automatic repeats. Historical results cannot guarantee future gains.

**Settings → Automatic learning trials** is on by default when monitoring and automatic optimization are enabled. Switch it off to keep only verified interventions. The preference persists. New profiles can be tested without prompts. A maximum of two exploratory changes per monitor session is shared across apps, spaced at least 30 minutes apart. Toggling the setting does not refill the budget. Status shows trials left. Restarting the monitor starts a new session.

An exploratory change requires ongoing pressure, a minimized eligible process, fresh power data, no active heat or battery guard and a successful network endpoint check. Startup observation blocks exploration. The untreated period must be stable, with at most 64 extra process faults and no observed stall. Memory trials need less than 1 MiB drift. CPU trials need at least three responses averaging 32 ms or more. Unproven profiles are limited to one attempt per retained resource per UTC day. Adverse returns or two flat return days block exploration while in the 14-day window. A last adverse short-term result also blocks exploration until that lane expires. Existing exclusions, workload protection and rollback apply.

## Lossless model compression

The Rust monitor stores the transition counters in 168 bytes instead of 576. It expands one row at a time. This saves 408 bytes inside the model. It does not change the Windows memory compressor or rewrite other processes’ pages. [Design, alternatives and sources](COMPRESSION.md)

Power changes never transfer approval. A new success on the other power source starts a fresh positive history for that resource. Upgrading from v0.44 retains cooldowns, negative evidence and counters. Older positive days lack power attribution and must be revalidated. No new timer, service or profile bytes. The monitor’s own energy settings are independent.

## Did the priority change help?

**Status** compares two consecutive windows for the same running app. After 15 seconds of quiet observation, the monitor leaves priority unchanged for 10 seconds. If the app still qualifies, it tries the temporary priority change for up to 10 seconds. No extra background process or periodic scan is required.

- **RAM drop** is the decrease in private resident memory during the trial. **Above trend** subtracts the time-adjusted drop in the untreated window. If both drop by 2 MiB, the adjusted gain is zero. Positive credit also requires beating the initial idle trend by at least 1 MiB.
- **Control → trial** compares mean foreground response times. A positive difference means faster replies. Negative differences mean slower replies. These are window probes, not input-to-display measurements.
- The order is fixed. Nearby observations reduce some differences in workload but cannot establish causality. A short-term result feeds the existing return checks and per-app profiles. No raw samples are saved in the profile.

## What happens when you come back?

**Status** separates the immediate result from the return check. When you reopen the same running window after 3–30 minutes, a retained RAM gain means at least 1 MiB of the original reduction remains. A responsive CPU return means the earlier improvement was followed by replies without a detected stall. It cannot establish lasting CPU savings.

The least favorable measured return counts once per UTC intervention day.

The new format reuses the existing 272-byte daily history area. Older builds cannot read the new format.

## Last intervention and profile capacity

**Status** shows the latest background trial, its reason and the observed outcome. The arrow compares the app's private resident memory before and during a memory trial or the foreground window's mean response time during a CPU trial. Missing data never counts as an improvement. These short comparisons do not establish lasting gains. The summary stays in memory for the session.

**Dynamic profiles** shows occupied slots and the current target. With less than 6 GiB of Windows-visible RAM the range is 4–8, from 6 to under 12 GiB it is 6–12, and from 12 GiB it is 8–16. The target is the number of distinct dynamic profiles with results in the last seven days plus two spare slots, bounded to that range. Loading and saving prune the oldest eligible records first, preserving retry holds. The 18 built-in profiles and eight simultaneous dynamic candidate slots remain unchanged.

## Persistent profiles for discovered apps

**Status → Details → Dynamic** counts unexpired profiles with recorded trial outcomes. The monitor remembers CPU and memory results separately for up to 16 additional apps. A previous result can adjust ranking or delay another trial. It cannot grant permission to change a process.

For an eligible candidate, the monitor derives a 16-byte identifier from its executable path, volume and file identifiers, size, creation time and last write time. It reads metadata only and checks the identity again before applying a hint. Unavailable or changed identities block the trial. Different installations and updated executables start fresh when their identifiers change. The identifier is for matching, not software authentication.

The dynamic section occupies 576 bytes plus 128 bytes for daily results. It stores identifiers and outcome counters without raw names, paths or PIDs. Each resource profile expires after 30 days. A full table preserves active cooldowns and defers new candidates when all eligible entries are protected. Individual exclusions remain session-only and the group preference persists. Turning learning off clears the profiles.

## Sign-in phases and persistent application profiles

**Status → Details** shows average CPU for the first minute and minutes 2–5 separately as samples arrive. While sign-in is abnormally slow, at most one new trial can start. A candidate must match the same resource and a verified non-service process observed within 45 seconds. Pressure, minimization, inactivity, offline endpoint checks and other safeguards still apply. No automatic changes to startup entries or Windows services.

For 18 built-in application identities, CPU and memory results are stored separately. The daily return checks above govern ranking bonuses. Flat outcomes pause that action for 1–4 hours and adverse outcomes for 6–24 hours. Better and inconclusive outcomes have minimum waits of 15 and 30 minutes respectively. Other safeguards can extend these waits. Verified adverse returns also count against the profile.

Built-in profiles use 144 bytes for daily results and 288 bytes for bounded counters, last outcome and minute of last observation. Profiles expire after 30 days of inactivity. No PID, path or discovered application name is stored in these profiles. Disabling learning clears history. Compatible older history migrates on save. Older versions cannot read the new format.

## Response to recurring load

**Status → Details** shows repeats, trials and outcomes. With **Settings → Automatic optimization** enabled, the same process surfacing in two distinct episodes of the same kind within 30 minutes gets preference among safe candidates. One continuous episode counts once. CPU load and memory pressure are tracked separately. A slow sign-in alone or a service name cannot trigger this response.

Evidence is fresh for two minutes. Pressure must still exist. Process ID and creation time must match. Only eligible minimized background apps can pass the usual safeguards and 15-second activity check. Repeat trials also require an offline endpoint check. The existing controller can apply EcoQoS and CPU scheduling hints or a memory priority hint for up to ten seconds. It attempts rollback on activity or expiry. It neither kills apps nor modifies services.

The monitor compares the preceding window with the trial. A better outcome adds limited ranking credit. Minimum waits are 15 minutes for a better result, 30 minutes for an inconclusive result, one hour for no change and six hours for a worse result. Other safeguards may extend these waits. The new recurrence state holds up to 12 process and signal pairs in memory. Stopping monitoring or restarting the app clears it.

## Which processes and services were busy?

**Status → Details** shows possible contributors to slow sign-in and sustained CPU or memory pressure. During sign-in observation, CPU readings of at least 85% or Windows memory pressure, the monitor samples up to 384 accessible processes on existing wakeups. A single brief stall does not trigger a scan.

PID and creation time must match. Candidates must use at least 25% of one logical processor or grow their private working set by at least 16 MiB in each of two consecutive intervals. The highest lower-bound reading wins per signal. A running service gets a name only when Windows reports a dedicated host. Shared hosts are shown at process level.

Overlap does not prove causation. Short bursts, inaccessible processes and large but stable memory footprints can go undetected. Candidate names stay in memory, disappear from reports after ten minutes and are cleared when monitoring stops. These findings alone never authorize a scheduling change.

## Was this sign-in slower than usual?

Open **Status → Details** for time from automatic launch until two consecutive intervals with CPU at or below 40% and no sampled Windows memory pressure. This excludes firmware and Windows boot time. Starting demanding work right after sign-in can also extend the interval.

AC and battery each use up to five previous completed observations less than 30 days old. With at least three prior observations, a warning appears when elapsed time exceeds the median by at least 30 seconds and 50%. The monitor neither assigns blame to a particular app nor changes startup settings based on this warning.

Manual launches, power changes, missing readings, gaps over 45 seconds and runs still busy after five minutes do not train the baseline. Only UTC day numbers and durations are added to the local record (40 bytes total). Turning off learning clears the history. Compatible older history is retained on upgrade. Older versions cannot read the new format.

## Sign-in load and sustained anomalies

**Status → Details** summarizes the first five minutes after the monitor starts automatically at Windows sign-in. It reports peak sampled CPU, minimum available RAM and the number of samples under Windows memory pressure. This excludes time before launch. Manual launches skip the sign-in summary.

During the session, three consecutive samples at or above 85% CPU or under Windows memory pressure count as one episode per signal. Sustained conditions count once. Gaps over 45 seconds break the streak. High utilization alone does not prove a fault or identify its cause. Counters stay in memory and reset when monitoring stops or restarts. These observations never close apps or change service settings.

## Status window

Left-click the tray icon or choose **Status**. Press **D** for details or **Esc** to close. Choose English or Turkish in setup, in **Settings** or with **L** on the panel. The initial choice follows Windows language and region. Your per-user choice applies to menus, status, reports, setup, notifications and updater messages. Native Windows controls may follow the system language.

Checks appear in severity order with text labels. Red indicates critical conditions, amber calls for attention, gray means pending data and green indicates normal operation. Memory pressure follows the Windows signal. Each row describes the action in effect or what is being monitored. For example, thermal protection spaces out the monitor's own checks. It does not control fans. The Win32 panel reuses existing wakeups without a browser, separate timer or rendering worker.

## Plugged-in and battery profiles

Two local profiles track CPU load and app switching pace separately. After four valid active intervals per source, bounded averages adapt to changing habits. Power transitions and long gaps skip the comparison. Unusually rapid switches or high load request early restoration and defer new background priority hints. Repeated quiet idle checks may stretch to 15 seconds on either source. Pending stall confirmations keep their deadlines. The profiles survive normal exit and restart. The status header indicates when a usable profile has been restored. **Details** reports both restored flags and sample counts. If local history is unavailable, the window reports session-only learning.

Quiet mode requires two low-load intervals without switching, or one when idle. The monitor can request EcoQoS for itself. Routine active stall checks move from 2 seconds to 3 on AC or 4 on battery. Service surveys move from 15 minutes to 20 or 30 respectively. Switching apps ends quiet mode. Above the learned average, CPU margins are 12 percentage points on AC and 18 on battery (thresholds bounded to 55–90%). Switching margins are one and two switches per 15 seconds respectively (thresholds bounded to 3–10). Either threshold can trigger protection. Windows power plans stay unchanged.

The existing local record gains eight bytes per power source for average CPU use, average switches per 15 seconds, sample weight (up to 12), last training day and a reserved byte. The first and fourth samples trigger checkpoints. Further updates share the normal save cycle of roughly five minutes and normal exit. Abrupt shutdown can lose changes since the last save. An unused source expires independently after 30 UTC days. A different RAM size bucket, invalid fields or a future date prevent reuse. Current temperatures, drain readings, boosts and temporary protection decisions are never replayed. Turning off **Learn app switches** clears both profiles with the rest of the history.

## VPN and remote access

**Status → Details** shows VPN and remote activity counts and the temporary guard. Browsing a file share can trigger protection without opening the VPN client. During active monitoring, two observations 20–45 seconds apart must show at least 64 KiB total growth, including 1 KiB in each direction, on a recognized tunnel or an interface carrying remote access sessions in both observations. The monitor attempts to undo its own background priority hints and defers new ones for 45 seconds. Further activity renews this protection.

- The monitor queries the preferred Windows interface for up to 12 established IPv4 or IPv6 TCP connections on standard SSH, SMB, NFS, RDP, VNC and WinRM destination ports. Tunnel detection uses PPP and tunnel types and adapter labels such as Tailscale and WireGuard.
- App-specific protection requires a repeated owner PID, interface and service port plus increased read or write bytes for the tracked process. Tunnel activity alone never changes startup usage history.
- Interface totals can include unrelated traffic. Process I/O can include files. These signals cannot prove a particular transfer. Small transfers, custom ports and short sessions may be missed. UDP may contribute to tunnel totals but cannot identify an app here. The monitor reads no packet contents, persists no addresses or ports and makes no network configuration changes.

## Battery and thermal adaptation

**Status → Details** shows available whole-device battery draw (W), the hottest reported Windows thermal zone (°C) and the current mode. These readings cannot isolate the monitor’s power use or identify CPU core temperature. Battery logic is skipped without a battery. The app tries the high precision Windows counter and then the standard whole-kelvin counter. It remembers the working source for this session and checks the alternative after a failure. **No Windows zone** means the OS supplied no usable value. Missing readings are retried after five minutes, or fifteen for repeated costly failures. Power events reset the retry wait. Both counters depend on firmware and driver support. No vendor utility, extra driver or administrator permission is required.

- Existing wakeups supply readings at least 15 seconds apart. Separate session baselines track active and idle battery draw and AC versus battery temperatures. After four samples, two high readings trigger conservation. Draw must exceed baseline by at least 25% and 1.5 W. A zone must be at least 6 °C above baseline and reach 55 °C. A reading of 85 °C triggers immediately. These are scheduling thresholds only.
- With **Automatic optimization** enabled, the monitor requests EcoQoS for itself on battery or in conservation mode and respects outside overrides. Low battery (20% or less), Windows low-power flags, elevated draw or heat reduce polling. Default idle checks are spaced 5 seconds on AC, 10 on battery and 15 in conservation mode. Conservation spaces routine service surveys to 30 minutes. Slower checks can miss short stalls. Pending stall confirmations retain their original timing.
- Pause learning to stop energy monitoring. No additional profile is saved. This never edits power plans, charging limits, fan controls, CPU limits or service configurations.

## Game, meeting and build protection

**Status → Details** identifies likely games from exclusive full-screen Direct3D. Other full-screen apps get a separate label. A conferencing window class, a full-screen communications app or Windows presentation mode with a browser or communications client can indicate a meeting. No microphone, camera, title, key or tab content is read. Borderless games and browser calls may be missed. These are hints, not proof.

During active use the monitor checks for known same-session compiler and build processes at most once every 12 seconds. Detection briefly extends protection. Short builds may be missed and idle build tools can trigger a hold. Protection restores existing temporary background changes and defers new ones. CPU balloons are suppressed in likely game, meeting, presentation and full-screen contexts.

## Memory and disk forecasts

- **RAM risk ~15s** evaluates falling available RAM and falling remaining Windows commit capacity over two consecutive intervals. Physical memory estimates learn by app category. A commit forecast also requires limited physical headroom.
- **Disk load likely** predicts another busy interval after two high combined read/write rates on the Windows volume. The threshold follows twice the rolling rate bounded to 8–64 MiB/s plus up to 8 MiB/s for recent misses. The next valid reading scores the previous forecast against its original threshold. **Disk n/a** indicates missing data. This measures throughput without identifying files or inferring latency, saturation or other drives.
- Active response checks supply samples at least four seconds apart. Forecasts expire after nine seconds. Predictions can defer background changes, never authorize them. No extra timer, persistent data or administrator rights are required.

## One file, two ways to run

Exit any older monitor. Download **MemoryWatchLite.exe** to a writable local folder and run it without elevation. Windows 11 22H2 or later, x64 and the x64 Visual C++ runtime are required. The first download is not Authenticode signed. Compare its SHA-256 with the official release notes.

- **Portable** runs from the current folder and makes no startup entry. Each manual launch of the downloaded file offers the choice again.
- **Install for this user** copies the EXE to %LOCALAPPDATA%\MemoryWatchLite Desktop and runs that copy. Tick **Start at sign-in with automatic updates** if desired. The installed copy opens directly.
- **Settings** contains sign-in, app learning, CPU alerts, memory hints, automatic optimization and exclusions. In portable mode choose **Install and start at sign-in** to enable startup. Sign-in is persistent. Pausing learning persists. CPU alert preferences apply to this session.
- **Settings** also contains service analysis, startup review, About and License. Right-clicking requests early restoration of temporary priority changes.
- To erase learned summaries, uncheck **Learn app switches** before removal. **Remove** by disabling sign-in from the installed copy, choosing **Exit** and deleting that EXE. Setup never overwrites existing files. Only confirmed, recognized older MemoryWatch startup entries can be migrated.

## Automatic and manual updates

With **Start at Windows sign-in** enabled, the installed copy defaults to **Auto-update at sign-in**. On first run v0.20 upgrades its recognized older startup entry. From the next sign-in it checks GitHub once about 90 seconds after launch. A newer verified release installs without another prompt. Only MemoryWatch restarts. Turn this off under **Settings → Auto-update at sign-in**. Disabling and re-enabling Windows startup enables automatic updates again.

Portable and manual launches skip automatic checks. Use **Check and update** for a manual check. Upgrade from v0.12 or earlier manually once. The previous release uses its own updater to reach v0.69.0. Subsequent updates use the same EXE as a short-lived Rust worker with Windows WinHTTP and CNG. It verifies the pinned signature, SHA-256 digest and EXE version. An up-to-date check downloads just the manifest. Automatic checks are silent and retry next sign-in if offline. The app launches no PowerShell for updates.

If verification fails the running copy stays in place. If the replacement fails to launch or exits during startup, the helper attempts to restore the previous copy. If startup remains uncertain, it leaves the backup beside the EXE. Exit Live before recovering a backup manually. No update service, scheduled task or periodic network check is installed.

## Service activity
**Settings → Analyze missing hosts (admin, 20s)** appears only when the standard sample misses service hosts. Approve Windows elevation to run an optional read-only check. Compare the earlier standard count with the new one. Host populations can change. The report ranks hosts by the lower of two consecutive 10-second CPU rates. Review a host if both reach 20% of one logical core and slowdowns recur. Protected processes may remain inaccessible. Closing the report ends the worker. It never changes services, elevates the monitor or runs updates. Temporary workers use additional memory outside the 1–2 MiB resident private working set target.

### Learning from outcomes

**Status → Details → Before / during** counts better, flat, worse and skipped comparisons. For the same process, two 10-second windows follow the initial 15-second idle check. Interruptions, changes in foreground window or power source, a CPU load difference above 15 percentage points or durations differing by more than 1.5 seconds invalidate the comparison. During the control window free RAM may vary by at most 2.5% of total RAM, bounded to 64–512 MiB.

- Memory priority requires a private working set drop of at least 1 MiB that also beats the time-adjusted prior trend by at least 1 MiB. Available system RAM must hold steady or rise.
- CPU priority and EcoQoS use existing foreground window checks. Improvement requires at least three responses per period and a mean response time drop of at least 32 ms under continued load of 60% or more. A confirmed stall, a 32 ms slowdown or over 64 excess process page faults can flag harm. Page faults include soft faults. These comparisons cannot establish cause or a user-visible speedup.
- Return to the same process and window within 30 minutes for up to eight seconds of feedback. A confirmed stall adds six risk points. Two replies within the feedback window after a quick return (within a minute) add two. For later responsive returns, a worse comparison adds three and every two flat comparisons add one. A better comparison removes one only after at least three minutes away. No return earns no credit.
- Each point adds 30 seconds of waiting, capped at 15 points. The 18 built-in entries retain return timing and separate risk scores per priority mode.

### Checking returns over 14 days

**Status → Details → 14d returns** counts verified returns to the same window and process instance 3–30 minutes after a change, across the last 14 UTC days including today. A confirmed stall or two replies with at least two seconds elapsed since return qualify within the first eight seconds. A pending observation blocks another change for that entry until resolved, interrupted or expired.

- **RAM kept** requires a positive initial comparison and private resident memory still at least 1 MiB below the pre-change level on return. **Rebound** means the remaining difference fell below that threshold. Rebound earns no reduction in risk.
- **CPU clean** means a better initial response comparison and a responsive return. It cannot establish sustained CPU savings. **Flat**, **adverse** and **skipped** count neutral, adverse and inconclusive observations. Interrupted observations and absent returns are omitted.
- Eight daily counters occupy 112 bytes, capped at 255 per category per day. Existing 864-byte records are read and upgraded at the next save. Older clients cannot read the new format. No raw measurements or process IDs are persisted. No additional timer or background process.


Open **Settings → Service activity** after about 35 seconds with learning enabled. Sampling starts after 20 seconds. Normally every 15 minutes, two readings 15 seconds apart match process IDs and creation times. Each shared host counts once. Total private commit and CPU time cover measurable hosts. These figures cannot establish reclaimable RAM or overall CPU percentage.

The monitor checks direct dependency links separately, including for hosts with unreadable CPU counters. It checks up to 256 service names shorter than 80 UTF-16 units in batches of up to 12, using existing wakeups. The report counts completed checks and services with prerequisites or active dependents. Unknown or absent links never authorize a service change.

For the busiest CPU host the report shows read/write volume when available, one representative service and counts of its direct prerequisites and active dependents. Shared host usage cannot be attributed to one service. Windows may omit inaccessible services. The monitor requests read access only, never stops or reconfigures services and checks visible service hosts before adjusting background app priorities. Pause learning to stop service sampling. Automatic updates have their own control.

## Startup suggestions

**Settings** shows the strongest candidate. Select it and confirm to open Windows Startup Apps. Check whether it is enabled and whether you need background downloads, sync or playback. MemoryWatch never disables startup entries automatically.

In **Settings → Trim startup**, choose **Disable** for the suggested client. Review the displayed command and arguments, then confirm. Only that per-user Run entry is removed. Running applications, services and scheduled tasks stay untouched.

**Restore** uses a separate plain-text backup of the original command and arguments under HKCU\Software\MemoryWatchLite\StartupUndo. Pausing learning preserves this backup. Review the command before restoring. If a changed entry is detected the operation stops. Windows startup preferences still apply after restoration. An app may recreate its own entry.

Recognized per-user Run entries cover Steam, Spotify, Epic Games Launcher, GOG Galaxy, Battle.net and EA Desktop. Matching refreshes roughly every five minutes during active observation. One running process must match the registered path in this Windows session. This cannot prove the app launched at sign-in.

- Counting a high-cost day requires 20 foreground observations and at least 15 minutes since the first observation. A suggestion needs seven distinct high-cost days including today within the last 14 UTC days, without observed direct or indirect use.
- Private resident memory must stay at or above 1/64 of physical RAM (bounded to 96–384 MiB), or CPU must average at least 5% of one logical processor, across three consecutive 30–45 second intervals. The same metric must qualify throughout. Longer gaps reset the series. The latest qualifying measurement must be at most 45 seconds old.
- On an 8 GiB PC a quiet 8 MiB tray app falls below both thresholds. A sustained 256 MiB client can qualify if all other conditions hold. Having a tray icon carries no weight.
- The larger sustained load relative to its threshold determines rank. More high-cost days break ties. At most one suggestion appears. Displayed values are conservative sample minima. They do not predict the savings from disabling startup.

### Indirect use

**Status → Details → Indirect use** counts currently protected relationships and cumulative network signals. The monitor checks whether a tracked startup client or background app is the foreground process’s parent. It also looks for a quiet provider becoming active across two separate switches to the same app, 15 seconds to 30 minutes apart. A burst requires at least 60 ms of CPU time or 128 KiB of combined reads and writes.

The foreground app can connect to a tracked client directly or both can connect to the same Windows service. On existing active wakeups at least 20 seconds apart, the monitor matches both ends of established IPv4 and IPv6 loopback connections. A service must be running in its own process. The same relationship must appear twice, 20–45 seconds apart, with increased read/write bytes for every participant. Focus changes reset the comparison.

Process counters include file access. Unrelated I/O could therefore trigger protection on an idle connection. No packet contents are read and no addresses or ports are saved. The monitor keeps up to 32 process pairs per snapshot. Local peer matching excludes incomplete tables, shared service hosts, UDP and remote endpoints. Known VPN clients remain separately protected.

These signals can correlate by chance. They can only suppress an action. A linked background process is protected against priority changes for 30 minutes. A supported startup client receives a daily indirect-use flag. Short activity, dependencies through a separate service and activity between samples can be missed.

## When an app briefly stops responding

Open **Status → Details** to see the session count and latest incident. The last line for a stall shows the app when available, seconds since detection, resource clues and available RAM at confirmation. **Busy UI** means the window thread used at least 80% of one logical processor. **High CPU** means at least 85% system load. **Low RAM** uses the same 5% reserve described below. These clues can overlap. **Unclear** means no measured signal crossed a threshold or data was unavailable. None establishes a root cause.

With **Learn app switches** on, the monitor sends a [Windows WM_NULL message](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendmessagetimeoutw) every two to four seconds during activity. Two 180 ms timeouts on the same foreground window, with a 300 ms pause, count as one episode. After 20 seconds without input it checks the last input time every 5–15 seconds until activity resumes. Pausing learning clears the result and stops probing. No input content, window titles or incident files are collected.

Very short stalls between samples, a frozen tab inside a responsive browser and delays in inaccessible windows can go undetected. Probing never changes the app's priority. Browsers remain outside automatic optimization.

## Learning performance alerts

With learning enabled, Live compares system-wide CPU load between foreground switches to your session baseline. Eight valid intervals warm up the model. A warning needs at least three consecutive intervals spanning 15 seconds or more, each at 85% or higher and 20 percentage points above the current baseline. CPU warnings have a 30-minute cooldown. Windows can suppress notifications. During memory pressure CPU alerts stay silent. The tray icon turns amber. Confirmed pressure triggers an automatic eligibility check and, if enabled, a temporary memory priority hint for the monitor itself. No memory pop-up or click is required.

Details shows the learned CPU average when available. Quiet desktops with no app switches may miss a sustained load. A warning is a prompt to check Task Manager, not attribution to an app. No process is changed by an alert.

## Automatic background optimization

**Settings → Automatic optimization** is on by default. In **Settings → Excluded apps**, check **All other discovered apps** to restrict evaluation to the built-in profiles. Checking a name marked **(session)** protects that executable name for this monitor session. Exclusions govern priority changes. Learning has a separate switch.

### Discovering minimized apps

With learning and automatic optimization on, the monitor reuses active-session wakeups to inspect up to 16 distinct minimized processes no more than once every 30 seconds. **Status → Details** reports the latest scan. **Minimized** counts inspected processes, **supported** counts initial matches and **idle** counts newly discovered instances with sustained inactivity. These counts do not indicate changes made.

- For built-in profiles, an already minimized instance must keep the same window, PID and creation time with unchanged CPU time and I/O operation counts over at least two minutes. A gap over 45 seconds resets the evidence. Discovery alone only permits consideration for a memory hint. All memory hints require at least 16 MiB of private working set.
- The monitor remembers one recently focused instance per supported executable for up to 30 minutes. Ranking favors time beyond the learned wait, private footprint and prior foreground use. Elevated targets, service hosts and processes with children are skipped. Another 15-second idle check precedes a change.
- Built-in profiles cover Notepad, Paint, Calculator, Photos, Character Map, SumatraPDF, IrfanView, ImageGlass, XnView MP, JPEGView, XPS Viewer, XnView Classic, FastStone Image Viewer, Honeyview and WinDjView. The 18 entries include variants. These names cannot fall back to dynamic discovery to bypass a path check or exclusion.

### Automatic discovery beyond the profiles

- Up to eight more executable names can be tracked at a time. Candidates are minimized desktop apps under Program Files or Program Files (x86) on drive C, running at normal priority in the same logon session. Custom locations, long or non-ASCII relative paths, elevated or critical processes and Windows job members are skipped. At final confirmation the parent PID must match the desktop shell, the process must have no children and the service check must pass.
- Known browsers, developer tools, media apps, communication and transfer tools, and names or folders suggesting sensitive tasks are filtered out. These heuristics cannot identify every workload. Exclude critical applications.
- Memory hints require three minutes of unchanged CPU time and I/O counts for the same window and process. Both modes require stable private working set in whole MiB at or above 32 MiB. Gaps over 45 seconds reset the evidence.
- CPU eligibility allows light work over the same three minutes, at most 2% of one logical processor in each interval, with unchanged I/O counters. Some CPU work must have been observed in the last 90 seconds. A fully idle process needs no CPU adjustment. A CPU risk score of six or more blocks further CPU trials for that candidate.
- Before applying either change to a new candidate and at scheduled checks during the change, the Rust monitor checks local IPv4 and IPv6 [TCP](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedtcptable) and [UDP](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedudptable) ownership tables. A matching endpoint, including a listener, or an unsuccessful check skips the change or requests restoration. The scratch buffer is capped at 128 KiB. No addresses are saved. No additional timer or service is installed.

### Apps you use indirectly

An unopened window alone does not establish that an app is unnecessary. For example, browsing files over a VPN can use a service without bringing its client to the foreground. Known VPN, messaging and browser apps are filtered out of dynamic discovery. Windows services are never stopped. Preferring one browser does not change another browser’s startup setting. A supported game client may prompt a startup review. Changing its entry requires confirmation.

Endpoint checks are per process and per sample. They cannot attribute traffic handled by another service and can miss short connections between checks. Use **Settings → Excluded apps** for critical workloads.

No training step is needed. The local model starts with a two-minute grace period after you leave an app. After two observed returns it adapts the delay using recent return times. Rapid switches extend protection across apps. **Status** shows **Rapid switching** when the recent pace is high.

Returning within one minute of a confirmed hint adds extra protection for that app. Repeated quick returns increase it in three steps. Returning at least three minutes after a later hint reduces it by one step. Silence earns no credit. Uncertain focus or a detected sleep gap cancels pending observations. Return protection uses foreground events and no cloud model.

### EcoQoS and CPU priority

With **Automatic optimization** enabled, a recent CPU sample must reach 85% and exceed the learned baseline by at least ten percentage points after eight valid intervals. The app needs at least two observed returns, a low quick-return score and no extra protection penalty. Rapid switching, active work and the predicted next app block CPU changes.

The app must remain minimized through a 15-second check and 10-second control. Built-in profiles must be idle. Dynamic CPU candidates must remain within the light-work limit with unchanged I/O counts. System load must still average at least 75% during confirmation. Only normal-priority processes with Windows-managed throttling qualify for [EcoQoS](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation) and below-normal CPU priority for up to about ten seconds. CPU and memory hints are mutually exclusive per target. Excess activity, foreground return or a load sample below 60% triggers early restoration. External priority changes are respected. **Status → Details** counts EcoQoS applications. A forced monitor exit can prevent restoration.

At low headroom (5% of RAM, bounded to 128–1024 MiB), a discovery pass, foreground change or Windows memory signal can start an idle check. All visible windows must be minimized. Live protects the active app and predicted next app. It checks process creation time and for memory hints requires unchanged CPU and I/O counters for 25 seconds. Only one instance can receive a below-normal memory hint at once, for up to ten seconds under normal scheduling, with a two-minute cooldown. Returning to the app, activity, recovery or opening the menu requests restoration. **Status → Details** shows idle checks and applied hints.

The automatic switch, built-in exclusions and group exclusion are saved in BackgroundV1 under HKCU\Software\MemoryWatchLite for this Windows account. Individual session exclusions and the dynamic candidate table are cleared when learning is paused or the monitor exits. Aggregate 14-day return counts contain no app names.

Windows decides which pages to reclaim. Reading them back can cause delays. A forced monitor exit or failed restore can leave priority lowered until the target exits. Use normal Exit. The program never suspends apps, purges working sets or changes your power plan.

## Local learning and controls

**Learn app switches** is on by default. Portable and installed copies share HabitsV1 under HKCU\Software\MemoryWatchLite. The local record contains four bounded comparison records, disk and return summaries, numeric hashes of up to 24 executable names, transition weights, return protection scores, a RAM size bucket and daily direct use, indirect use and sustained cost flags for supported startup clients. Hashes are unencrypted and can be matched against known names. This summary excludes window titles, keystrokes, URLs, executable paths and individual events. The optional startup undo backup is separate. No telemetry.

Changes are saved at first observation, about every five minutes during switching, disk or energy learning and on normal exit. On load, weights halve per full week since the last save. Records at least 30 days old are ignored. Predictions require the destination to be observed again this session. Turning learning off erases the summary and pauses monitoring and automatic optimization until you turn it on again. **Monitor memory hints** controls the monitor's own memory priority. Upgrading preserves compatible v0.33.0 history. Power profile storage starts with v0.34.0. Relationship pairs and process IDs stay in memory.

The 1–2 MiB design target covers private resident memory. [Measurements](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.69.0/BENCHMARK.md) describe test conditions and limits. [Developer diagnostics](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.69.0/DIAGNOSTICS.md) remain in the source repository.

[Noncommercial license](https://github.com/EzerchE/MemoryWatch-Lite/blob/v0.69.0/LICENSE) · [Support development](https://buymeacoffee.com/ezerche)
