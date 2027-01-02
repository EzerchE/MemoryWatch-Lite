# Changelog

## 0.69.0

- Compare six thresholds on matched observations per profile and category. Keep up to 20 results per category across restarts.
- Select by F1 after sufficient multi-day evidence. Retain the short-term adjustment when evidence is sparse.
- Show comparison counts, selected categories and current floors in English and Turkish. Preserve v0.68.0 history.

## 0.68.0

- Score missed growth and foreground stalls alongside hits and false alarms. Use one reference opportunity per growth streak.
- Adjust thresholds in both directions from the balance of false alarms and misses, independently per profile and category.
- Show precision, missed counts and recall for eligible observations. Preserve v0.67.0 calibration while excluding legacy outcomes from these metrics.

## 0.67.0

- Score sustained private commit growth and 15-second foreground freeze forecasts separately. Skip incomplete observations.
- Adapt warning thresholds from the last eight completed outcomes per category and app profile. Keep independent stall protection.
- Display precision with counts and adjusted foreground thresholds. Preserve v0.66.0 baselines and save only completed scores.

## 0.66.0

- Learn up to 16 local app group baselines across sessions. Migrate older records and discard stale profiles on load.
- Flag sustained private commit growth for stable groups and watch for rising response latency during unusual resource demand.
- Show risk and monitoring actions in English and Turkish. Keep predictions advisory and temporarily pause optional work during freeze risk.

## 0.65.0

- Group related processes during live scans using session, parent, creation time and executable identity. Follow WebView2 ancestry to the host where possible.
- Report group CPU, busiest GPU engine, private resident RAM and read activity. Protect group members and use foreground demand to rank verified actions on other apps.
- Pause optional discovery and interventions for slow, resource-intensive foreground groups. Test recovery, independent instances, invalid ancestry and cross-engine accounting.

## 0.64.0

- Track recent CPU, GPU, private resident memory and read I/O by process during incident scans. Show leading contributors in English and Turkish.
- Compare eligible CPU and memory actions under simultaneous pressure. Weight verified outcomes by current demand and protect active GPU or I/O work.
- Test GPU process attribution, short bursts, identity reuse, evidence expiry and action ranking. No new persistent process identifiers, driver or polling timer.

## 0.63.0

- Combine CPU, GPU engine running time, system volume read latency, paging and RAM pressure on the existing monitoring schedule.
- Reduce optional discovery and request monitor EcoQoS under sustained pressure. Pause background changes during GPU or disk pressure and keep existing eligibility and restoration safeguards.
- Report simultaneous pressure signals in English and Turkish. Add synthetic aggregation, malformed data, burst rejection and disk recovery tests.

## 0.62.0

- Compare a completed EcoQoS hint with one read-only observation of the same process under similar conditions during cooldown. Only matched benefits can shorten waits.
- Store outcome counts, caution and evaluation time per recognized app and power source. Upgrade older history and expire inactive records after 14 days.
- Show net changes and outcome totals in English and Turkish. Keep pending comparisons in memory only.

## 0.61.0

- Compare Windows zone temperature, CPU frequency and foreground replies around a completed thermal hint. Show signed differences and retry delay in English and Turkish.
- Learn session-only retry intervals per recognized app and power source. Discard incomplete, interrupted or mismatched evidence. Restore early on a confirmed foreground stall.
- Reuse existing measurements. Add isolated decision tests and a read-only comparison counter for desktop QA.

## 0.60.0

- Attribute sustained CPU demand during Windows thermal events using the existing process table. Display the possible contributor and thermal action in English and Turkish.
- Allow one short EcoQoS hint for an eligible minimized app with a verified CPU profile. Recheck identity, activity, endpoints and power, then restore through the existing rollback path.
- Add isolated CPU, I/O, stale evidence, service exclusion and EcoQoS restoration checks. No new driver, persistent history or sensor dependency.

## 0.59.0

- Measure warning precision with a lower bound and compare early warnings with a one-sample delay before allowing deferral.
- Migrate local thermal profiles with eight extra bytes total. Pause optional application discovery during heat protection.
- Show labeled component temperatures when a Windows zone is unavailable. Support Core Temp, GPU-Z, additional HWiNFO names and units, and a second NVMe query path.

## 0.58.0

- Combine interval CPU frequency, system load and Windows zone trends in Rust.
- Defer a borderline warning after a previous false alarm when both CPU load and frequency drop. Stop deferring for the affected session profile after a missed onset within the observation window.
- Display MHz and deferrals in Details. Keep direct thermal protection and the existing history format.

## 0.57.0

- Learn separate thermal onset temperatures for Windows zones on AC and battery.
- Measure forecast precision, hits, false alarms and missed events. Censor interrupted or ambiguous observations.
- Adjust the warning threshold and look-ahead while keeping the existing heat guard.
- Add 72 bytes of bounded local history and migrate MW52 records.

## 0.56.0

- Read optional HWiNFO SM2 component temperatures without CSV files.
- Report Windows thermal throttling separately from electrical current limits and unavailable data.
- Forecast a rising heat risk from consecutive Windows zone samples and CPU load. Reuse the monitor's existing heat guard.

## 0.55.0

- Show the hottest detected CPU, GPU, SSD and board I/O reading per group with a source label in Details.
- Read explicit Windows zones, WDDM adapter temperatures and system SSD telemetry. Back off when unsupported.
- Recognize optional local LibreHardwareMonitor daily CSV data. Ignore stale, incomplete and unsupported readings. Keep heat protection independent.

## 0.54.0

- Track CPU cycles and useful results for four types of routine analysis.
- Defer costly, low-yield checks without changing stall confirmation and restoration deadlines.
- React to Windows power status and automatic resume events.
- Support high precision and standard Windows thermal zone readings, with bounded multi-zone queries and automatic retry.

## 0.53.0

- Adapt the existing responsiveness timer to repeated fast replies and idle checks.
- Skip one expensive context pass only after checking current CPU and memory conditions. Back off empty app discovery scans.
- Resume faster checks after foreground or pressure changes. Keep stall confirmation and priority restoration deadlines independent.

## 0.52.0

- Compare normal and temporarily reduced memory priority on matched application returns.
- Use window reply time, process reads and faults to learn when to keep normal priority on AC or battery.
- Store up to four local comparisons and display the latest matched timings in English and Turkish.

## 0.51.0

- Restore disk latency, paging cost and per-app return summaries from the existing local history.
- Protect likely working-set reuse after repeated slow returns during costly paging. Fast returns reduce confidence.
- Add 204 bytes to the checkpoint, with older record migration, age checks, slot eviction and pause/reset coverage.

## 0.50.0

- Learn typical Windows volume read latency and system paging read cost in memory during each session.
- Require two consecutive expensive intervals before adding an idle margin to memory priority changes. Expire the margin after 12 seconds without a fresh sample.
- Show the estimate, page input rate and extra wait in English and Turkish. Reuse the current sampling schedule without synthetic disk traffic.

## 0.49.0

- Replace the second process observation table and reduce normal snapshot padding to one page.
- Adjust idle eligibility with compression load and foreground latency. Pause exploration near the system commit limit and after confirmed stalls.
- Show system commit headroom, aggregate page file usage and additional idle time in English and Turkish. No global configuration changes.

## 0.48.0

- Sample Windows compression process CPU with short-lived, size-limited process accounting snapshots. Keep the existing direct reading as a fallback.
- Calibrate next-app predictions using up to eight prior results per source app. Retain safety protections while relearning.
- Adjust return protection using observed timing errors and show both measures in English and Turkish.

## 0.47.0

- Learn return intervals and first window reply times for up to 24 apps per session. Defer memory priority changes around predicted returns.
- Combine expected RAM demand with local packed-model timing and optional Windows compression process CPU samples. Keep unknown readings distinct from zero.
- Expose the measurements in English and Turkish. Preserve v0.46 profiles and rollback rules.

## 0.46.0

- Enable guarded learning trials by default with a persistent opt-out, two exploratory changes per session and at least 30 minutes between them. Repeated interventions still require verified evidence.
- Reject unstable controls and require fresh power context and endpoint checks for exploration.
- Pack the 24 × 24 transition table losslessly in 168 bytes. The persistent format stays compatible with v0.45.

## 0.45.0

- Require repeated matched gains and successful returns on the current power source before automatically changing another app’s priority.
- Provide an opt-in budget of six reversible trials per process session. Preserve pressure checks, exclusions, cooldowns and rollback.
- Reuse the local history size. Discard unverified legacy positive days while preserving adverse evidence.

## 0.44.0

- Observe 10 seconds without intervention after idle qualification. Recheck eligibility before the temporary change and compare the next 10 seconds.
- Show measured response differences and trend-adjusted RAM changes in English and Turkish. Reject mismatched periods and require memory gains above both prior trends.
- Keep the existing profile format and return checks.

## 0.43.0

- Learn from 14 UTC days of matched returns per app and resource. Require repeated favorable days for a profile bonus and extend retry delays after weak or adverse returns.
- Display the return check separately from the immediate outcome in English and Turkish.
- Migrate v0.42 profiles without inferring past daily results. Add 272 bytes to the local history record.

## 0.42.0

- Adapt dynamic profile capacity to visible RAM and recent usage. Keep active retry holds and migrate compatible v0.41.0 histories.
- Show the reason, action and observed benefit of the latest background trial directly in the native status panel, in English and Turkish. Distinguish missing evidence from measured results.

## 0.41.0

- Restore separate CPU and memory outcomes for up to eight dynamically discovered installations. Bind results to a metadata fingerprint, recheck before trial and protect active cooldowns.
- Show active dynamic profile counts in Turkish and English. Migrate older records and keep live process identities and per-session exclusions out of the new storage.

## 0.40.0

- Compare first-minute and later sign-in CPU samples. Restrict trials during slow sign-in to one recent, matching, verified offline candidate.
- Retain per-application CPU and memory results and retry limits for built-in identities. Preserve earlier sign-in records, ignore expired profiles and keep dynamic identities in memory.

## 0.39.0

- Rank eligible background trials using separate recurring CPU and memory events, verified process identities and fresh non-service evidence.
- Require offline endpoint checks for repeat trials. Learn from paired outcomes, pause retries after weak or harmful results and show session totals in both languages.

## 0.38.0

- Show possible process and dedicated-service contributors to slow sign-in, sustained CPU load and memory pressure in English and Turkish.
- Match PID and creation time, compare two intervals, report shared hosts conservatively and keep evidence local to the session.

## 0.37.0

- Learn time to sustained low load after automatic launch separately on AC and battery. Show a bilingual warning and compare against the previous median.
- Save up to five completed durations per source in the local checksummed record. Exclude interruptions and manual launches. Migrate existing power profiles.

## 0.36.0

- Summarize peak sampled CPU, minimum available RAM and pressure observations during the first five minutes of a sign-in launch.
- Count sustained CPU and memory-pressure events independently using existing samples. Show bilingual details and live status. No new timer, background worker or disk log.

## 0.35.0

- Use per-source CPU and switching history for quiet periods and bursts. Adapt monitor EcoQoS, stall checks and service surveys without changing Windows power plans.
- Share one persistent Turkish or English preference across setup, menus, panel, details, notices, license, reports and update messages. Render service results in the current language.
- Test native menu and setup language changes in both directions, plus AC and battery policy transitions.

## 0.34.0

- Save separate AC and battery usage averages in the existing checksummed user history. Preserve compatible earlier records and expire each power profile independently.
- Report profile restoration and unavailable history in the native panel. Skip repaints when the displayed status has not changed.
- Add a visible-panel desktop test and cross-process profile checks. Temporary readings and actions remain session-local.

## 0.33.0

- Learn active CPU load and switching pace separately on AC and battery. Back off in quiet periods and protect bursts of interaction.
- Replace the nested status menu with an on-demand English and Turkish Win32 window. Sort by severity and show actual actions, pending readings and monitoring states.
- Keep technical details behind D and move service tools, startup review, About and License to Settings.

## 0.32.0

- Add Rust tunnel traffic and remote route checks using existing wakeups and temporary network table storage. Resolve preferred interfaces by index even on systems with many virtual adapters.
- Defer background priority hints for 45 seconds on substantial bidirectional activity. Require separate ownership and process activity for app-specific safeguards.
- Add session counters to Status. Keep startup history compatible and avoid recording network destinations.

## 0.31.0

- Match local TCP peers and indirect paths through a dedicated Windows service in native Rust. Require repeated observations and process I/O progress before protecting a tracked app.
- Show cumulative network signals in Status. Reuse the existing daily indirect-use flag without persisting endpoints or adding timers.
- Exercise IPv4, IPv6, service eligibility, activity resets and a live two-process loopback fixture.

## 0.30.0

- Rank startup suggestions by sustained private working set or CPU cost. Require fresh evidence and seven high-cost days. Suppress brief spikes and inexpensive tray clients.
- Protect background apps linked to foreground processes by parentage or repeated bursts after switching. Mark inferred usage for supported startup clients.
- Use existing Windows observation wakeups. Keep the 1,005-byte history, migrate compatible data and reset old single-sample cost flags.
- Keep startup changes subject to explicit confirmation.

## 0.29.0

- Extend reversible EcoQoS and below-normal CPU priority to eligible dynamically discovered apps after observed returns, three minutes of light CPU activity and pressure confirmation.
- Keep memory and CPU eligibility separate. Block risky CPU trials and protect known connectivity, browser and messaging tools.
- Veto dynamic changes when the target owns a local TCP or UDP endpoint or the check fails. No address logging or continuous network monitoring.
- Preserve startup confirmation, existing history and exclusions.

## 0.28.0

- Discover minimized desktop apps outside the 18 built-in profiles. Eight bounded session slots use existing wakeups.
- Require stable private memory, three minutes of unchanged CPU and I/O counters, process identity checks and a final idle check. Only reversible memory priority changes are eligible for these candidates.
- Add session exclusions and a persistent group opt-out. Preserve built-in exclusions and the local history format.
- Add an isolated, timed discovery test with a dedicated Windows process.

## 0.27.0

- Add five viewer entries with path checks and individual exclusions. Preserve previous exclusion bits.
- Check for memory rebound and responsive returns 3–30 minutes after a temporary priority change. Keep pending observations separate by app.
- Show a 14-day summary in Status. Migrate the previous local history and retain return timing across all 18 entries.
- Add a delayed Windows fixture test and Rust tests for expiry, saturation, adverse outcomes and migration.

## 0.26.0

- Compare idle and temporary priority periods in Rust using target memory trends, page faults and existing foreground response checks.
- Show better, flat, worse and skipped comparisons in Status. Repeated neutral results or adverse evidence can extend future waits after a verified return.
- Keep existing history, app exclusions, rollback and power settings. No additional timers.

## 0.25.0

- Learn separate battery discharge and thermal-zone baselines in Rust. Skip unavailable telemetry.
- Request reversible monitor EcoQoS and adapt inspection intervals without changing system power settings.
- Show device draw, zone temperature and current mode under Status. Keep energy history in memory only.

## 0.24.0

- Discover already minimized instances with bounded, session-local Rust checks. Require sustained idle evidence and actual memory pressure.
- Rank candidates by learned return protection, idle time and private footprint. Skip elevated targets and processes with children.
- Add exclusions for ImageGlass, XnView MP and JPEGView. Persist their risk scores without increasing the 864-byte history record.

## 0.23.0

- Handle confirmed memory pressure silently with the existing safety checks and tray indicator.
- Detect likely games, meetings, presentations and same-session build tools. Defer background adjustments during sensitive work.
- Add remaining commit capacity to RAM forecasts. Predict sustained system-volume throughput and score it against the next valid reading.
- Show context and disk status in the existing tray menu. Use Rust and native Windows APIs without new timers or persistent data.

## 0.22.0

- Recognize foreground categories and rapid switching. Defer and restore temporary background adjustments in sensitive contexts.
- Estimate short-term memory pressure from consecutive drops and a session-local per-category baseline. Reuse existing wakeups and show the forecast in Status.
- Move the passive test's external memory, CPU and I/O sampler to a QA-only Rust worker.

## 0.21.0

- Learn separate per-app delays for memory hints and EcoQoS from verified returns, response checks and pressure recovery. Reuse the existing history size and wakeups.
- Offer the optional admin report only for incomplete service coverage. Compare coverage and rank sustained CPU load across two intervals with no service changes.

## 0.20.0

- A one-shot Rust worker in the same executable replaces the PowerShell updater. Uses Windows HTTPS and CNG and retains the signed v2 release format.
- Verify the staged image before requesting a clean stop. Check readiness, restore on failed launch and clean the matching backup after successful handoff.
- Add an optional administrator service report in a separate process. No service changes or automatic elevation.

## 0.19.0

- Check for a newer signed release once after installed Windows sign-in launches. The check is silent and enabled by default with sign-in. Disable it independently in Settings.
- Show read-only service host CPU time, private commit, I/O and dependency counts in Status. Count shared processes once and skip visible service hosts before changing app priorities.
- Test legacy sign-in migration, opt-out, silent launch, update verification and rollback in isolation.

## 0.18.0

- Apply temporary EcoQoS and below-normal CPU priority to eligible idle apps under sustained load. Respect learned return patterns, existing settings and exclusions.
- Add Settings → Trim startup with named confirmation and local undo for supported sign-in entries.
- Test CPU rollback, external priority changes, startup removal, conflict detection and restoration using isolated fixtures.

## 0.17.0

- Remember weighted app transitions and return protection in an 864-byte per-user summary. Pause learning to erase it and persist the pause.
- Show one optional startup review in Status based on repeated memory observations, available hardware and foreground use. No automatic startup changes.
- Test learning across two processes and reject stale or corrupt history.

## 0.16.0

- Detect repeated foreground window timeouts and show the latest episode in Status. Pause learning to stop checks and clear the result.
- Compare UI thread usage, system CPU and available RAM during a delay. Unknown evidence stays inconclusive.
- Added a hidden-window test for confirmation, interrupted samples, duplicate suppression and recovery.

## 0.15.0

- Learned switching pace and per-app return patterns now adjust how long automatic optimization waits after a verified departure.
- Confirmed hints followed by quick returns increase protection. Delayed returns after later hints gradually reduce it.
- Added a rapid-switching indicator inside Status. No new controls, polling loops or saved usage history.

## 0.14.0

- Replaced manual background selection with automatic discovery of supported foreground instances. Enabled by default.
- Added persistent **Automatic optimization** and **Excluded apps** settings. Check an app to keep its priority unchanged.
- Added counts for idle checks and background hints. Retained the single executable and signed updates.
- [Support development](https://buymeacoffee.com/ezerche)

## 0.13.0

- Download one executable. The first dialog offers portable mode, per-user installation and optional Windows sign-in.
- Five tray entries with separate Status and Settings submenus. CPU alerts can be muted without clearing learning.
- Direct signed EXE updates use update-v2.txt. Install this version manually once when upgrading from v0.12 or earlier.
- [Support development](https://buymeacoffee.com/ezerche)

## 0.12.0

- Added a manual, one-click GitHub update with pinned release signatures, ZIP and image verification, graceful restart and startup recovery.
- Added local CPU baseline learning, burst rejection, cooldown and memory-alert precedence.
- Kept the portable ZIP to one EXE and a bilingual README. [Support development](https://buymeacoffee.com/ezerche).

## 0.11.0

- One portable executable and a bilingual README with the license. The tray menu offers optional per-user setup and a separate sign-in switch.
- Select one supported idle app per session. Live checks minimized windows, predicted use, available RAM and activity before briefly lowering its memory priority.
- Added versioned Windows file details and voluntary [Buy Me a Coffee support](https://buymeacoffee.com/ezerche) in the tray and About dialog.
- Developer diagnostics remain available from source. No external utility is needed for Live.

## 0.10.0

- Live can temporarily lower its own memory priority when a learned app transition coincides with limited headroom. Includes a cooldown, early restoration, a session toggle and counters.
- Removed the power-source query from the foreground event path. Menu and pressure decisions still use current power data.
- Added a hidden isolated replay to verify restoration on Windows without generating memory pressure or changing the foreground app.

## 0.9.0

- Live adjusts the confirmation of Windows memory pressure using device capacity, available RAM, power source, recent CPU load and learned foreground contexts.
- The tray menu shows the threshold and its source. Pausing learning clears session and app estimates.
- Added replay checks for hardware differences, workload changes, stale readings and the effect of predicted app context. No new timers, services, persisted data or controls over other processes.

## 0.8.0

- Added a bounded next-app model to Live. It learns from Windows foreground changes in the current session without a polling timer.
- Added prediction scores and a control to pause observation and clear the session in the tray menu.
- Added deterministic replay tests and an isolated aggregate benchmark. No change to the separate Reclaim profile or to other applications.

## 0.7.0

- Tray.exe now runs Live. It waits for Windows memory signals and adjusts notification timing with a small session model. No periodic app scanning or CSV logging in Live.
- Removed the browser extension and its test harness. Browser memory saving remains independent.
- Added an external resource sampler and isolated test builds that leave the installed monitor running without extra tray icons.
- Preserved the separate sampled modes, WebView2 adapter and existing Reclaim profile format.

## 0.6.0

- Added a manual Chromium extension with one-page selection, a second confirmation and checks for interactive content.
- Added an optional WinForms WebView2 adapter for disposable hidden controls.
- Added Tray.exe as a separate read-only mode with pressure alerts and an exit menu. The default executable remains tray-free.
- Added isolated Chromium and WebView2 integration tests and measurements.

## 0.5.0

- Reclaim now saves completed profile summaries and restores application backoff across restarts. Added local state validation, failure reporting and reset instructions.
- All monitor modes now allocate process history pages on demand and decommit unused pages after compaction.
- Added process restart tests, malformed-file checks and a five-minute paired memory pool benchmark. The default mode remains read-only.

## 0.4.0

- Reclaim ranks eligible helpers using six samples and five-minute feedback per browser or WebView2 launcher. A poor result lowers the score. Two weak results pause that profile for 30 minutes.
- Added selection and follow-up fields to apps-v4.csv and View.ps1. Profiles live in memory for the current run. Previous logs stay separate.
- Extended paired self-trim tests to five minutes with deliberate reuse and control-adjusted reporting. Read-only mode remains the default.

## 0.3.0

- Added a local WebView2 launcher breakdown with creation-time checks and an unresolved group.
- Reclaim now selects the largest eligible private working set per pass. All idle, pressure and cooldown limits remain in place.
- Added host reconciliation tests and paired 4 MiB and 16 MiB self-trim probes.

## 0.2.0

- Added optional, rate-limited reclamation of idle helper working sets with a follow-up measurement and rebound guard.
- Added per-process commit trend warnings using six five-minute windows and synthetic trajectory tests.
- Added an isolated control/treatment benchmark for developers.
- Switched to apps-v2.csv to avoid mixing incompatible column layouts. The default executable remains read-only.

## 0.1.0

- Portable Windows x64 release with read-only monitoring by default.
- Added local application groups, private working set and commit metrics, pressure thresholds and rolling growth indicators.
- Added optional adaptive helper priority control, a stop utility and self-tests.
- No automatic startup registration. No telemetry.

## Planned work

- Validate long-running workloads across hardware configurations.
- Attribute embedded browser memory to host applications without counting it twice.
- Separate startup peaks from sustained growth across multiple sessions.
