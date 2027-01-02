# Responsiveness and memory efficiency

## Criteria for future interventions

Compare matched workloads with and without each change on the same hardware, with power mode held constant. Separate battery and plugged-in runs. Record RAM capacity, storage type and workload. Keep [useful pages](https://learn.microsoft.com/en-us/windows/win32/memory/working-set) resident when memory pressure is low. For repeatable workloads, measure median and p95 time from switching back to an app until it responds to a known action. Track sustained pressure duration, hard faults requiring storage reads, read bytes, CPU time and energy where available. More free RAM alone earns no credit. Reject changes that introduce stalls, lose state or interrupt background work. A foreground event alone cannot establish readiness.

These are evaluation criteria. Live does not time user actions or collect system-wide disk traces.

## v0.69.0 Multi-day threshold selection

Read-only QA observer on a live Windows desktop. The panel test used simulated sign-in with about 75 seconds of panel display. No reboot or induced pressure on user applications.

| Run | Mean private resident KiB | Sampled peak KiB | Snapshot peak KiB | GPU query peak KiB | Peak sampled commit KiB | CPU ms |
|---|---:|---:|---:|---:|---:|---:|
| 60 s, tray | 1550 | 1608 | 1976 | 1728 | 2204 | 109.375 |
| 120 s, panel trial | 1429 | 1728 | 1984 | 1908 | 2480 | 656.25 |

Both trials ran on battery. The tray run observed 15 switches and 31 foreground probes without a group scan. The panel trial recorded 49 probes and 24 group observations, with 15 updates across 8 profiles. No stalls, background interventions or completed threshold comparisons occurred. These short runs establish resource use only. The effect on future field accuracy remains unknown.

Controlled Rust replay used synthetic UTC dates. At the 64 MiB starting floor, equally frequent continuing and flat outcomes all crossed the floor. A floor of 80 MiB separated the two perfectly in that fixture. Selection stayed off during the single-date period and switched to 80 MiB with the second date. After the rolling series changed, it selected 64 MiB. Ties, fewer than three positive cases and a lead below five F1 points did not trigger a switch. The test also checked expiry, context cancellation, window outcomes, profile isolation, a saved 80 MiB choice read by a separate process and migration from MW68. The idle comparison lacked a matching context.

The 333 KiB release executable includes the updater. A separate update check took 156.25 ms CPU over 883 ms with 12,996 KiB peak total working set and 2,852 KiB sampled commit. The resident target measures the monitor's private working set.

## v0.68.0 Precision, recall and adaptive thresholds

Read-only Windows desktop QA observer on AC. Panel trials simulated sign-in and requested about 75 seconds of panel display. No restart or deliberate pressure on user applications.

| Run | Mean private resident KiB | Sampled peak KiB | Snapshot peak KiB | GPU query peak KiB | Peak sampled commit KiB | CPU ms |
|---|---:|---:|---:|---:|---:|---:|
| 60 s, tray | 1505 | 1544 | 1980 | 1652 | 2140 | 15.625 |
| 120 s, incomplete panel trial | 1171 | 2140 | 1892 | 2200 | 2872 | 375 |
| 120 s, panel retry | 1173 | 1556 | 1904 | 1648 | 2464 | 546.875 |

The tray trial was quiet with no foreground probes or group scans. The first panel trial exited with QA code 34, so successful panel display throughout that trial was unverified. Its diagnostic output showed 56 group observations and 41 learning updates. The temporary GPU query peak reached 2.15 MiB. The 1–2 MiB goal is not a hard ceiling. The retry passed the panel check and recorded 54 foreground probes, 42 group observations, 31 learning updates and 9 profiles. None of the trials recorded scored warnings or eligible missed events. Live precision, recall and improvement remain unmeasured.

Controlled Rust checks exercised two false alarms, two misses and two additional misses, moving the growth floor from 64 to 80, back to 64 and then to 48 MiB. A separate sequence of three continuing growth episodes produced two early misses and one timely hit. The two late warnings earned no extra hits. A confirmed stall after two successful probes counted once. Interrupted context, group changes, rolling history, per-profile isolation and v0.67.0 record migration were also tested. These are deterministic fixtures. The matched idle comparison was flat.

The 328.5 KiB executable includes the updater. One separate update check took 62.5 ms CPU over 759 ms, with 13,072 KiB peak total working set and 2,916 KiB sampled commit. The 1–2 MiB target covers private resident memory of the monitor.

## v0.67.0 Warning precision and adaptive thresholds

Read-only QA observer on a live Windows desktop on AC. The second run simulated sign-in with about 75 seconds of panel display. No reboot or deliberately induced pressure on user apps.

| Run | Mean private resident KiB | Sampled peak KiB | Snapshot peak KiB | GPU query peak KiB | Peak sampled commit KiB | CPU ms |
|---|---:|---:|---:|---:|---:|---:|
| 60 s, tray | 1199 | 1548 | 1908 | 1652 | 2176 | 93.75 |
| 120 s, panel trial | 1141 | 1696 | 1916 | 1796 | 2524 | 343.75 |

The tray run made 31 window probes and no group scans. The panel trial recorded 51 probes and 56 group observations over 8 scans, with 44 learning updates and 10 profiles. Both runs had zero growth or freeze warnings, zero scored predictions in those categories and no background interventions. Field precision remains unknown. The separate thermal predictor recorded one unconfirmed warning.

Controlled Rust scenarios checked one continuing growth episode and two plateaus in separate profiles, two unconfirmed freeze warnings followed by a confirmed stall, and interrupted observations. Two excess false alarms raised the growth floor from 64 to 80 MiB and the latency floor from 40 to 48 ms. A confirmed stall returned that latency floor to 40 ms. Tests covered the rolling eight-result limit, profile isolation, restart, migration from MW66 and expiry of stale history. The matched idle comparison was flat.

The release executable is 324.5 KiB. A separate updater check took 46.88 ms CPU over 747 ms, peaking at 13,052 KiB total working set and 2,900 KiB sampled commit. The 1–2 MiB target applies to the resident monitor's private working set.

## v0.66.0 Persistent group baselines and early warnings

Read-only Windows QA observer on AC. The panel run used simulated sign-in with about 75 seconds of panel display. No real reboot or induced desktop hangs.

| Run | Mean private resident KiB | Sampled peak KiB | Snapshot peak KiB | GPU query peak KiB | Peak sampled commit KiB | CPU ms |
|---|---:|---:|---:|---:|---:|---:|
| 60 s, tray | 1458 | 1620 | 1908 | 1724 | 2184 | 31.25 |
| 120 s, panel trial | 1166 | 1496 | 1928 | 1668 | 2488 | 375 |

The tray run saw 7 group observations in one scan. Warm-up produced no complete learning intervals. Four panel-run scans yielded 28 group observations, 19 learning writes in memory and 7 profiles. The largest observed group had 28 processes. Across both runs there were no observed stalls, leak flags, freeze warnings or background priority interventions.

Isolated Rust checks exercised sustained private commit growth, member replacement, incomplete data, rising latency under load, expiry and recovery. Separate QA processes seeded and read local profiles, checked that live trends did not survive and loaded a previous MW62 record. The idle fixture lacked a matching context for a benefit comparison. No field accuracy or speedup estimate is available.

Release EXE 323 KiB. A separate on-demand updater check used 46.88 ms CPU over 769 ms with 13,036 KiB peak total working set and 2,884 KiB sampled commit. The resident target describes the monitor's private working set.

## v0.65.0 Multi-process applications and responsiveness

Live Windows desktop on AC, read-only QA observer. The second run simulated sign-in and showed the panel for about 75 seconds. No reboot, synthetic heat load or priority changes to user applications.

| Run | Mean private resident KiB | Sampled peak KiB | Process snapshot peak KiB | GPU query peak KiB | Peak sampled commit KiB | CPU ms |
|---|---:|---:|---:|---:|---:|---:|
| Manual, 60 s | 1394 | 1556 | 1896 | 1660 | 2200 | 62.50 |
| Sign-in, 120 s | 946 | 1472 | 1888 | 1640 | 2460 | 625.00 |

| Run | Scans | Group observations | Largest process count | Largest group MiB | Foreground observations | Observations with GPU data |
|---|---:|---:|---:|---:|---:|---:|
| Manual | 0 | 0 | 0 | 0 | 0 | 0 |
| Sign-in | 8 | 56 | 23 | 1090 | 8 | 49 |

A group can appear in multiple snapshots. The process count and memory maxima can come from different groups. The test exports aggregate counters only. Memory sums include observed private resident MiB rounded down per process. CPU uses one logical processor as 100%. GPU engine times are summed within each engine, then the highest total is selected. Read I/O can include cached or network reads.

The manual run required no group scan. The first panel attempt failed its visibility/paint gate (exit 34, peak process snapshot 1944 KiB). The unchanged repeat passed and is reported in the tables. It recorded 919 matched process intervals, RAM and disk pressure at different times, one app-change pause and one foreground stall. The cause of the stall is unknown. This verifies live collection and cost under the observed workload. It does not establish a speedup or causal reduction in stalls. The 1–2 MiB budget applies to private resident memory. Shared pages, commit and temporary update processes are separate. The 319 KiB release executable completed one update check in 967 ms with 78.12 ms CPU time.

Rust fixtures covered same-image parent chains, WebView2 attachment, separate instances, newer parents, cycles, missing image identity, duplicate PID with different creation time, expiry, foreground bias and slow-response recovery. Four synthetic processes contributed 400 MiB, 80% of one logical CPU and 2000 KiB/s. A separate GPU fixture combined 40% and 50% on one engine and 60% on another for a 90% peak. The isolated EcoQoS and rollback checks passed. An unrelated idle memory comparison was skipped due to unmatched context. Its normal-priority control passed.

## v0.64.0 Process attribution and action selection

Windows desktop on AC with an isolated QA observer. The second run simulated sign-in with the panel shown for about 75 seconds. The observer could read application counters and could not change user app priorities.

| Run | Mean private resident KiB | Sampled peak KiB | Process snapshot peak KiB | GPU query peak KiB | Peak sampled commit KiB | CPU ms |
|---|---:|---:|---:|---:|---:|---:|
| Manual, 60 s | 685 | 1416 | 1876 | 1512 | 2140 | 109.38 |
| Sign-in, 120 s | 1034 | 1596 | 1900 | 1652 | 2504 | 468.75 |

| Run | Matched process intervals | GPU row joins | Read counter deltas | Sustained CPU | GPU | Read I/O | RAM |
|---|---:|---:|---:|---:|---:|---:|---:|
| Manual | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Sign-in | 257 | 24 | 257 | 0 | 0 | 1 | 7 |

Counts include repeated observations of the same process. Sustained signal counts require two consecutive values above or at the contribution threshold. They can occur during sign-in without system pressure. A read counter delta may be zero and may include cached or network operations. The observer exports only totals.

The manual run needed no incident scan. The simulated sign-in run detected RAM pressure and recorded four process scans. Neither run detected simultaneous system pressure or a foreground stall. No stress workload was injected. These runs cannot establish a real application speedup or a best intervention under simultaneous pressure. The 1–2 MiB target covers private resident memory. Commit and shared pages are separate. The 313 KiB executable completed one update check in 785 ms with 62.5 ms of CPU time.

The Rust fixtures exercised process attribution for three GPU rows across two engines, reordered instances, CPU and memory ranking reversals with different historical benefit, single spikes, missing readings, stale evidence, process identity reuse, and active GPU and read protections. The isolated EcoQoS and rollback checks passed. A separate idle memory comparison skipped an unmatched context. Its normal memory priority control passed.

## v0.63.0 Combined pressure and GPU sampling

Isolated read-only Windows desktop observations on AC. The second run simulated sign-in with the panel shown for about 75 seconds. A separate QA run sampled private resident memory inside the GPU query before releasing its buffer.

| Run | Mean private resident KiB | Sampled peak KiB | Process snapshot peak KiB | Peak sampled commit KiB | CPU ms | GPU intervals | Busiest GPU engine |
|---|---:|---:|---:|---:|---:|---:|---:|
| Manual, 60 s | 1266 | 1532 | 1968 | 2148 | 31.25 | 3 | 7% |
| Sign-in, 120 s | 1030 | 1456 | 1964 | 2448 | 484.38 | 7 | 9% |
| GPU check, 40 s | 1528 | 1616 | 1884 | 2204 | 46.88 | 2 | 9% |

GPU query peak was 1624 KiB in the instrumented run. The 1–2 MiB target covers private resident memory. Shared pages, commit and the short-lived update process are separate. The release executable is 311.5 KiB. One update check took 846 ms elapsed and 78.12 ms CPU time.

The monitor queries the GPU Engine counter set using Windows Perflib. It takes the maximum across engine totals, with process rows matched between snapshots. A temporary 192 KiB buffer, 256 nonzero process-engine rows and 64 engine totals bound the work. A missing provider, invalid response or capacity overflow discards that sample and triggers a retry delay. No GPU usage is inferred from temperature. Newly active contexts can be underestimated.

The Rust fixtures reordered rows and combined two loads on a single engine to reach 90% while another engine measured 60%. They rejected a malformed row, required consecutive high CPU or GPU samples, accepted immediate low-memory signals, detected all four flags together and checked disk recovery and expiry. The separate EcoQoS and rollback checks passed. An idle memory comparison was skipped due to unmatched context. Its independent normal-priority control passed.

The panel run detected RAM pressure and one foreground window stall. Their causal relationship is unknown. No sustained GPU, disk or simultaneous multi-resource pressure was observed. No user app priority was changed by the QA observer. No stress load was injected. These measurements do not demonstrate a frame-rate, latency or throughput improvement.
## v0.62.0 Persistent thermal history and matched comparisons

Windows desktop on AC with a read-only QA observer. The second run simulated sign-in and showed the panel for about 75 seconds. The observer had no permission to apply thermal EcoQoS to user applications.

| Run | Mean private resident KiB | Sampled peak KiB | Snapshot peak KiB | Peak sampled commit KiB | CPU ms | Highest Windows zone | Passive pairs |
|---|---:|---:|---:|---:|---:|---:|---:|
| Manual, 60 s | 1210 | 1480 | 1928 | 2108 | 140.63 | 61 °C | 1 |
| Sign-in, 120 s | 1278 | 1696 | 1908 | 2312 | 250.00 | 94 °C | 2 |
| Follow-up, 36 s | 1463 | 1492 | 1896 | 2048 | 31.25 | 58 °C | 0 |

The 94 °C maximum came from a Windows thermal zone. The system did not report thermal throttling during the test. No sustained hot CPU candidate was identified. The lower follow-up maximum cannot be credited to the monitor.

Passive pairs cover adjacent readings of temperature, frequency, system load and foreground replies. No live thermal intervention or treated versus untreated pair occurred. These runs measure monitoring overhead. They cannot establish a temperature reduction. The 1–2 MiB target covers private resident memory. Commit and shared pages are separate. The release executable is 304.5 KiB. One update check took 908 ms elapsed and 15.62 ms of CPU time.

The isolated Windows history probes wrote and restored per-app outcomes across two processes. They verified AC and battery separation, the remaining retry block, migration from the preceding MW59 format and older layouts, and checksum rejection. No machine reboot. The new record adds 36 eight-byte entries. The Rust tests rejected invalid risk levels, future timestamps and 14-day-old entries.

| Synthetic case | Outcome |
|---|---|
| Both intervals from 87 to 85 °C | Zero net change, mixed |
| Treated 87 to 85 °C, untreated 87 to 87 °C, stable frequency and replies | −2 °C net, favorable |
| Treated CPU frequency falls from 3000 to 2500 MHz while cooling | Adverse, counted once |
| Different process creation time, power, excessive load difference, baseline temperature or frequency mismatch, expired comparison | Rejected |

The isolated Windows EcoQoS round trip passed. A separate idle memory fixture skipped its comparison because the workload context differed. The normal-priority memory control passed. The observational thermal control always follows treatment, so residual effects and unrelated changes in workload or cooling can bias the estimate.

## v0.61.0 Thermal feedback

Isolated Windows desktop monitoring on AC. The second run simulated sign-in and displayed the panel for about 75 seconds. The read-only QA observer could not apply thermal hints to desktop applications.

| Run | Mean private resident KiB | Sampled peak KiB | Snapshot peak KiB | Peak sampled commit KiB | CPU ms | Highest Windows zone | Passive pairs |
|---|---:|---:|---:|---:|---:|---:|---:|
| Manual, 60 s | 1459 | 1492 | 1900 | 2072 | 15.63 | 53 °C | 2 |
| Sign-in, 120 s | 1480 | 1692 | 1896 | 2276 | 406.25 | 60 °C | 6 |

Passive pairs count adjacent energy samples with comparable load, power, zone, valid interval frequency and repeated replies from the same foreground window. They exercise the measurement path without a treatment and never train the policy. Neither run established a real thermal benefit. The 1–2 MiB goal applies to private resident memory. Commit and shared pages are separate. The 299.5 KiB release executable completed an update check in 2819 ms using 62.5 ms of CPU time.

The Rust fixture compared 87 °C and 85 °C with a 3000 MHz baseline and foreground replies averaging 10 ms before and 12 ms during a simulated hint. Unchanged frequency qualified as favorable. A fall to 2500 MHz was adverse despite the lower temperature. Repeated adverse results increased the wait from 60 to 240 minutes. A subsequent favorable result reduced it to 120 minutes. Tests also covered the 30 ms latency threshold, app and power isolation, missing clocks, zone changes, mismatched windows, gaps, load changes and failed restoration. The isolated Windows probe independently verified the EcoQoS round trip.

Frequency represents a whole sampling interval containing the hint. Window reply latency is a responsiveness proxy. Neither measures completed work. The session-only score uses observational comparisons and cannot isolate the effect of the intervention from changes in cooling or workload.

## v0.60.0 Thermal attribution and reversible EcoQoS

Windows desktop on AC, isolated monitor with no permission to adjust user apps. The second run simulated sign-in and displayed the panel for about 75 seconds.

| Run | Mean private resident KiB | Sampled peak KiB | Snapshot peak KiB | Peak sampled commit KiB | CPU ms | Highest Windows zone |
|---|---:|---:|---:|---:|---:|---:|
| Manual, 60 s | 1378 | 1508 | 1972 | 2056 | 109.38 | 77 °C |
| Sign-in, 120 s | 1122 | 1576 | 1880 | 2264 | 453.13 | 72 °C |

The 1–2 MiB target covers private resident memory. Shared pages, commit and short-lived updater processes are separate. The 295 KiB release executable ran one update check in 836 ms with 93.75 ms of CPU time.

The isolated probe set EcoQoS on its own process, rejected a duplicate request, restored automatic control through the shared lease and verified normal CPU priority. Synthetic checks covered the 50% threshold, I/O, stale samples and service identities. With no Windows zone, simulated Core Temp and GPU-Z readings produced no thermal candidates or hints.

Neither desktop run recorded a thermal intervention. No deliberate stress or reboot. These tests establish the rollback primitive and monitoring cost. They leave the full path under natural overheating and the change in temperature, power or responsiveness unmeasured.

## v0.59.0 Confidence and paired heat decisions

Live Windows desktop on AC, isolated QA monitors. The simulated sign-in included approximately 75 seconds of panel visibility. No reboot, artificial heat load or priority changes to user applications.

| Trial | Mean private resident KiB | Sampled peak KiB | Peak inside snapshots KiB | Peak sampled commit KiB | CPU ms | Window probes | Switches |
|---|---:|---:|---:|---:|---:|---:|---:|
| Manual, 60 s | 1140 | 1444 | 1896 | 2056 | 93.75 | 31 | 16 |
| Sign-in, 120 s | 1219 | 1652 | 1904 | 2308 | 234.38 | 28 | 1 |

CPU averaged 0.16% and 0.20% of one logical processor. The 1–2 MiB target covers private resident pages. Ten-second measurements plus samples inside compression snapshots can miss transient peaks. No window timeouts were recorded. Workloads differed. The final idle comparison was skipped due to unmatched context.

Windows zone peaks were 74 and 60 °C. Final SSD readings were 52 and 47 °C. Neither trial exposed independent CPU, GPU or board temperatures. None of the 11 Windows reason samples indicated a thermal limit. No eligible deferral, comparison or warning occurred. Real-world prediction precision and impact on temperatures are unknown.

### Comparing early warnings and delays

Replay of both Rust predictors on the v0.58.0 sequences below, starting from fresh state. A positive is a simulated Windows heat limit. No physical system was heated.

| Synthetic input | v0.58.0 hits | v0.59.0 hits | False alarms v0.58.0 → v0.59.0 |
|---|---:|---:|---:|
| Constant 2500 MHz | 8/8 | 8/8 | 2/6 → 2/6 |
| Repeated easing bursts | 8/8 | 8/8 | 1/6 → 2/6 |
| Identical prefixes without prior false alarm | 4/4 | 4/4 | 4/4 → 4/4 |
| Identical prefixes after a prior false alarm | 3/4 | 4/4 | 3/4 → 4/4 |

The conservative startup policy preserved one warning in the last case but also increased false alarms. It cannot distinguish identical inputs with different futures. A longer fixture tested the activation rule independently. Eight eligible, clear windows retained the original warnings. Their lower bound reached 66%. The ninth candidate was deferred. A simulated limit then revoked eligibility. Missing evidence, profile restoration, old-format migration and the session veto were also tested. These comparisons cannot establish real-world accuracy or the effect of a hypothetical intervention.

Private, synthetic Core Temp and GPU-Z mappings with Windows zone data disabled produced 70 °C CPU and 101.5 °C GPU readings. The CPU was selected for display without manufacturing a Windows thermal limit. The fixture allows a second energy sample after an injected power event resets cached sensors. Separate tests checked truncated data and unsupported delta mode, SM2 shared memory, zone fallback and absent readings. No live third-party producer or second computer was available.

## v0.58.0 Frequency-aware heat forecasts

Live Windows desktop on AC, isolated Rust QA monitors. The manual trial ran without the panel. The sign-in simulation included about 75 seconds with the panel visible. An earlier development run failed the panel observation gate (exit 34) and is excluded. Both final trials passed. No induced heat, restart or change to user app priorities.

| Trial | Mean private resident KiB | Sampled peak KiB | Peak inside snapshots KiB | Peak sampled commit KiB | CPU ms | Window probes | Frequency intervals | MHz range |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Manual, 60 s | 1461 | 1516 | 1888 | 2056 | 62.50 | 31 | 3 | 2281–2504 |
| Sign-in, 120 s | 969 | 1460 | 1900 | 2280 | 484.38 | 55 | 7 | 2594–3530 |

CPU averaged 0.10% and 0.40% of one logical processor. The memory target covers private resident pages. Ten-second samples plus measurements inside compression snapshots can miss transient peaks. No window timeouts were observed. Workloads differed. The matched idle comparison was flat.

Windows zone peaks were 66 and 72 °C. No warning, deferral or thermal limit was observed in 12 samples. The frequency reader returned ten interval estimates after two initial baselines. Real-world false alarm reduction and early-warning sensitivity remain unmeasured. No battery or second-device run.

### Comparing the predictors

The Rust replay supplied the same inputs to v0.57.0 (cf9ac8f) and v0.58.0. Each paired run started with fresh state. These deliberately small scenarios test the rule and its tradeoff. They do not estimate how often workloads ease before a real thermal limit.

| Synthetic input | v0.57.0 hits / positives | v0.58.0 hits / positives | False alarms v0.57.0 → v0.58.0 |
|---|---:|---:|---:|
| Previous replay at 2500 MHz | 8/8 | 8/8 | 2/6 → 2/6 |
| Repeated easing bursts | 8/8 | 8/8 | 2/6 → 1/6 |
| Identical prefixes without a prior false alarm | 4/4 | 4/4 | 4/4 → 4/4 |
| Identical prefixes with a prior false alarm | 4/4 | 3/4 | 4/4 → 3/4 |

The first two rows reuse the v0.57.0 order and labels below. The second uses 65% CPU at 3000 MHz except for the third reading of each of the two high-temperature clear episodes, when load drops to 45% and frequency to 2100 MHz. This deliberately models an easing workload. The second false alarm is filtered only after the first one has been scored.

The last two rows stress ambiguity. For each case, train on three low-onset positives from the v0.57.0 replay at 65% CPU and 3000 MHz. The final row also trains on one high-temperature clear episode at that same load and frequency. Start each test with 69, 71 and 73 °C and change only the third sample to one of four load/frequency pairs. Use 45% at 2100 MHz, 65% at 2100 MHz, 45% at 3000 MHz or 45% with unavailable frequency. Each prefix leads once to 78 °C with a thermal limit and once to 72 °C with no limit. Finish at 71, 70 and 69 °C. These matched prefixes show why an early warning can be missed. A separate regression test verifies that such a miss disables further deferrals in that resident profile for this session.

Additional tests cover base rollover, invalid samples, a persistent rise after deferral, high load, hot zones, power-profile isolation, history restore, Windows thermal fallback and a private shared-memory fixture.

## v0.57.0 Adaptive thermal profiles

Isolated QA monitors on a live Windows desktop on AC. The 120-second trial simulated sign-in with the panel visible for roughly 75 seconds. The 60-second manual trial had no panel. No reboot, induced heating or priority changes to user apps.

| Trial | Mean private resident KiB | Sampled peak KiB | Peak inside snapshots KiB | Peak sampled commit KiB | CPU ms | Window probes | Switches |
|---|---:|---:|---:|---:|---:|---:|---:|
| Sign-in, 120 s | 1130 | 1500 | 1944 | 2296 | 375.00 | 54 | 7 |
| Manual, 60 s | 1205 | 1484 | 1892 | 2088 | 78.13 | 31 | 3 |

CPU averaged 0.31% and 0.13% of one logical processor. The 1–2 MiB target covers private resident memory. Ten-second samples and additional compression process snapshots may miss transient peaks. No window timeouts were observed. Workloads differed. The idle comparison was skipped due to unmatched context. The separate normal-priority control passed.

The two trials returned 8 and 4 valid Windows throttle reason samples. Thermal zone peaks were 70 and 69 °C, with final NVMe readings of 45 and 46 °C. No heat limit or forecast was observed. The threshold remained 85 °C and precision was undefined. Real-world warning lead time and accuracy remain unmeasured. No battery or second-device run.

### Controlled replay

The v0.56.0 Rust predictor from commit 4e6cf3d and the v0.57.0 predictor received the same synthetic inputs. Each episode had seven samples spaced 15 seconds apart on AC with one zone and 50% CPU. A warning during the first three samples counted once. Three warm-up episodes preceded the scored set.

| Predictor | Hits / 8 thermal episodes | False alarms / 6 clear episodes | Precision | Recall |
|---|---:|---:|---:|---:|
| v0.56.0 | 2 | 0 | 100% | 25% |
| v0.57.0 | 8 | 2 | 80% | 100% |

Replay order in °C, with the thermal reason set only on sample four of positive episodes.

- Three warm-ups then six scored positives at 69, 71, 73, 78, 71, 70, 69.
- Two clear episodes at 69, 71, 73, 72, 71, 70, 69.
- Four clear episodes at 67, 68, 69, 68, 67, 66, 65.
- Two scored positives at 74, 77, 80, 83, 78, 77, 76.

The repeated low-onset pattern favors adaptation. Two clear episodes share the same first three samples as the positives. Catching those early onsets also increased false alarms. This small synthetic replay demonstrates that tradeoff only. The panel includes all scored history, including warm-up misses, while this table excludes warm-up.

Separate fixtures checked reordered and duplicate zone labels, electrical and cross-zone limits, power-source isolation, expiration, record restoration, migration from MW52, standard counters, unavailable readings and a four-group SM2 mapping.

## v0.56.0 Live sensors and heat forecast

Isolated Rust QA monitors on a live Windows desktop on AC. The first run simulated sign-in with the panel visible from about 23 to 98 seconds. No restart, imposed stress or priority changes to user apps. Private resident samples were taken every ten seconds and during compression process snapshots.

| Trial | Mean private resident KiB | Sampled peak KiB | Peak inside snapshots KiB | Peak sampled commit KiB | CPU ms | Window probes | Switches |
|---|---:|---:|---:|---:|---:|---:|---:|
| Sign-in, 120 s | 1144 | 1456 | 1880 | 2292 | 265.63 | 59 | 7 |
| Manual, 60 s | 1377 | 1504 | 1924 | 2080 | 93.75 | 31 | 6 |

CPU averaged 0.22% and 0.16% of one logical processor. No window timeouts were observed. The 1–2 MiB target covers private resident memory only. Sampling can miss transient peaks. These sequential workloads cannot establish causal savings or panel overhead. The separate matched idle comparison was flat.

Windows returned 8 and 4 valid throttle reason samples. Peak zone readings were 62 and 57 °C. Final system SSD values were 43 and 44 °C. No risk forecast or thermal limit occurred. There were no distinct CPU, GPU or board readings on this desktop. Actual warning lead time, prediction accuracy under heat and battery behavior remain unmeasured.

Synthetic tests exercised the rising trend, electrical versus thermal limits, zone switches, sampling gaps, stale and truncated sensor data and invalid indexes. A separate 10-second private Windows mapping with synthetic SM2 v2 records supplied all four component groups without a CSV file. No live HWiNFO producer or second computer was available. The memory measurements exclude external providers.

## v0.55.0 Component temperatures

Isolated Rust QA builds on the same live AC desktop. The simulated sign-in trial included the panel from approximately 23 to 98 seconds. The manual run used no panel. No reboot, stress load or priority change to user apps. Sampling was every ten seconds with additional readings during compression process snapshots.

| Trial | Mean private resident KiB | Sampled peak KiB | Peak inside snapshots KiB | Peak sampled commit KiB | CPU ms | Window probes | Switches |
|---|---:|---:|---:|---:|---:|---:|---:|
| Sign-in, 120 s | 1132 | 1568 | 1904 | 2256 | 328.13 | 60 | 17 |
| Manual, 60 s | 1460 | 1512 | 1872 | 2052 | 31.25 | 31 | 0 |

CPU averaged 0.27% and 0.05% of one logical processor respectively. The 1–2 MiB target applies to private resident memory, not committed or shared memory. No window timeouts were recorded. Different activity and memory conditions prevent conclusions about panel overhead or performance changes. An idle comparison was skipped for unmatched context. The separate normal-priority control passed.

Both runs reported 47 °C from the system NVMe drive at the end. The anonymous Windows zone peaked at 80 and 60 °C respectively. The graphics driver provided no usable temperature. No distinct CPU or board readings were exposed. Standard-counter fallback and missing-zone scenarios passed.

Synthetic tests covered explicit versus anonymous labels, malformed storage responses and mixed sensor groups. A separate fixture used a test executable name to read local daily logs with four groups. Small and large files passed, stale and partial files were rejected. No live LibreHardwareMonitor, second device, battery session or four-sensor hardware validation. The external logger's memory is excluded.

## v0.54.0 CPU costs and thermal sources

Live Windows desktop on AC, isolated QA monitors with a simulated sign-in, no reboot, no stress load and no priority change to user applications. The manual runs were sequential, with different foreground and memory activity.

| Trial | Mean private resident KiB | Sampled peak KiB | Peak inside snapshots KiB | Peak sampled commit KiB | CPU ms | Window probes | Switches |
|---|---:|---:|---:|---:|---:|---:|---:|
| v0.53.0 manual, 60 s | 1039 | 1412 | 1876 | 2080 | 140.63 | 24 | 3 |
| v0.54.0 sign-in with panel, 120 s | 660 | 1408 | 1884 | 2268 | 625.00 | 50 | 3 |
| v0.54.0 manual, 60 s | 1059 | 1448 | 1868 | 2068 | 62.50 | 31 | 10 |
| v0.54.0 manual repeat after source-label fix, 60 s | 1104 | 1428 | 1864 | 2072 | 109.38 | 29 | 9 |

The panel run averaged 0.52% of one logical processor. One private working-set sample fell to 12 KiB, so the low mean should not be interpreted as a reduction in required RAM. Commit exceeded 2 MiB. The 263 KiB production EXE and the update worker are separate measurements. One temporary update check took 851 ms and 46.88 ms CPU, with 13,288 KiB peak total working set and 2,900 KiB maximum sampled commit.

At the end of the panel run, smoothed costs in thousands of thread cycles were 9,433 for context and dependency checks, 1,128 for discovery, 3,520 for service completion and 7,924 for thermal queries. These are per-call estimates. Context flagged risk or insufficient evidence in 27 of 27 checks during sign-in and 18 of 18 during the first manual run. Neither run triggered the additional cost-based deferral. The final manual repeat recorded 17 flagged context passes out of 17 and no additional deferral. Differences between runs cannot demonstrate causal CPU savings. Synthetic tests verified cost thresholds, missing and useful signals, single-pass substitution, pressure and deadline guards.

Windows supplied eight high precision readings in the panel run and four in the first manual run. Peak zone values were 68 and 73 °C. A separate v0.53.0 run reached 94 °C. These are zone readings, with no attribution to CPU cores or to application behavior. A QA power event initially cleared the source indicator before a replacement reading. The fix retains that indicator until the next probe. After rebuilding, tests/thermal.ps1 -RequireStandard passed with a real standard counter and simulated absence of both counters. The tests posted power messages only to the isolated window. Multi-zone parsing, missing data and malformed lengths were also tested. No second physical machine or actual power transition was tested.

## v0.53.0 adaptive check intervals

The isolated v0.52.0 and v0.53.0 monitors ran sequentially on the same live Windows desktop on AC. Both used the same QA launch flags and external sampler. The 120-second runs simulated sign-in and exercised the visible panel without a reboot. The manual runs kept it closed. Other apps received no priority changes.

| Version and trial | Mean private resident KiB | Peak sampled KiB | Peak inside snapshots KiB | Peak sampled commit KiB | CPU ms | Window probes | App switches |
|---|---:|---:|---:|---:|---:|---:|---:|
| v0.52.0 sign-in, 120 s | 1288 | 1588 | 1876 | 2600 | 406.25 | 56 | 15 |
| v0.53.0 sign-in, 120 s | 1418 | 1604 | 1852 | 2276 | 125.00 | 22 | 6 |
| v0.52.0 manual, 60 s | 1330 | 1500 | 1896 | 2040 | 31.25 | 31 | 6 |
| v0.53.0 manual, 60 s | 802 | 1416 | 1836 | 2052 | 62.50 | 22 | 0 |
| v0.53.0 idle, 90 s | 1428 | 1452 | 1864 | 1948 | 0 recorded | 0 | 0 |

Sign-in CPU time averaged 0.34% and 0.10% of one logical processor respectively. Manual CPU time averaged 0.05% and 0.10%. The CPU timer reported no increment in the idle sample despite six energy checks. This cannot establish zero CPU cost. Commit exceeded 2 MiB. The private resident target excludes shared pages and the transient updater. The production EXE is 267,264 bytes. One updater check took 800 ms and 46.88 ms CPU with a peak total working set of 12,988 KiB and 2,788 KiB maximum sampled commit.

The new scheduler extended five routine waits at sign-in, one during manual launch and six during the idle run. No full context pass was skipped on the live desktop. Startup evidence scans differed (six versus three), as did foreground use. The observed CPU differences cannot be attributed solely to the new policy.

A deterministic 120-second QA replay of fast replies, stable RAM, 20% CPU and quiet disk activity passed with 34 probes and 18 full context passes, including 12 lightweight replacements. A fixed two-second probe and four-second analysis schedule would yield 60 and 30. This is an operation count, not a CPU benchmark. Pressure, late samples, slow replies and stall confirmation deadlines were also exercised.

Isolated setup, history, update, rollback and priority checks passed. The normal priority control held throughout. The temporary reduction was restored, but the comparison windows did not match, so no gain was scored.

## v0.52.0 memory priority comparisons

An isolated Rust monitor ran on a live Windows desktop with a simulated sign-in. No reboot or user app priority changes were needed. The installed monitor and its history were left alone.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak sampled commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1083 | 1416 | 2252 | 375.00 |
| Visible panel subset, seven samples at 30–90 s | 1019 | 1328 | 2252 | included above |
| Manual launch, panel closed, 30 s | 1412 | 1420 | 2012 | 31.25 |

CPU use averaged 0.31% of one logical processor over 120 seconds. Peak private resident readings inside temporary compression snapshots were 1,852 KiB and 1,816 KiB respectively. Commit exceeded 2 MiB. The 1–2 MiB target applies to monitor private resident memory. The EXE is 265,728 bytes. One separate transient updater check used 46.88 ms CPU over 785 ms with 12,980 KiB peak total working set and 2,784 KiB maximum sampled commit.

Five foreground switches and 28 valid I/O intervals in the long run yielded no validated return probes. No priority pair was scored in either passive run. Passive QA disallows changes to other applications. These measurements establish resource use, not a speedup.

The desktop fixture verified temporary priority reduction and restoration. Its first short RAM comparison had unmatched windows. The repeat found a 48 KiB adjusted drop, classified as flat. A separate run of tests/keep.ps1 verified that the idle test process stayed at priority 5 during the ten-second control with no reduction counted. These exercises test both paths separately. They cannot establish a matched user return.

Synthetic Rust tests exercised comparable and rejected pairs, response and I/O limits, power and app isolation, neutral and adverse outcomes, single-use references and protection expiry. Separate history processes verified saved protection and migration from MW51 without importing fictitious comparisons.

## v0.51.0 persistent storage and return profiles

An isolated QA monitor ran on a live Windows desktop. A simulated sign-in ran without rebooting. One self priority change was restored. No other application priority was changed. The test kept live history separate from the installed monitor.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak sampled commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 900 | 1432 | 2280 | 406.25 |
| Visible panel subset, seven samples at 30–90 s | 926 | 1108 | 2280 | included above |
| Manual launch, panel closed, 30 s | 1440 | 1460 | 2036 | 31.25 |

The long run used 0.34% of one logical CPU. Its largest private resident sample inside temporary measurement calls was 1,856 KiB. The short run measured 1,860 KiB inside those calls. The working set fluctuated considerably. Commit exceeded 2 MiB. The app model grew from 3,048 to 3,056 bytes. The production EXE is 257,024 bytes. One transient update check took 796 ms and 62.50 ms CPU, with a peak total working set of 13,060 KiB and maximum sampled commit of 2,876 KiB.

During the long run, four of 25 valid I/O intervals met the added wait condition. The last valid read latency was 971 microseconds compared with a learned 569 microseconds. Eleven foreground switches produced two return probes and no scored next-app predictions. These observations do not establish that an app was faster to resume.

A separate two-process integration test wrote and restored a seeded baseline and slow returns. It checked that no departure survived restart, that the extended guard activated after a new departure and expired outside the window, that corrupted data failed validation and that older formats remained readable. Controlled priority rollback passed. The first idle comparison had unmatched windows. The second comparison measured a 196 KiB adjusted drop, classified as flat. No whole-system speedup is inferred.

## v0.50.0 storage and paging

An isolated Rust monitor ran on a live Windows desktop with an NVMe SSD. The offline sign-in flag simulated startup without a reboot. The test allowed the monitor to change its own priority once and restore it. No other applications received priority changes. Nine foreground switches were observed.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak sampled commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1106 | 1652 | 2256 | 328.13 |
| Visible panel subset, seven samples at 30–90 s | 1145 | 1652 | 2256 | included above |
| Manual launch, panel closed, 30 s | 719 | 1412 | 1944 | 46.88 |

The 120-second monitor used 0.27% of one logical processor on average. The largest private resident reading inside compression snapshots was 1,968 KiB. Commit exceeded 2 MiB. Working sets fluctuated sharply during both runs. Lower readings alone are not evidence of improved system speed. The transient update worker peaked at 12,992 KiB total working set and 2,828 KiB sampled commit during one 880 ms check using 109.38 ms CPU. The production EXE is 254,464 bytes.

There were 22 valid volume and paging intervals. Two intervals met the added wait condition. These count intervals, not distinct incidents or prevented actions. The last valid interval averaged 387 microseconds per read against a learned 498 microseconds, with 3,352 pages/s and an estimated 27 ms/s aggregate demand. The last extra wait was zero. The short manual run yielded no valid intervals. No synthetic disk load was generated.

Both cumulative page counters from Windows performance instrumentation fell between two bracketing native reads on this machine. Synthetic tests exercised warm-up, two-interval confirmation, no paging, a counter reset, expiry, missing data and the wait cap. The first controlled idle comparison had unmatched windows. The retry also restored priority but the windows did not match. These short tests do not establish sustained gains or measure application stall time saved.

## v0.49.0 adaptive timing and leaner monitoring

The isolated monitor ran on a live Windows desktop on AC. The offline sign-in argument simulated startup without a reboot. Three scans matched 243 observations. Four app switches yielded no scored next-app predictions. No priority changes to other applications were permitted during this passive test.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1171 | 1560 | 2284 | 296.88 |
| Visible panel, 50 s within that run | 1195 | 1588 | 2284 | 156.25 |
| Simulated sign-in, panel closed, 45 s | 1448 | 1480 | 2004 | 46.88 |
| Manual launch, panel closed, 20 s | 1453 | 1456 | 2040 | 15.63 |

CPU averaged 0.25% of one logical processor over 120 seconds. Resident samples stayed under 2 MiB. Commit exceeded 2 MiB. The x64 EXE is 252,928 bytes. One transient updater check took 741 ms with 31.25 ms CPU, 13,000 KiB peak total working set and 2,828 KiB maximum sampled commit.

The 384-entry scanner saved 12 KiB of fixed table storage. Normal padding decreased by 12 KiB. Including measurements inside temporary snapshot calls, peak private resident memory was 1,876 KiB. The v0.48.0 reference was 2,040 KiB. Windows working sets vary with load. The difference between these runs cannot be attributed solely to the code. No claim of a whole-system speedup follows from these measurements.

The 120-second trial produced five compression readings and three valid intervals averaging 6.2% of one logical processor. System commit ended at 80%. The final extra wait was zero. The monitor observed 2,954 MiB of commit headroom and 843 MiB used in a 6,966 MiB page file at that point. The page file was monitored without configuration changes. The panel run preceded an explicit C layout annotation on the private callback context. The monitor was rebuilt for the two closed-panel runs and the updater checks.

Synthetic tests covered in-place matching, PID reuse, full capacity, latency decay, stall expiry, commit and compression thresholds. The first isolated idle process trial restored priority but its windows did not match. The repeat restored priority and measured a 56 KiB adjusted drop, classified as flat. Neither the controlled fixture nor a short desktop sample establishes long-term benefit.

## v0.48.0 Windows compression load and prediction feedback

The isolated monitor ran on a live Windows desktop on AC. The offline sign-in argument simulated startup without a reboot. Three scans matched 228 process observations. A first panel run produced measurements but failed the final observation check. The reason was not captured. The repeat passed and is reported below. No priority changes to other applications were permitted during this passive test.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1559 | 1652 | 2268 | 343.75 |
| Visible panel, 50 s within that run | 1617 | 1652 | 2268 | 218.75 |
| Simulated sign-in, panel closed, 45 s | 1462 | 1508 | 2072 | 78.13 |
| Manual launch, panel closed, 20 s | 1417 | 1428 | 2060 | 46.88 |

CPU averaged 0.29% of one logical processor over 120 seconds. Resident samples stayed under 2 MiB. Commit exceeded 2 MiB. The x64 EXE is 250,880 bytes. The separate short-lived updater check took 830 ms with 46.88 ms CPU, 13,008 KiB peak total working set and 2,828 KiB sampled commit.

The model occupied 3,048 bytes. Two switches and one return probe did not yield a scored next-app prediction. Long-term accuracy remains unmeasured. In addition to ten-second measurements, the test build samples its own private working set before releasing each snapshot. The maximum including those in-call observations was 2,040 KiB (1.99 MiB). These are sampled values, not guaranteed limits.

During the 120-second repeat there were five snapshot reads and three valid CPU intervals averaging 2.07% of one logical processor. The separate 45-second test recorded three reads and two intervals averaging 3.20%. An independent Windows performance counter averaged 2.66% of one logical processor over 31.18 seconds in a separate cross-check. The monitor averaged 2.55% over two overlapping valid intervals in that cross-check. The time boundaries and weighting differ. The Rust monitor does not import external readings. CPU percentages refer to the compression process as a whole. No global memory settings were changed.

In a separate 35.29-second controlled process test the raw and trend-adjusted RAM drops were both 28 KiB. The monitor classified this as flat and restored priority. Synthetic cases covered malformed snapshot data, stale and mismatched identities, zero load, the 10% threshold, prediction suppression and recovery, and widened margins after timing errors. These tests do not demonstrate faster returns, reduced Windows compression CPU or long-term RAM savings.

## v0.47.0 predictive memory and return protection

The isolated monitor ran on a live Windows desktop on AC. The offline sign-in argument simulated startup without a reboot. Three scans matched 253 process observations. Startup settled after 34 seconds. No priority changes to other applications were permitted during this passive test.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1420 | 1616 | 2296 | 93.75 |
| Visible panel, 50 s within that run | 1602 | 1616 | 2296 | 15.63 |
| Manual launch, panel closed, 30 s | 1383 | 1388 | 1928 | 15.63 |

CPU averaged 0.08% of one logical processor over 120 seconds. Resident samples stayed under 2 MiB. Commit exceeded 2 MiB. The x64 EXE is 247,296 bytes. A separate transient updater check took 763 ms with 93.75 ms CPU, 13,056 KiB peak total working set and 2,876 KiB sampled commit.

The model occupied 2,976 bytes including session-only return records. The final runs had no app switches. An earlier development build recorded two packed updates averaging 150 ns and one matching return reply of 0 ms. This was before the interval representation and Windows CPU reading were revised. Those observations do not characterize release performance. The local timer covers row decoding, count maintenance and encoding. A single window message can complete within one clock tick. It cannot measure time to a fully usable app.

External Windows performance counters sampled the Memory Compression process independently for 60.19 s, averaging 4.31% of one logical processor. Limited process access was denied on this machine. The monitor does not run the external sampler or import those readings. Missing in-app compression data earns no credit and cannot be treated as zero cost.

In a separate 35.30-second controlled process test the raw and trend-adjusted RAM drops were both 56 KiB. The monitor classified this as flat and restored priority. Synthetic cases covered return timing, mismatched probes, slow replies, repeated high update costs and the 10% CPU boundary. These tests do not demonstrate faster returns, reduced Windows compression CPU or long-term RAM savings.

## v0.46.0 automatic learning and lossless transition counters

An isolated Rust monitor ran on a live Windows desktop on AC for 120 seconds. The offline sign-in argument simulated startup without a reboot. Eight scans matched 953 process observations. There were 13 foreground switches, two predictions with no hits and one memory pressure event. Startup observation did not settle within the test. The passive trial made no changes to other programs.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1051 | 1556 | 2272 | 453.1 |
| Visible panel, 50 s within that run | 1124 | 1588 | 2272 | 234.4 |
| Manual launch, panel closed, 30 s repeat | 1435 | 1444 | 2068 | 15.6 |

CPU averaged 0.38% of one logical processor over 120 seconds. Private resident samples stayed under 2 MiB. Commit is a separate metric and exceeded 2 MiB. The x64 EXE is 242,176 bytes. A separate short-lived updater check took 508 ms with 78.12 ms CPU, 13,052 KiB peak total working set and 2,884 KiB sampled commit. An initial closed-panel sample sequence of 1408, 0 and 528 KiB over 20 seconds included a zero reading. We repeated it rather than infer an improvement.

The first controlled Windows idle process trial restored priority but the measurement windows did not match. The second 35-second trial also returned inconclusive (137) after rollback. This fixture exercises the priority mechanism directly, independently from automatic eligibility.

The Rust transition model occupied 2,632 bytes compared with 3,040 in v0.45. Its count matrix occupies 168 bytes instead of 576. The round-trip tests exercised 19,041 input cases, including repeated inputs. This is a 408-byte structural saving. Working set fluctuated much more. No system-level compression gain is inferred.

Tests exercised default learning permission, persistent opt-out, the trial budget, spacing, fresh power data, control stability and verified returns. Passive desktop tests cannot change external priorities. No natural qualifying trial or multi-day benefit was demonstrated.

## v0.45.0 verified background optimization

An isolated Rust monitor ran on a live Windows desktop on AC for 120 seconds. The offline sign-in argument simulated startup without a reboot. Five scans matched 375 process observations. The system settled after 32 seconds. There were nine app switches and one memory hint applied to the monitor itself and restored. The passive trial made no changes to other programs.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1056 | 1696 | 2288 | 312.5 |
| Visible panel, 50 s within that run | 978 | 1624 | 2288 | 234.4 |
| Manual launch, panel closed, 20 s | 1414 | 1420 | 2032 | 0 recorded |

CPU averaged 0.26% of one logical processor over 120 seconds. Private resident samples stayed under 2 MiB. Commit is a separate metric and exceeded 2 MiB. The x64 EXE is 240,640 bytes. The lower resident readings in the second half do not establish a saving. A separate short-lived updater check took 831 ms with 46.88 ms CPU, 13,048 KiB peak total working set and 2,884 KiB sampled commit.

The first controlled Windows idle process trial restored priority but the measurement windows did not match. A second 35-second run also returned inconclusive (137) after restoration. Neither observation earned credit. This fixture exercises the priority mechanism directly, independently from automatic eligibility.

Simulated histories exercised the default refusal, positive evidence on two distinct days, stale history, a missing return, negative outcomes, changes in power source and separation by app and resource. Tests also covered migration, persistence, menu state and the session limit. The passive desktop run did not apply changes to other apps. The trial budget was not enabled on the installed monitor. This short observation cannot validate multi-day benefits or a real-world speedup.

## v0.44.0 matched performance comparisons

An isolated Rust monitor ran on a live Windows desktop on AC for 120 seconds. The offline sign-in argument simulated startup without a reboot. Four scans matched 237 process observations and the system settled after 32 seconds. The passive trial made no changes to other programs.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1389 | 1652 | 2260 | 234.4 |
| Visible panel, 50 s within that run | 1424 | 1636 | 2260 | 125.0 |
| Manual launch, panel closed, 20 s | 1412 | 1420 | 2028 | 15.6 |

CPU averaged 0.20% of one logical processor over 120 seconds. Private resident samples stayed under 2 MiB. Commit is a separate metric and exceeded 2 MiB. The x64 EXE is 235,008 bytes. A separate short-lived updater check took 848 ms with 93.75 ms CPU, 13,012 KiB peak total working set and 2,860 KiB sampled commit.

In a separate 35.28-second Windows fixture, the same idle process ran through a 15-second qualification, a 10-second normal-priority control and a 10-second reduced memory priority trial. The raw drop was 48 KiB and the trend-adjusted drop was also 48 KiB. This is below the 1 MiB threshold. The result was flat. The original priority was restored.

Synthetic tests covered equal declines, a misleading initial trend, improvement, duration and available-memory mismatches, foreground changes, stalls, power changes and excess faults. The passive desktop trial did not apply an intervention. Fixed order and ordinary fluctuations limit interpretation. Neither the fixture nor the passive run establishes a user-visible speedup or sustained savings.

## v0.43.0 learning from returns

An isolated Rust monitor ran on a live Windows desktop on AC for 120 seconds. The offline sign-in argument simulated startup without a reboot. Three scans matched 239 process observations and the system settled after 32 seconds. The passive trial made no changes to other programs.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1374 | 1628 | 2268 | 359.4 |
| Visible panel, 50 s within that run | 1554 | 1628 | 2268 | 140.6 |
| Manual launch, panel closed, 20 s | 1492 | 1492 | 2040 | 15.6 |

CPU averaged 0.30% of one logical processor over 120 seconds. Private resident samples stayed under 2 MiB. Commit is a separate metric and exceeded 2 MiB. The x64 EXE is 232,448 bytes. The first pre-release manifest check exited 22. The retry succeeded in 376 ms with 31.25 ms CPU, 12,988 KiB peak total working set and 2,796 KiB sampled commit in the short-lived updater.

The controlled idle process showed no clear gain and its priority was restored. Tests used a simulated clock for repeated same-day results, multi-day credit, flat and adverse cooldowns and expiry. Separate processes exercised saved daily evidence, checksum rejection and migration from v0.42.0. The 14-day policy was tested with fixtures. This short desktop run cannot establish long-term savings or faster application returns.

## v0.42.0 adaptive profile capacity and intervention results

A 120-second isolated run on a live Windows desktop on AC used the offline sign-in argument. This simulated sign-in without a reboot. Windows reported 7,975 MiB of RAM, selecting the 6–12 profile range. Three scans matched 233 process observations. The monitor settled after 31 seconds. There was no sustained anomaly, natural background trial or verified speedup.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1521 | 1696 | 2292 | 328.1 |
| Visible panel, 50 s within that run | 1618 | 1696 | 2292 | 187.5 |
| Manual launch, 20 s | 1424 | 1448 | 2028 | 15.6 |

CPU averaged 0.27% of one logical processor over the longer run. Private resident samples stayed under 2 MiB. Commit exceeded 2 MiB. The x64 EXE is 230,912 bytes. One separate transient updater check took 828 ms elapsed and 31.25 ms CPU with 13,040 KiB peak total working set and 2,852 KiB sampled commit.

Controlled tests covered the three capacity bands, recent activity, contraction, protected cooldowns, checksum rejection and migration of v0.41.0 records. Panel testing exercised repeated English and Turkish rendering, resource cleanup and a simulated memory result. The separate idle application trial restored priority and showed no clear change. The illustrated result is fixture data, not a measured benefit on the live desktop.

## v0.41.0 dynamic application profiles

The isolated monitor ran on a live Windows desktop on AC with the offline sign-in argument. This simulated sign-in without rebooting. During 120 seconds the monitor saw 627 matched process observations in six scans and settled at 78 seconds. Its own memory hint was applied and restored once. No background trial or natural dynamic profile update occurred. No speedup or lasting memory saving is inferred.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Sign-in path, 120 s | 1316 | 1692 | 2248 | 343.8 |
| Visible panel, 50 s within that run | 1616 | 1692 | 2248 | 171.9 |
| Manual launch, 20 s | 1416 | 1440 | 2024 | 31.3 |

CPU averaged 0.29% of one logical processor in the longer run. Private resident samples stayed under 2 MiB. The last three samples were unusually low (440–596 KiB), lowering the mean. Commit exceeded 2 MiB. The 224,256-byte EXE also runs a separate short-lived update worker. One manifest check took 826 ms elapsed and 62.5 ms CPU with 13,032 KiB peak total working set and 2,848 KiB sampled commit.

Separate writer and reader processes used the same real QA executable metadata and a controlled adverse CPU outcome. The reader recovered the CPU pause without affecting memory eligibility. Controlled tests exercised different paths with the same file name, changed file identity and timestamps, positive ranking, expired and duplicate records, full-table cooldown protection, migration from v0.40.0 and corruption rejection. A failed first check exposed an inverted flat/adverse counter validation. Both cases passed after correction. The isolated priority restoration test passed. The idle performance comparison lacked a matched context and was skipped.

## v0.40.0 persistent application profiles and sign-in phases

An isolated monitor observed a live Windows desktop on AC using the offline sign-in argument. This simulates the launch path, without rebooting Windows or changing startup settings. In 120 seconds it recorded a 30-second settling interval and 230 matched process observations across three scans. No sustained CPU or memory episode, slow flag or external intervention occurred. CPU time averaged 0.17% of one logical processor. No startup speedup or energy gain is inferred.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Initial simulated sign-in, 120 s | 1762 | 1980 | 2616 | 203.1 |
| Visible panel, 50 s within that run | 1848 | 1980 | 2616 | 140.6 |
| Final simulated sign-in, 75 s | 1342 | 1452 | 1932 | 31.3 |
| Final manual launch, 20 s | 1392 | 1392 | 1936 | 15.6 |

The second build tightened candidate freshness to 45 seconds from observation, limited adverse return scoring to eight seconds, enlarged the on-demand details buffer and coalesced writes. The final repeat ran on an idle AC desktop with 217 matches, 30 seconds to settle and no trial. The manual control recorded no sign-in samples. The 1-2 MiB target covers private resident pages. Commit and short-lived worker peaks can be higher. The final 220,672-byte EXE checked the manifest in 848 ms (62.5 ms CPU, 13,012 KiB peak total working set, 2,828 KiB sampled commit).

Controlled tests covered first-minute and later CPU averages, identity and resource mismatches, stale evidence, a one-trial limit, recovery cancellation, outcome scoring, expiry and retry waits. Separate writer and reader processes verified CPU and memory isolation across restart, migration of older sign-in data and corruption rejection. The isolated desktop fixture exercised priority rollback. Its performance comparison was skipped due to unmatched context. No live slow-start intervention was demonstrated.

## v0.39.0 learning from recurring load

An isolated Rust monitor ran on a live Windows desktop on battery for 120 seconds using the offline sign-in argument. It settled after 30 seconds, observed 10 switches and matched 242 process observations across three evidence scans. No sustained CPU or memory episode, confirmed stall or eligible repeat trial occurred. External actions were disabled in passive observation. This does not demonstrate a speedup or a change in battery life.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Simulated sign-in, 120 s | 1562 | 1656 | 2280 | 390.6 |
| Visible panel, 50 s within that run | 1618 | 1656 | 2280 | 203.1 |
| Manual launch, 20 s | 1421 | 1424 | 1948 | 15.6 |

Mean CPU was 0.33% of one logical processor in the longer trial. Private resident samples met the 1-2 MiB target. Peak commit exceeded it. The x64 EXE is 214,528 bytes. Its separate updater check took 858 ms elapsed and 93.75 ms CPU, with 12,988 KiB peak total working set and 2,804 KiB sampled commit.

Controlled checks covered duplicate episodes, PID reuse, CPU versus memory separation, time limits, ranking credit and backoff after better, flat, worse and unknown outcomes. An isolated idle app exercised actual priority changes, early cancellation, external overrides and rollback. Its paired comparison was flat. The policy replay and Windows rollback test are separate from the live observation.

## v0.38.0 process and service evidence

An isolated Windows monitor on battery used the offline sign-in argument on a live desktop for 120 seconds. This simulated automatic launch without a reboot. Eight scans matched 836 process observations across intervals by PID and creation time. These are repeated matches, not unique processes. Load had not settled at the last sample (109 s). There was no learned slow flag, sustained CPU or memory episode, detected freeze or external scheduling action. No real culprit was established. A separate manual trial ran no evidence scans.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Automatic launch path, 120 s | 1605 | 1676 | 2288 | 562.5 |
| Visible panel, 50 s within that run | 1657 | 1680 | 2288 | 281.3 |
| Manual, 20 s | 1416 | 1424 | 2036 | 15.6 |

CPU averaged 0.47% of one logical processor during the longer run. Private resident samples met the 1-2 MiB target. Commit exceeded it. Samples cannot exclude transient peaks. The final 210,432-byte release includes a small label truncation fix after timing. A separate transient updater check took 878 ms elapsed and 93.75 ms CPU with 13,096 KiB peak total working set and 2,924 KiB sampled commit.

Controlled tests covered two-interval CPU and memory ranking, reused PIDs, missing memory readings, long gaps, dedicated and shared service identities, bilingual rendering and evidence expiry. Both history probes passed after the label fix. Startup, rollback and update verification passed. The idle comparison was skipped due to unmatched context. No causal attribution or speedup is claimed.

## v0.37.0 learned time to low load

A 120-second isolated monitor on a live Windows desktop used the offline sign-in argument. This exercises the automatic launch path without rebooting or changing the user's startup entry. On battery the monitor observed settling at 48 seconds. There was no prior baseline in this isolated run. A separate 20-second manual launch collected no startup duration. These measurements do not establish actual Windows boot time or a speedup.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Automatic launch path, 120 s | 1546 | 1636 | 2232 | 625.0 |
| Visible panel, 50 s within that run | 1607 | 1636 | 2232 | 375.0 |
| Manual launch, 20 s | 1422 | 1428 | 2024 | 15.6 |

The 1-2 MiB target covers private resident pages. Commit is a separate measure. The 205,824-byte x64 executable also runs a separate transient updater. One manifest check took 567 ms elapsed and 93.75 ms CPU with a peak total working set of 13,020 KiB.

A controlled sequence of 30, 45 and 30 seconds established a 30-second median. A subsequent 90-second run was flagged. Replay covered source isolation, missing intervals, pressure, expiry and interrupted starts. Separate writer and reader processes caught a FILETIME epoch overflow during development. After converting dates to days since 1970, the reader recovered the expected 30-second median. Older power profiles, corruption rejection, native rollback and signature checks passed. The matched idle fixture comparison was flat.

## v0.36.0 sign-in and sustained load

A 120-second isolated monitor on a live Windows desktop on battery used the offline sign-in argument. This simulated the launch path, without a reboot or actual login. Eight health samples yielded seven valid startup CPU intervals, no sustained episodes, no detected stalls and no external priority changes. A separate 20-second manual launch produced two health samples and zero startup intervals. The full five-minute cutoff, missing data, streak reset across long gaps and repeat episode counting were tested with controlled inputs. No performance gain or battery life gain is inferred.

| Trial | Mean private resident KiB | Peak sampled KiB | Peak commit KiB | CPU ms |
|---|---:|---:|---:|---:|
| Sign-in path, 120 s | 1546 | 1612 | 2236 | 484.4 |
| Visible panel, 50 s within that run | 1598 | 1612 | 2236 | 265.6 |
| Manual, 20 s | 1412 | 1436 | 1980 | 15.6 |

The monitor used 0.40% of one logical processor on average in the longer run. Private resident memory stayed below 2 MiB in these samples. Commit exceeded 2 MiB. The final x64 file is 202,240 bytes. A separate transient manifest check took 823 ms elapsed and 15.6 ms CPU with a peak total working set of 13,076 KiB. The isolated idle fixture comparison lacked a matched context and was skipped.

## v0.35.0 adaptive scheduling and bilingual controls

One 140-second Windows desktop run on AC with an isolated Rust monitor. The native status panel opened without activation around 23 seconds and closed around 98 seconds. The test checks visibility, painting, no minimization and closure. Independent readers sampled the same process.

| Phase | Window | Mean private resident KiB | Peak sampled KiB | Peak private commit KiB | CPU ms |
|---|---|---:|---:|---:|---:|
| Before | 4-19 s | 1410 | 1416 | 2020 | 15.6 |
| Visible | 34-89 s | 1499 | 1612 | 2236 | 203.1 |
| After | 112-132 s | 1170 | 1204 | 2072 | 0 recorded |
| Whole run | 0-140 s | 1370 | 1612 | 2236 | 296.9 |

The 1-2 MiB target covers private resident pages. Commit exceeded 2 MiB. CPU time averaged 0.21% of one logical core. Concurrent development and Windows paging can affect the samples. Nine energy readings, eight AC training intervals, three switches and 71 stall probes produced no detected stalls, no adaptive transitions and no background priority changes. The test isolates user settings and protects other apps. No battery discharge, runtime improvement or speedup was measured.

Controlled tests covered separate AC and battery learning, quiet and burst thresholds, early restoration, service cadence and EcoQoS rollback. Setup and tray tests switched native labels in both directions. Two cosmetic changes after timing localized a session suffix and changed heat protection severity in the power row. The rebuilt setup/menu probe and Turkish panel preview passed.

The final x64 EXE is 200,192 bytes. A separate GitHub manifest check failed once with code 22 and succeeded on retry (450 ms elapsed, 62.5 ms CPU, 13,084 KiB peak total working set, 2,888 KiB sampled commit). This short-lived updater runs separately from the monitor.

## v0.34.0 persistent power profiles and visible panel

**One live desktop session.** The isolated Rust monitor sampled real Windows activity on AC. It opened its native panel without activating it at the first check after 23 seconds and closed it after 98 seconds. The test requires a rendered panel, repeated visibility checks, no minimization and successful closure. Separate readers measured the same process before, during and after display.

| Phase | Window | Samples | Mean private resident | Peak sampled resident | Peak private commit | CPU time |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Closed | 4-19 s | 3 | 1,410 KiB | 1,416 KiB | 2,012 KiB | 15.625 ms |
| Open | 34-89 s | 7 | 1,005 KiB | 1,632 KiB | 2,232 KiB | 125 ms |
| After closing | 112-132 s | 3 | 772 KiB | 784 KiB | 2,192 KiB | 15.625 ms |

The open interval used 0.23% of one logical CPU. Windows working set residency varied considerably within this run. The lower open mean does not establish a memory saving. The 1-2 MiB design target refers to private resident pages. Private commit exceeded 2 MiB and shared Windows libraries are excluded. Across 140 seconds, 15 samples averaged 1,028 KiB private resident with 281.25 ms of CPU time. Eight AC profile samples were learned. Three app switches, two tunnel activity signals, two remote activity signals, no stalls and no background changes were recorded. The desktop test disables production registry writes and external priority changes.

**Cross-process tests.** A writer trained separate AC and battery profiles on controlled inputs and saved them to the isolated registry value. Another process verified the exact averages and counts without restoring temporary actions. Tests also covered invalid ranges, independent expiration, future dates, checksum failure, learning pause and migration from MW17, MW27 and MW30. No physical reboot or battery runtime measurement was performed.

**Distribution.** The EXE is 176,128 bytes. A live update check took 917 ms and 46.88 ms CPU, peaking at 13,020 KiB total working set and 2,828 KiB sampled private commit in the transient updater.

## v0.33.0 power profiles and native status window

**Desktop, panel closed.** A 150-second isolated run on AC averaged 862 KiB private resident over 16 samples, with a 1,400 KiB sampled peak and 2,036 KiB peak sampled private commit. CPU time was 187.5 ms (0.125% of one logical CPU). Read/write byte deltas were zero. There were 74 responsiveness checks, ten power samples, zero app switches, zero adaptive intervals and no external priority changes. No freezes were detected. This first run preceded a change to the technical details dialog, which stayed closed.

**Concurrent comparison.** Over 90 seconds and ten samples per process, installed v0.32.0 averaged 598 KiB resident (828 KiB peak, 46.875 ms CPU). Fresh isolated v0.33.0 averaged 1,010 KiB (1,404 KiB peak, 125 ms CPU). Different process ages, learning state and build modes limit comparison.

**Final desktop check.** In 100 seconds on AC with the panel closed, 11 samples averaged 972 KiB private resident and peaked at 1,412 KiB. Peak sampled private commit was 2,036 KiB. CPU time was 109.375 ms. Four switches and seven energy readings produced six valid AC profile samples and no battery samples. No additional adaptation was triggered. The monitor applied and restored one self memory hint, with zero background changes and zero confirmed stalls.

**Controlled checks.** Replay covered separate power profiles, source changes, stale intervals, quiet and busy loads, conservation and thermal protection. Physical battery runtime and performance gains were not measured. A hidden Win32 fixture checked severity order and rendered a simulated critical case to a bitmap. One extra GDI object was observed after initial rendering. After warming both languages, 20 further create, paint and destroy cycles showed no additional GDI or USER handle growth. These tests do not measure private memory while a visible panel is open.

**Distribution.** The EXE grew from 159,232 to 174,592 bytes. A live manifest check failed once (22) then passed on retry in 726 ms with 46.88 ms CPU, 13,816 KiB peak total working set and 2,872 KiB maximum sampled private commit. The updater is separate from the resident memory target.

## v0.32.0 VPN and remote access protection

**Final isolated desktop run on AC.** Over 150 seconds, 16 samples averaged 1,123 KiB private resident memory and peaked at 1,532 KiB. Peak sampled private commit was 2,072 KiB. CPU time was 171.875 ms (0.115% of one logical CPU) and additional read/write bytes were zero. The monitor recorded six switches, 76 responsiveness probes, no detected stalls and no background priority changes. All ten power samples were on AC. Battery behavior was exercised by replay, without switching the device to battery.

All eight network samples identified a tunnel. The 258 non-loopback TCP observations include repeated sockets. No eligible remote port was observed and tunnel activity did not reach the threshold. This run verifies passive detection, not a live remote transfer, battery savings or a system speedup.

**Concurrent comparison.** In 120 seconds with 13 samples each, installed v0.31.0 averaged 409 KiB private resident (424 KiB peak, 46.875 ms CPU). Newly started isolated v0.32.0 averaged 1,192 KiB (1,508 KiB peak, 140.625 ms CPU). Process ages, isolation and working set residency differ. These numbers cannot isolate the cost of the feature.

**Controlled tests.** A synthetic SMB row targeting TEST-NET-1 exercised the real Windows route lookup without sending traffic. The initial bounded table missed the preferred interface behind virtual adapters. Direct interface lookup by index fixed it and the regression test passed. Replay covered directional thresholds, owner matching, interface changes, stale intervals and counter resets. Before that fix the independent two-process loopback and 230-second idle fixture tests passed with priority restoration and a flat trial result.

**Distribution.** The EXE is 159,232 bytes. A transient live manifest check took 818 ms and 31.25 ms CPU with 13,008 KiB peak total working set and 2,824 KiB maximum sampled private commit. This worker is separate from the monitor's private resident target.

## v0.31.0 local TCP and dedicated service paths

**Real desktop on battery.** In 180 seconds the isolated monitor averaged 1,269 KiB private working set over 19 samples, with sampled peaks of 1,464 KiB resident and 1,948 KiB private commit. It consumed 265.625 ms of CPU time (0.15% of one logical CPU) and recorded zero additional read/write bytes. All 13 power samples showed reduced monitoring. There were eight foreground switches, 61 responsiveness probes, no detected stalls, 135 services across 125 hosts and nine hosts measured for costs. Eight network checks found no matching paths. No tracked provider was sampled and no external priority change was applied. This run does not validate a natural service-mediated dependency or demonstrate a system speedup.

**Concurrent 120-second comparison.** Installed v0.30.0 averaged 709 KiB private resident (856 KiB sampled peak, 125 ms CPU). Fresh isolated v0.31.0 averaged 1,328 KiB (1,464 KiB sampled peak, 203.125 ms CPU). Both had 13 samples. Different process ages, learning state and isolation prevent attributing the increase solely to network checks.

**Controlled checks.** Two real Windows processes connected over IPv4 loopback. The Rust probe matched both owners and confirmed the independent socket veto. A separate idle fixture completed 180-second admission, CPU and memory trials and priority restoration in 230.6 seconds with a flat result. Synthetic tables covered IPv6, missing rows, a listening endpoint, direct and two-hop paths and rejection of shared, duplicate and stopping service hosts. Activity replay covered stagnant counters and reused PIDs. No test service was installed.

**Distribution.** The x64 executable is 155,648 bytes. One live manifest check took 921 ms and 46.88 ms CPU, with 13,024 KiB peak total working set and 2,828 KiB maximum sampled private commit. The transient updater is outside the resident private RAM target.

## v0.30.0 indirect use and sustained startup costs

**Real desktop.** In 240 seconds on battery, 25 samples showed a mean private working set of 774 KiB, a sampled peak of 1,396 KiB and a peak sampled private commit of 1,916 KiB. CPU time was 281.25 ms with zero additional read/write bytes. The monitor recorded 15 foreground switches, 81 responsiveness checks, no confirmed stalls and seven discovery scans. There were 21 foreground context checks, zero eligible provider samples and no inferred dependencies or background priority changes. All 17 energy samples indicated reduced monitoring. The isolated monitor uses real Windows observations with external priority changes suppressed. A four-minute session cannot validate the seven-day recommendation threshold or demonstrate improved startup performance.

**Concurrent overhead.** Installed v0.28.0 averaged 401 KiB private working set (peak 408 KiB, CPU 140.625 ms). Isolated v0.30.0 averaged 688 KiB (peak 708 KiB, CPU 171.875 ms). The new build used 287 KiB more on average and 31.25 ms more CPU time. Each Rust reader sampled 13 times over 120 seconds. The installed process and the isolated monitor differ in history, session age and tray integration. The results are overhead observations, not a causal comparison.

**Windows fixture.** The 230.53-second isolated run identified a real parent PID, validated creation order and rejected the low-cost child across timed readings. It also verified the loopback veto, linked-process priority protection, exclusion, EcoQoS and memory priority restoration. The child is a dedicated Windows process. Its foreground role and discovery eligibility were supplied by the test. The ordinary desktop fixture also restored priority and classified the memory comparison as flat. No production startup entries were changed.

**Deterministic Rust tests.** On a modeled 8 GiB system, a 4 MiB idle client and a one-sample spike failed the cost gate. A sustained 128 MiB client and a 5% single-core workload qualified independently. Just below 5% did not. A long measurement gap cleared the series. The switch replay distinguished repeated bursts after quiet intervals from constant CPU work. Seven simulated days established ranking. The highest-cost candidate was suppressed on evidence of indirect use. Tests also exercised stale history, direct use, process identity, pause and migration. These tests establish decision behavior, not the accuracy of inferred real-world dependencies such as traffic through a VPN service.

**Release.** The Windows x64 executable is 147.5 KiB. A separate read-only manifest check took 1,502 ms, including 31.25 ms CPU, and peaked at 13,908 KiB total working set and 2,788 KiB sampled private commit. The 1–2 MiB target applies to steady monitor private working set. Isolated service reporting, startup setup and undo, update rejection, rollback and install tests passed.

## v0.29.0 CPU priority and background connectivity

**Real desktop.** On battery, 25 samples over 240 seconds showed a mean private working set of 733 KiB, a sampled peak of 1,400 KiB and a peak sampled private commit of 1,924 KiB. The monitor used 296.875 ms of CPU time with no increase in process read or write bytes. It recorded four switches, 71 response checks, no confirmed stalls, eight scans, no eligible background candidates and one restored self-memory hint. All 17 power samples indicated reduced monitoring. The passive build uses actual Windows observations and suppresses changes to external apps. This measures monitor overhead. No system-wide speedup, power saving or application-specific gain was established.

**Concurrent overhead.** Installed v0.28.0 averaged 487 KiB private resident memory (608 KiB peak, 203.125 ms CPU). Isolated v0.29.0 averaged 682 KiB (888 KiB peak, 187.5 ms CPU). Both readers sampled every ten seconds over the same two minutes. Session age, tray integration, build and saved state differ. This is not a controlled test of optimization effectiveness.

**Extended fixture.** `tests/automatic.ps1` held a loopback TCP listener on its own test runner. The Rust check rejected that PID and accepted a separate idle fixture with no endpoints. Synthetic owner tables exercised both address families, both protocols and truncated input. Real CPU and I/O counters were sampled for 180 seconds. A generic name, a minimized window, 32 MiB, light CPU deltas, return history and pressure were supplied for policy decisions. Tests rejected missing return history, high risk, excess CPU work and changed I/O. No third-party app was enrolled.

**Windows priority test.** The isolated process used a real 15-second confirmation and a ten-second EcoQoS and below-normal priority change. A separate external observer saw Normal, BelowNormal and Normal again ten seconds after the drop. The fixture verified EcoQoS, restoration and handling of an outside priority change. The extended run took 230.55 seconds. The separate memory comparison was flat. The short desktop fixture skipped an unmatched comparison. The test does not establish the behavior of a live VPN, messaging app or network drive. A process can depend on another process without owning a socket.

**Release.** The Rust EXE is 142 KiB. The temporary read-only update worker took 918 ms including 171.88 ms CPU, with 13,028 KiB peak total working set and 2,828 KiB peak sampled private commit. The 1–2 MiB budget applies to resident private working set. The temporary endpoint buffer is capped at 128 KiB, outside the steady-state measurement. Startup, migration, service report, signature rejection, installation and rollback tests passed.

## v0.28.0 automatic desktop app discovery

**Real desktop.** Over 225 seconds on battery, an external Rust reader took 24 samples. Private working set averaged 1,040 KiB and peaked at 1,432 KiB among samples. Peak sampled private commit was 1,900 KiB. CPU time was 328.125 ms and read/write byte counters did not increase. Nine switches, 109 response checks, no confirmed stalls and six scans were observed. The monitor restored its own single memory hint. No external app qualified and no background hint was applied. The isolated monitor collects real Windows observations but cannot change other desktop apps. These data measure monitoring overhead. They cannot establish RAM savings or a speedup from a new app.

**Concurrent sample.** The installed version observed on this PC was v0.26.0. Over the same 120 seconds, external Rust readers took 13 samples each. Installed v0.26.0 averaged 567 KiB private working set (peak 1,420 KiB, CPU 203.125 ms). Isolated v0.28.0 averaged 1,179 KiB (peak 1,432 KiB, CPU 187.5 ms). Session age, history, build and tray integration differ. The 612 KiB higher average is observational.

**Controlled checks.** The Rust tests exercised generic installed paths, rejection of unsupported locations and sensitive names, built-in name bypass prevention, PID reuse, same-logon validation, the permanent group exclusion, session exclusions, time gaps, memory changes and the three-minute threshold. The ordinary desktop fixture restored priority and skipped an unmatched comparison. The extended fixture took 205.31 seconds. Real CPU and I/O counters on a dedicated Windows process were sampled across 180 seconds. The dynamic slot became eligible only at the last sample and was then excluded. The separate 15-second check and 10-second priority trial restored the initial priority and classified the comparison as flat.

**Scope.** The test supplies a generic name, minimized-window state and 32 MiB reading. It does not qualify a real third-party app from its installation directory, force desktop pressure or measure app-specific benefit. The memory priority and rollback test runs separately on the same dedicated process. Run the extended test after an isolated build with `tests/automatic.ps1`. The optional `build.ps1 -IsolatedTests -DiscoveryOnly` rebuilds its two probes.

**Release.** The EXE is 140 KiB. A read-only manifest check took 882 ms and 125 ms of CPU time. The temporary worker peaked at 14,040 KiB total working set and 2,920 KiB sampled private commit. The 1–2 MiB target applies to the monitor's private working set. Isolated startup, history migration, service report, signed update rejection, rollback and install checks passed.

## v0.27.0 delayed return checks and viewer support

**Desktop overhead.** On battery, the isolated monitor ran for 210 seconds with 22 samples. Mean private working set was 1,324 KiB and the sampled peak was 1,476 KiB. Peak sampled private commit reached 1,988 KiB. CPU time increased by 328.125 ms. Process read and write byte counters did not increase. There were 99 response checks, no confirmed stalls, seven scans, no foreground switches and no eligible targets. The passive test suppresses external changes.

**Same desktop, overlapping 120 seconds.** Across 13 samples each, installed v0.26.0 averaged 786 KiB private working set (peak 936 KiB) and used 78.125 ms CPU. Isolated v0.27.0 averaged 1,391 KiB (peak 1,476 KiB) and used 140.625 ms CPU. The latter averaged 605 KiB more private resident memory and used 62.5 ms more CPU time. The installed process and the isolated monitor differ in age, tray integration and history. These are short observations of overhead. They do not measure the impact of optimizing other applications.

**Delayed checks.** A short Windows fixture test restored the original priority and skipped the comparison because the periods were unmatched. Two separate runs of `tests/delayed.ps1` used dedicated idle processes with real Windows memory priority changes after 15 seconds. They restored normal priority after 10 seconds and sampled private resident memory again roughly 181 seconds after the change. Both restored priority. The first comparison was unmatched and the second was flat. Neither demonstrated retained savings. The fixture supplies eligibility and assumes a responsive return for classification. It does not switch the user's focus or reproduce opening a document.

**Coverage and limits.** Tests exercised recognized and rejected paths for all five new viewers, the exclusion menu, persisted settings, 864-byte migration, new history reload and corruption handling. The viewers were absent from the nine recognized installation paths on the test machine. Their own workloads were not exercised. Rust tests covered retained memory, rebound, missing measurements, changed power, CPU feedback, stalls, bounded counts and simulated day rollover. The 14-day summary counts observed outcomes. A full fortnight of user activity and a causal performance gain have not been measured.

**Distribution.** The release executable is 130.5 KiB. A read-only manifest check took 781 ms and 62.5 ms of CPU time, with 13,936 KiB peak total working set and 2,752 KiB sampled peak private commit for the temporary worker. The 1–2 MiB target covers private resident memory of the steady monitor. Service reporting, startup, updater rejection, installation and rollback passed in isolation.

## v0.26.0 paired background feedback

**Controlled comparison.** A separate idle Windows fixture received a real temporary memory priority change after 15 seconds untouched, followed by restoration after 10 seconds. The first comparison was skipped. A second run completed in 25.23 seconds and was classified flat. Both restored the original priority. Eligibility and pressure were supplied by the test. No system pressure was induced. No gain was detected in the matched pair.

**Decision tests.** Rust checks covered natural memory recovery, an additional working set drop beyond that trend, excess page faults, power and window changes, missing replies, faster responses, stalls, mode isolation and waiting longer after two neutral results. Controlled timing and counters test decisions only. The CPU and EcoQoS checks also exercised Windows priority changes, external override and rollback on the fixture.

**Real desktop.** An isolated monitor ran on battery for 150 seconds. The Rust reader sampled 16 times at ten-second intervals. Mean private working set was 1,413 KiB, sampled peak 1,436 KiB and peak private commit 1,920 KiB. CPU time was 93.75 ms and process read/write byte deltas were zero. There were 37 response checks with no confirmed stall, no app switches, no eligible background apps and no priority hints. This build suppresses external app changes. This run measures overhead and cannot demonstrate everyday performance gains.

**Overlap.** During a concurrent 60-second slice, two independent readers took seven samples each. Installed v0.25.0 averaged 1,269 KiB private resident memory (peak 1,292 KiB, CPU 62.5 ms). Isolated v0.26.0 averaged 1,423 KiB (peak 1,440 KiB, CPU 31.25 ms). The latter used 154 KiB more on average. Independent sample times explain the different peaks. Session age, tray UI and test isolation differ. These short samples cannot attribute the differences to the code change.

**Distribution.** The release EXE is 128 KiB. A separate read-only GitHub manifest check took 484 ms and 31.25 ms of CPU time. The worker peaked at 13,992 KiB total working set and 2,840 KiB sampled private commit. The 1-2 MiB goal covers the resident monitor's private working set. Isolated startup, settings, history, service reporting, update rejection, rollback and installation tests passed.

## v0.25.0 battery and thermal adaptation

The isolated monitor ran on battery on a real desktop for 150 seconds. Windows remained on the Balanced plan. An external Rust reader took 16 samples. Private working set averaged 1,223 KiB and peaked at 1,428 KiB among samples. Private commit peaked at 1,916 KiB. Monitor CPU time increased by 203.125 ms, with zero additional process read/write bytes. The release executable is 125 KiB.

All nine energy observations reported battery discharge, a Windows thermal zone and monitor EcoQoS. Mean sampled whole-device discharge was 10.307 W. The maximum reported zone reading was 56.0 °C. Neither value isolates the application's impact. No extra conservation trigger occurred naturally. There were 36 response checks, no confirmed stalls and one self-memory hint restored. The passive build suppresses changes to other apps.

Controlled Rust tests covered battery absence, low battery, AC restoration, missing and malformed telemetry, sustained draw, rising zone temperature and recovery. A separate Windows test process exercised monitor EcoQoS and restoration. Existing startup, history, priority, service and signed update checks passed. This short observation cannot determine battery runtime gains, cooling or energy savings. Those require repeated matched workloads and comparable charge and thermal conditions.

## v0.24.0 background discovery

The isolated monitor observed a real desktop for 150 seconds with writes to other applications suppressed. The external Rust sampler took 16 readings. Private working set averaged 680 KiB and peaked at 1,420 KiB among sampled values. Private commit peaked at 1,936 KiB. CPU time increased by 218.75 ms, with zero additional process read/write bytes. Resident pages fluctuated between 292 and 1,420 KiB. This single session cannot establish a reduction relative to previous releases.

Five discovery passes ran. The final snapshot reported zero minimized processes, zero supported matches and zero qualified discoveries. Eleven foreground switches, 76 response checks, no confirmed stalls and one self-priority adjustment with successful restoration were observed. There was no eligible external intervention. External memory savings and responsiveness gains remain unmeasured.

Deterministic Rust checks covered duplicate windows, scan limits, 120-second evidence, stale observations, changed window/PID/creation time, I/O activity, small working sets, ranking and path validation. A separate isolated process exercised Windows token, child-process and private-memory checks, actual memory priority, EcoQoS, CPU class and rollback. The setup and restart probes covered the expanded menu, exclusions and 13 risk scores. Update replacement, tamper rejection and rollback passed. The 121.5 KiB release EXE excludes test fixtures.

## v0.23.0 workload, memory and disk signals

A 40-second prototype using PDH averaged 4,966 KiB private working set. It exceeded the target and was discarded. The release samples the Windows volume with zero desired file access. Each successful disk performance request is paired with a release of its counter reference. Unsupported counters produce no prediction.

Before removing the memory balloon, a 120-second passive run averaged 1,050 KiB private working set with a 1,080 KiB sampled peak and 1,564 KiB peak commit. CPU time was 125 ms. Of 30 valid disk intervals, two yielded positive forecasts. Both were followed by another interval at or above the predicted threshold. The quick EXE build went undetected.

A separate 30-second observation during a full Rust build recorded nine samples under build protection, one RAM forecast and one self-priority hint applied and restored. One disk prediction was confirmed. These few results cannot establish general accuracy, time saved or a speedup. The isolated monitor never changed foreground projects. No live game or meeting was initiated. Deterministic tests covered game and meeting signals, stale data, counter gaps, disk hits and misses and falling commit capacity.

After switching to silent pressure handling, a 45-second passive run averaged 1,017 KiB private working set over six readings, peaking at 1,052 KiB. Peak private commit was 1,536 KiB. CPU time was 31.25 ms. One disk forecast had no eligible follow-up sample. No background changes or confirmed stalls occurred. The 3,040-byte model runs inside the 116.5 KiB release EXE. Pressure confirmation and recovery were exercised with controlled inputs. The release binary was checked for absence of the old memory prompt. No forced low-memory stress was applied.

## v0.22.0 workload protection and short-term forecasts

A QA-only Rust process sampled Windows private working set, commit, cumulative CPU time and process I/O counters every ten seconds. Both monitors observed the same desktop for overlapping periods. The installed monitor was already warm. The isolated run started fresh, suppressed public tray registration and external adjustments, and used separate test state. This is a footprint check. Different lifetimes and operating modes prevent attributing differences to the new code.

| Monitor | Time | Readings | Mean private KiB | Peak sampled private KiB | Peak sampled commit KiB | CPU ms | Additional read / write bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| v0.22.0 passive | 120 s | 13 | 1,050 | 1,080 | 1,544 | 62.5 | 0 / 0 |
| v0.21.0 installed | 80 s | 9 | 641 | 784 | 2,384 | 31.25 | 0 / 0 |

The 2,984-byte model evaluated 24 valid workload intervals. Eight switches and 56 responsiveness checks produced no confirmed stalls, forecast positives, guarded samples or eligible background candidates. These observations do not measure forecast accuracy or speedup. Controlled Rust replays covered consecutive drops, recovery, stale data, rapid switching, a communication app, high system CPU in a development context and the low-memory confirmation delay. Isolated desktop priority restoration, history, service reporting and updater rollback passed. The release EXE is 113 KiB and excludes the test sampler.

## v0.21.0 adaptive priority feedback

A 120-second passive desktop run sampled the isolated monitor every 10 seconds. Private working set averaged 514 KiB and peaked at 1,012 KiB among 13 readings. Private commit peaked at 1,544 KiB. The process used 93.75 ms CPU with zero additional read or write bytes during the interval. Resident pages fluctuated substantially, so the low mean cannot be extrapolated to all sessions. The 110 KiB release EXE includes the update worker.

The run observed nine switches, 62 responsiveness checks, no confirmed stalls and no eligible background targets. Passive observation suppresses external adjustments. It establishes neither a speedup nor a reduction in stalls. The standard sample measured 9 of 124 service hosts. An earlier optional elevated v0.20 report measured 125 of 125 on the same machine at a different time. The v0.21 two-interval worker ran with standard permissions. Elevated v0.21 coverage remains unverified.

Controlled checks exercised separate risk scores, a confirmed stall input, quick return, stale response, delayed recovery with and without pressure relief, and cross-process history restore. A separate idle fixture tested reversible Windows priority and EcoQoS changes. Synthetic CPU traces distinguished a burst from sustained use and rejected counter regression. Isolated update replacement and rollback passed.

## v0.20.0 native Rust update worker

Three checks per implementation fetched and verified the same public v0.19.0 manifest before publication. Values below are medians. The Rust EXE ran with --check-only. The compatibility client ran under Windows PowerShell 5.1 with -ManifestOnly. Each run used a fresh process. A 20 ms sampler read the process peak total working set, including shared pages. CPU time is cumulative process time. Network, cache and scheduling differences can influence these small sequential samples.

| Manifest only | Previous PowerShell test client | Rust worker |
| --- | ---: | ---: |
| Peak total working set | 95,784 KiB | 12,956 KiB |
| Sampled private commit | 76,312 KiB | 2,784 KiB |
| CPU time | 500 ms | 62.5 ms |
| Elapsed time | 784 ms | 347 ms |

The worker used about 86.5% less peak total working set and 87.5% less CPU time in this test. This excludes full image downloads, replacement, elevation and Windows sign-in. The previous single v0.19 measurement used a separate run.

The resident observer ran for 120 seconds beside the existing monitor. Across 13 ten-second samples its private working set averaged 1,057.2 KiB and ranged from 988 to 1,112 KiB. Private commit ranged from 1,488 to 1,600 KiB. CPU time increased 46.875 ms. It observed 32 window probes, no app switches and 131 services in 121 hosts. This was a quiet desktop interval. Sampling may miss transient peaks. The isolated build suppressed tray registration, user history writes and changes to other apps.

Native fixture tests exercised the manual and silent launch paths, version gate, wrong pin, modified EXE, signed version mismatch, clean shutdown, replacement, failed launch, restored original bytes, readiness and backup cleanup. The one-shot service report ran without elevation. No actual UAC prompt, elevated access or sign-out was tested.

## v0.19.0 service activity and sign-in updates

A 120-second passive desktop test observed 132 running services in 122 hosts, including five shared hosts. The current account could measure nine matching hosts. Their combined private commit was 39 MiB and the reported CPU delta was zero at millisecond resolution over the 15-second interval. This is partial coverage. Independent dependency queries returned both counts for 122 services, of which 84 had a prerequisite or an active dependent. No service was stopped or configured.

| Resident observer metric | Result |
| --- | ---: |
| Samples at ten-second intervals | 13 |
| Mean private working set | 629.8 KiB |
| Sampled private working set | 368 to 964 KiB |
| Private commit | 1312 to 1416 KiB |
| CPU time increase | 31.25 ms |
| Focus switches and window probes | 3 and 62 |

Sampling can miss transient peaks. The installed monitor kept running. The isolated observer suppressed tray registration, automatic update launch, history writes and changes to external apps. No claim about energy saved or overall acceleration follows.

The 1–2 MiB target applies to the resident observer. A separate Windows PowerShell 5.1 process fetching and verifying the prior public release manifest reached 86,540 KiB peak total working set by 1.35 seconds. This includes shared pages. Full download and installation costs can differ.

Isolated tests covered migration of a prior sign-in command, opt-out and re-enabling, launcher construction with a mock release function, signature rejection, version checks, replacement, restart and rollback. A real Windows sign-out and unattended upgrade at the next sign-in were not exercised.

## v0.18.0 adaptive CPU priority and startup cleanup

Over 120 seconds the passive desktop run observed eight switches, five valid learning intervals and 62 window probes. No stall, supported target, idle check or priority change occurred. The installed version stayed open while the release was built. The isolated observer suppresses tray registration, user history writes and changes to other apps.

| Metric | Result |
| --- | ---: |
| Samples at ten-second intervals | 13 |
| Private working set, mean | 386.8 KiB |
| Sampled private working set | 108 to 892 KiB |
| Private commit | 1256 to 1344 KiB |
| CPU time increase | 15.625 ms |
| Process read and write byte deltas | 0 / 0 |

Sampling excludes startup and can miss peaks. The baseline was still warming up. This observation measures the monitor's overhead only. It cannot demonstrate energy savings, faster startup or improved responsiveness.

The isolated Windows process test used synthetic eligibility, time and activity signals with a real idle process. It verified EcoQoS and below-normal CPU class, restoration on activity, preservation of a third-party priority override, and independent memory priority recovery. Rapid switching and prior quick-return penalties blocked CPU eligibility in the policy test. Separate registry fixtures verified removal, command preservation, rejection of conflicting entries and restoration outside the real Run key. No actual sign-in or user startup change was tested. Learning, stalls, setup, exclusions and signed update rollback passed.

## v0.17.0 persistent learning and startup review

During a 120-second desktop run, an isolated monitor observed five switches, three valid intervals, 45 window probes and no stalls. No next-app prediction, startup recommendation or background priority change occurred. The installed monitor kept running. The isolated observer suppresses tray registration, other-process changes and user history writes. The release was built during observation.

| Metric | Result |
| --- | ---: |
| Samples at ten-second intervals | 13 |
| Private working set, mean | 606.2 KiB |
| Sampled private working set | 132 to 884 KiB |
| Private commit | 1240 to 1328 KiB |
| Next-app model | 2848 bytes |
| CPU time increase at counter resolution | 0 ms |
| Read and write byte deltas | 0 / 0 |

Startup and short peaks may be missed. The observation did not cover a daily process snapshot or registry write overhead. The short run cannot establish prediction accuracy, startup speedup or RAM saved.

Two separate test processes used a dedicated registry value with synthetic app transitions. The second process recovered a prediction after both apps reappeared. Tests checked time expiry, clock rollback, checksum failure, pause and erasure. The test value was removed. Simulated 8 and 32 GiB configurations gave different outcomes for a 100 MiB sample. A candidate qualified on the seventh simulated day and disappeared on foreground use. Actual sign-in behavior and multi-day recommendation accuracy remain unmeasured. Isolated stall detection, menu, exclusions, priority restoration, signed updates and rollback also passed.

## v0.16.0 foreground stall diagnostics

A 120-second passive desktop run recorded 63 window checks, seven app switches, four valid learning intervals and zero repeated timeouts. The installed monitor continued running. This isolated build suppressed tray registration and could not change other apps' priorities. The release was built during the observation.

| Metric | Result |
| --- | ---: |
| Samples at ten-second intervals | 13 |
| Private working set, mean | 277.5 KiB |
| Sampled private working set | 56 to 884 KiB |
| Private commit | 1232 to 1320 KiB |
| CPU time delta | 15.625 ms |
| Read and write byte deltas | 0 / 0 |

The first sample excludes startup. Sampling can miss peaks. No natural stall occurred, so the run cannot establish real-world detection accuracy or explain a past freeze.

The isolated desktop test created a hidden message-only window on a separate thread. It withheld message processing, interrupted one pending sample, confirmed a subsequent pair of real timeouts, rejected a duplicate and verified recovery after message processing resumed. Foreground and own-process checks were bypassed for this fixture only. Synthetic boundary checks covered UI thread, CPU and memory thresholds and missing measurements. Setup, exclusions, priority restoration and signed update rollback tests also passed.

## v0.15.0 return-aware protection

The 120-second passive desktop test captured 11 switches and seven valid intervals. The final pace score was 28, above the rapid-switching threshold of 16. No next-app forecasts or supported candidates occurred. The observer had no permission on its handles to modify other applications and suppressed tray registration. The installed version kept running.

Across 13 samples at ten-second intervals, the private working set averaged 339.7 KiB (48 to 876 KiB) and private commit ranged from 1236 to 1324 KiB. CPU time and process read and write counters showed no measurable increase between the first and last samples. This excludes startup and may miss short peaks. No conclusion about system RAM saved or response time follows from this run.

The isolated desktop probe simulated timestamps for cold start, repeated focus, fast switches, repeated returns, post-hint protection, missing feedback, delayed feedback and interrupted context. A separate idle fixture exercised the real Windows memory priority change and restoration in 25.2 seconds with simulated pressure and window state. Setup, exclusions, signed update validation, restart and rollback checks passed in isolation.

## v0.14.0 automatic optimization and exclusions

### Desktop observation

For 150 seconds an isolated observer used real foreground events. It could read eligible process counters but lacked permission on its handles to change other processes and disabled background writes. The installed monitor kept running. This build suppresses tray registration.

| Metric | Result |
| --- | ---: |
| Samples at ten-second intervals | 16 |
| Private working set, mean | 252.5 KiB |
| Sampled private working set | 124–880 KiB |
| Private commit | 1240–1328 KiB |
| CPU time delta | 15.625 ms |
| Process read and write byte deltas | 0 / 0 |
| App switches and valid intervals | 21 / 13 |
| Correct next-app predictions | 2 of 4 |
| Supported observations, idle checks, background hints | 0 / 0 / 0 |

No eligible foreground app was seen. The run measures quiet-path overhead and does not demonstrate faster app switching or memory savings. The counters exclude the updater, startup dialogs, menu use and shared pages. Sampling can miss brief peaks.

### Controlled checks

The isolated suite exercised menu structure, preference persistence in a test registry value, path filtering, candidate freshness, app exclusions, disabling, current and predicted app protection. An injected I/O counter change cancelled a pending check. With simulated pressure and a separate real idle process, the probe read Windows priority 5, lowered it to 4 after 15 seconds of inactivity and verified restoration to 5 ten seconds later. It checked the cooldown. The probe supplies candidate and window state directly. It does not exercise actual minimized-window discovery. No user's process was modified.

    .\build.ps1 -IsolatedTests
    .\test.ps1 -IsolatedTests
    .\tests\desktop.ps1
    powershell.exe -NoProfile -NonInteractive -File tests\update.ps1
    .\tests\passive.ps1 -Seconds 150

[Support the project](https://buymeacoffee.com/ezerche)

## v0.13.0 compact desktop release

The four-minute pre-change baseline used the v0.12 engine with extra aggregate reporting. It saw 22 switches, 12 valid intervals, a learned CPU baseline of 36% and no CPU alerts. One of three next-app predictions was correct. The observed peak private working set was 876 KiB.

The v0.13 isolated run lasted 100 seconds with 11 samples. Private working set ranged from 68 to 892 KiB and private commit from 1248 to 1336 KiB. The process observed seven switches and four valid intervals. The CPU model was still warming up. A value of 101 in the QA baseline field denotes insufficient samples. No sustained anomaly was forced. The test does not establish that a balloon appeared. Shared pages, the update helper, dialogs, interactive menus and tray registration are outside these measurements.

The isolated dialog and menu probe checks the portable default and presence of the install controls, two submenus and five top-level actions. No production sign-in value is changed. The update fixture tests a separate image, temporary signature and rollback. For post-release testing, tests\verify-release.ps1 checks the public EXE. In a session with no other monitor, tests\live-update.ps1 uses a simulated earlier version number with a real signed download, replacement and launch.

For future releases update VERSION, both guides, file details and changelog. Build, package and sign with the original key. Publish MemoryWatchLite.exe and update-v2.txt on the stable GitHub release. Do not reuse the previous archive-based protocol.

## v0.12.0 signed updates and learned CPU alerts

Two separate isolated sessions measured private resident pages every ten seconds. The installed monitor remained running independently. Measurements exclude icon registration, interactive menus, startup and the on-demand PowerShell process.

| Duration | Switches | Valid workload intervals | Private working set | Private commit |
| --- | ---: | ---: | ---: | ---: |
| 100 s | 10 | 6 | 0–872 KiB | 1236–1320 KiB |
| 70 s | 7 | 4 | 144–876 KiB | 1224–1308 KiB |

One private working set reading was zero. This does not establish zero resource use. The second run averaged 753.5 KiB. Both runs had zero CPU time and I/O deltas at counter resolution. Sampling can miss peaks. The 2656-byte session model resets between runs. Neither session reached the eight-interval CPU warm-up. SelfTest verified a sustained anomaly, isolated bursts, high habitual load, stale samples and cooldown. No visible alert was forced.

The on-demand Windows PowerShell helper is outside the resident budget. The offline test harness including temporary key generation and two restart tests reached 104.6 MiB total working set. This includes shared pages and is not a production updater benchmark.

Run these checks sequentially, without another isolated monitor active. The update test uses a temporary signing key and simulated transport. It verifies rejection of wrong keys, altered metadata, modified archives and image mismatches. It skips equal and older releases. Real isolated Windows processes exit and restart from a replaced EXE. An injected launch failure checks restoration and restart of the original.

    .\build.ps1 -IsolatedTests
    .\test.ps1 -IsolatedTests
    .\tests\passive.ps1 -Seconds 100
    powershell.exe -NoProfile -NonInteractive -File tests\update.ps1

### Release procedure

Update VERSION, both READMEs, file details, About, release notes and measurements. Build and package with PowerShell 7. The maintainer runs .\sign-release.ps1 with the original Windows CNG key. Include update-v1.txt, the ZIP and SHA256SUMS.txt on the stable release. Run tests\verify-release.ps1 against the published assets. Keep release.pub stable. Losing access to the signing key requires a manual trust transition. The signature authenticates the manifest and its hashes to existing clients. It does not authenticate a first download to Windows.

## v0.11.0 portable assistant

**Desktop.** An isolated 100-second run sampled private working set every ten seconds. Eleven observations averaged 841.09 KiB (828–876 KiB). Private commit ranged from 1232 to 1320 KiB. CPU time and process read/write deltas were zero at counter resolution. One switch, zero eligible predictions, zero self hints. No user application was enrolled. This excludes shell registration, setup, menu rendering, startup and exit. It does not establish a speedup or a hard memory cap.

**Background fixture.** An idle executable ran alongside a manager probe. The probe used synthetic headroom and bypassed interactive selection and window checks. It read real CPU and I/O counters and verified memory priority 5, then 4 after 15 idle seconds, then 5 after ten more seconds. Elapsed time was 25.27 seconds. No physical memory pressure was generated.

**Setup fixture.** An isolated directory and a non-startup registry value verified byte-identical copying, refusal to overwrite, preference creation, conflict detection and removal. This did not exercise sign-in, the production Run key or visible dialogs.

Run in PowerShell 7 with stable x64 MSVC Rust.

    .\build.ps1 -IsolatedTests
    .\test.ps1 -IsolatedTests
    .\tests\desktop.ps1
    .\tests\passive.ps1 -Seconds 100

Before publishing, update VERSION, the purpose and instructions in both READMEs, CHANGELOG.md, benchmark evidence, the About dialog and version-resource.ps1. Run .\build.ps1 followed by .\package.ps1. Verify the GitHub description, release notes and [support link](https://buymeacoffee.com/ezerche).

## v0.10.0 self memory priority

Live can lower its own [memory priority](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/ns-processthreadsapi-memory_priority_information) from normal to below normal on a foreground event. It requires a unique next app with at least 75% of weighted votes, four outgoing votes, four valid observations of that destination, a learned drop of at least 32 MiB and available memory at or below the adaptive threshold. The weighted share is not a measured probability.

Live skips a nonstandard starting priority and avoids restoring over a detected different priority. Checks and writes are separate calls. Identical external changes cannot be distinguished. A failed restoration blocks new hints and schedules a retry. Each attempt has a two-minute cooldown. A 30-second deadline shares the message wait with pending alerts. Sleep or scheduling can delay servicing it. A contrary sample, lost context, high memory signal, menu open, pause or exit requests early restoration. Exiting ends any process-local setting.

### Validation

Run the isolated test commands below with a 120-second observation. For the optional probe, build with **.\build.ps1 -IsolatedTests -ReplayOnly** and run **dist\qa\HintReplayProbe.exe**. Exit code zero means the check passed.

The probe uses nine synthetic alternating contexts with 8000 MiB capacity and 550/750 MiB available. It checks for premature triggering, reads back a real priority change on itself, then verifies restoration through the production wait loop. Two timed runs passed in 31.59 and 31.53 seconds. SelfTest separately covers disabling, cooldown and an intervening priority change.

| Observation | Private working set | Private commit |
| --- | --- | --- |
| Quiet desktop, 120 s, 13 samples | 795.08 KiB mean, 784–832 KiB | 1172–1264 KiB |
| Replay while hint active, 25 s, 6 samples | 832 KiB throughout | 1256 KiB |

CPU time and process I/O deltas were zero at counter resolution in both sampling windows. No switches or hints occurred in the quiet run. The probe used synthetic inputs without creating system pressure. These runs cannot establish faster responses or RAM savings. Startup, exit, tray registration and interactive menus are excluded. Sampling may miss brief peaks.

## v0.9.0 adaptive confirmation

At foreground transitions, Live samples [available physical memory](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/ns-sysinfoapi-memorystatusex), [power source](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status) and [CPU times](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes). CPU load uses the busy fraction of elapsed kernel plus user time. Above 64 logical processors the counters cover the calling thread's primary processor group. No sampling timer runs inside Live.

For intervals of 1–120 seconds between distinct apps, each estimate uses the nonnegative drop in available MiB capped at 10% of capacity. After eight examples the new sample gets 1/8 weight. An estimate needs four examples. The next-app estimate takes precedence over the session estimate. App eviction removes the corresponding estimate. Background activity can affect all samples.

Only a Windows low-memory signal schedules a check. These are heuristic settings, evaluated in order.

| Condition | Confirmation delay |
| --- | --- |
| Available RAM at or below 2% of capacity | 3 s |
| At or below 5% of capacity (base clamped to 128–1024 MiB) plus the learned drop | At most 6 s |
| Otherwise on battery or CPU load at least 85% observed within 30 s | Add 2 s, capped at 15 s |
| Otherwise, or RAM reading unavailable | Existing 3–15 s episode estimate |

The check still requires low memory to persist. The 30-minute alert cooldown is unchanged. A replay with 8000 MiB total, 550 MiB available and a 9 s base yields 9 s for a 100 MiB session estimate and 6 s for a predicted context with a 200 MiB estimate. Other tests cover stale CPU load, battery, fallback, model reset and the critical threshold on a larger system.

### v0.9.0 desktop measurements

Using the isolated commands below with -Seconds 150 on an 8-logical-processor laptop, the installed monitor continued to run separately. The new model occupied 2616 bytes, up 264 bytes from v0.8. The external sampler took 16 readings.

| Metric | 150 seconds |
| --- | ---: |
| Mean private working set | 751.75 KiB |
| Sampled private working set | 548–832 KiB |
| Private commit | 1168–1260 KiB |
| CPU time delta at counter resolution | 0 ms |
| Read and write byte deltas | 0 / 0 |
| Observed app switches | 0 |

A second 60-second observation with seven samples averaged 798.86 KiB private working set (780–824 KiB) and 1172–1256 KiB private commit. CPU time and I/O deltas were again zero at counter resolution. Neither run saw eligible transitions. Learning and timing changes were exercised by the controlled replays above.

The measurement excludes tray registration, popup rendering, startup and shutdown. Shared pages are outside the private working set. Ten-second sampling can miss peaks. No memory pressure or user actions were forced. This test measures overhead during quiet use. It cannot establish a speedup, energy savings or accuracy during active switching.

## v0.8.0 Live and passive learning

### How predictions work

Live uses an out-of-context [SetWinEventHook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook) on the existing message thread for foreground changes. It resolves the executable locally and retains only a normalized stem. It ignores consecutive observations of the same app. Unresolved observations, gaps over five minutes and detected sleep over two seconds break the sequence. The sleep estimate compares elapsed time with [QueryUnbiasedInterruptTime](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryunbiasedinterrupttime).

The first-order Markov model holds up to 24 names. Replacing the least recently seen inactive app clears its row and column. Before adding to a row with 32 votes, integer division halves its weights. A prediction requires a previous app, four outgoing votes and a unique leader. The menu percentage is the leader's weighted share. It is not calibrated confidence. Following [progressive validation](https://riverml.xyz/latest/api/evaluate/progressive-val-score/), Live scores a guess before learning from the next switch. An isolated build also scores a return to the previous app on the same switches.

A deterministic A-B-C replay of 23 observations yields 12 warm-up switches, then 10/10 correct and 0/10 for the return guess. Other self-tests check a surprise miss, changing patterns, ties, gaps and eviction. Synthetic results check implementation only. Real accuracy can decline as habits change.

### Technology choices

- The Rust table needs no polling thread, Python dependency or download.
- [Windows ML](https://learn.microsoft.com/en-us/windows/ai/new-windows-ml/overview) supports ONNX inference across hardware providers. This table needs no tensor runtime. We made no runtime footprint comparison.
- [EcoQoS](https://learn.microsoft.com/en-us/windows/win32/procthread/quality-of-service) is a candidate for future background analysis if measurements show substantial CPU work. Live leaves scheduling unchanged.

### Desktop observation

Run sequentially from the source checkout in PowerShell 7.

    .\build.ps1 -IsolatedTests
    .\test.ps1 -IsolatedTests
    .\tests\passive.ps1 -Seconds 300

The isolated build suppresses tray registration, uses its own stop event and emits only aggregate model counters at exit. The sampler runs outside the monitor. Measurements exclude startup, exit and interactive menu rendering. Ten-second intervals can miss short peaks.

The first five-minute run used a development build before adding the requirement that a previous app be available for comparison after a gap. It observed 28 switches and made two predictions. One was correct. The previous-app guess scored zero. This sample is too small to establish a benefit.

| Metric | Five-minute observation |
| --- | ---: |
| Samples | 31 |
| Model storage alone | 2352 bytes |
| Mean private working set | 473 KiB |
| Sampled private working set | 164–832 KiB |
| Private commit | 1156–1248 KiB |
| CPU time delta | 0 ms at counter precision |
| Process read / write byte deltas | 0 / 0 |

The final isolated build ran a separate 90-second check. Ten samples averaged 806.4 KiB private working set (792–840 KiB), with 1160–1248 KiB private commit. CPU time and process read/write deltas were zero at counter precision. Two switches yielded no eligible forecast.

The 1–2 MiB budget concerns the monitor's private resident memory. Shared pages, private commit and external test tools are separate. Shell registration can add overhead. The installed pilot remained running separately. These results show neither guaranteed peak usage nor RAM recovered from other apps.

## v0.7.0 Live on a working Windows desktop

Run **.\live-load.ps1 -MonitorId (Get-Process Tray).Id -IncludeChrome** in PowerShell 7 with one running Tray process. The separate sampler uses process counters at 15-second intervals for five minutes. Omit -IncludeChrome to skip browser totals. No URLs, page contents or application command lines are collected. Sample output stays on the console.

### Installed Live pilot

This five-minute observation used the installed Live pilot from which v0.7.0 was developed. Other work, including compilation and a short overlapping comparison, continued. The sampler and build tools have their own overhead outside the monitored process.

| Metric | Observation |
| --- | ---: |
| Samples | 21 |
| Private working set, mean | 558 KiB |
| Private working set, range | 336–936 KiB |
| Private commit, range | 2072–2240 KiB |
| CPU time delta | 62.5 ms |
| Process read / write byte deltas | 0 / 0 |

CPU time corresponds to about 0.021% of one logical CPU over the interval. Process I/O counters cover multiple device types. They cannot establish physical SSD activity. GPU utilization and battery effects were not measured.

Chrome private working set moved from 1221068 to 661636 KiB. Process counts varied from 18 to 22. Workload changes and operating system paging were uncontrolled. Live did not command any tab discard or memory trim. No external RAM saving can be attributed to Live from this run.

### Paired monitoring overhead

To compare the scheduling change on the same desktop, v0.6.0 (7bad813) and the v0.7.0 test build ran side by side under separate stop events. Tray registration and balloon delivery were suppressed in both. Both created a message window. The previous version still sampled processes and logged every 30 seconds. The first comparison was stopped early and excluded. The figures below come from the completed 75-second run with six readings per process, 15 seconds apart after startup.

| Counter | v0.6.0 | v0.7.0 Live |
| --- | ---: | ---: |
| Mean private working set | 844 KiB | 796 KiB |
| CPU time delta | 31.25 ms | 0 ms |
| Process write byte delta | 1037 | 0 |
| Process read byte delta | 0 | 0 |

The mean difference was 48 KiB or 5.7% of the earlier monitor's footprint. A zero CPU delta means no change at timer resolution. This comparison excludes shell icon overhead and cannot predict savings under different workloads. No service, user application or tab was frozen or closed.

## Historical v0.6.0 host and tray results

### WebView2 Runtime 159.0.4402.78

Run **.\tests\webview.ps1 -Long** on Windows with the .NET Framework compiler and WebView2 SDK 1.0.4443.33 in the NuGet cache. Use -Sdk for another package directory. Both invisible WinForms hosts have a dedicated profile and a one-second test grace period. The host veto is tested before disposal. Measurements include runtime processes reported by each environment at load, excluding the host. On return the released view is rebuilt and the script verifies the array length in both views.

| Point | Control private WS KiB | Released private WS KiB | Control commit KiB | Released commit KiB |
| --- | ---: | ---: | ---: | ---: |
| Before | 97952 | 98548 | 149348 | 150032 |
| 5 s | 99640 | 0 | 153192 | 0 |
| 60 s | 21552 | 0 | 150024 | 0 |
| 300 s | 17248 | 0 | 152396 | 0 |
| Return | 18280 | 95964 | 152652 | 148360 |

All five original treated runtime processes exited. At 300 seconds the adjusted drop was **17844 KiB private WS** and **153080 KiB private commit**. The recreated control again used memory. Runtime processes shared with other views may stay alive. This test cannot establish permanent savings after reactivation.

### Tray overhead

In launch order default, tray, tray, default, private working sets were 448, 1092, 1060 and 412 KiB. Tray averaged 646 KiB more. Private commit was 688, 1564, 1520 and 640 KiB. Startup and StopWatch shutdown passed twice for each mode. SelfTest covers alert thresholds, recovery and throttling. Visual placement, click behavior and OS notification delivery were not manually verified. Windows may suppress [notification area alerts](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ns-shellapi-notifyicondataw).

## v0.5.0 process table and persistence tests

Run **.\build.ps1 -WithProbe**, **.\test.ps1** and **.\pool-benchmark.ps1** from the project directory with no public monitor running. The paired pool test takes about five minutes. The older **benchmark.ps1** tests a separate helper-trimming mechanism.

Both pool probes populate the same 256 records. At one second they remove seven of every eight entries. One keeps the full table committed. The other uses the production compaction code to pack 32 live records and decommit unused pages. Both validate and update the survivors at each observation. At 301 seconds they request capacity for all 256 again. The probes measure their own private working set and private commit. No external process is trimmed. This isolates the [Windows reserve and commit pattern](https://learn.microsoft.com/en-us/windows/win32/memory/reserving-and-committing-memory) and [MEM_DECOMMIT](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualfree).

### Five-minute pool measurements

| Seconds | Full pool KiB | Compact pool KiB | Full private WS KiB | Compact private WS KiB | Full commit KiB | Compact commit KiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 64 | 64 | 460 | 460 | 688 | 680 |
| 1 | 64 | 8 | 464 | 404 | 688 | 624 |
| 60 | 64 | 8 | 452 | 392 | 664 | 596 |
| 300 | 64 | 8 | 256 | 200 | 692 | 628 |
| 301 | 64 | 64 | 264 | 268 | 692 | 684 |

The five-minute private working set difference was 56 KiB. The commit gap grew from 8 to 64 KiB, also a 56 KiB adjusted decrease. The unused pages stayed decommitted until full capacity was requested again. At that point the commit gap returned to its baseline. This is one synthetic paired run using the actual pool code before state persistence was integrated. It measures the monitor's own storage. It cannot establish permanent savings for browsers or other applications.

### Startup comparison

The public binaries were launched in separate directories in order v0.4, v0.5, v0.5, v0.4 per mode. These are single readings about 2.2 seconds after each start. No trim or priority change was recorded.

| Mode | Version | Private working set KiB | Private commit KiB |
| --- | --- | --- | --- |
| Read-only | 0.4 | 488, 444 | 724, 676 |
| Read-only | 0.5 | 440, 404 | 680, 640 |
| Reclaim | 0.4 | 504, 468 | 724, 688 |
| Reclaim | 0.5 | 456, 416 | 680, 628 |

Mean private working set fell by 44 KiB in read-only mode and 50 KiB in Reclaim. The sample is too small to predict savings on another machine.

### Restart coverage

Isolated processes write and replace two synthetic profiles, then read them in a new process and in Reclaim. Tests include a corrupted file, elapsed cooldown after simulated uptime reset, stale records and invalid names. These checks restart processes only. The test machine was never rebooted.

## What the helper benchmark tests

On an x64 Windows machine with the Rust MSVC toolchain, run the following from the project root in PowerShell.

```powershell
.\build.ps1 -WithProbe
.\test.ps1
.\benchmark.ps1
```

Close the public monitor before the smoke tests. The benchmark starts four disposable processes in two pairs (4 MiB and 16 MiB). Each allocates the specified amount and touches every 4 KiB page with a unique tag. In each pair one acts as a control. The other calls the same working set trimming routine as Reclaim.exe on itself. This deliberately bypasses the production helper eligibility and idle thresholds. Neither probe operates on other applications. The probes sample every 30 seconds for five minutes. Both 16 MiB processes read every tag at 120 seconds. The 4 MiB pair stays idle. All four re-read every tag after the five-minute measurement. Each treated process feeds its own readings through the production feedback code and requires one early check and one complete training observation. If less than 512 MiB of physical RAM is available at startup a probe skips the test. The probes are excluded from the portable ZIP.

The next score assumes a fresh eligible helper with a stable footprint equal to the initial size. SelfTest exercises the production ranking function separately with simulated eligible helpers. The metric is the fall in private resident KiB in the treatment process minus the same fall in the control. It is neither free system RAM nor a reduction in committed bytes. The benchmark does not measure reload latency, performance in a real browser, or long-term battery impact.

## v0.4.0 validation

Each number below is a control-adjusted decrease in private resident KiB. The final column is measured immediately after both arms read every page again. A negative result means the treatment shrank less than the control.

| Run | MiB | Immediate | 60 s | 120 s | 300 s | After re-read |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Pilot | 4 | 4444 | 4384 | 4384 | 4288 | 192 |
| Pilot | 16 | 16736 | 16672 | 288 | 196 | 196 |
| Feedback | 4 | 4444 | 4388 | 4388 | 2824 | 104 |
| Feedback | 16 | 16732 | 16672 | -4260 | 180 | 180 |

Both feedback checks completed and all page tags survived. For the small process, 4276 KiB of 4492 KiB stayed absent across the observed samples. Its control also shrank by 1452 KiB at five minutes. For the larger process, only 180 KiB of 16780 KiB stayed absent. At 120 seconds the larger control shrank by 4560 KiB while the treated process shrank by just 300 KiB, causing a negative adjusted result.

For fresh candidates with the same stable footprints, the learned scores were 4271 KiB for the smaller profile and 1678 KiB for the larger one. This reverses the largest-first ordering. The score uses raw observations since there is no untreated twin in production. Both arms were measured separately. This comparison does not establish an end-to-end improvement over v0.3 in everyday use. Neither workload demonstrated permanent savings after reuse.

The pilot measured at the listed times without training. The second run sampled every 30 seconds using the feedback code. A reporting-only change added the candidate name to the monitor after that run began. The runs overlapped for part of the observation interval and share the same machine. They should not be treated as independent replications. No data from users' applications was used as training input.

### Startup cost

Two short launch samples per mode and version, ordered v0.3, v0.4, v0.4, v0.3, taken about 2.2 seconds after startup. All action counters stayed at zero. Working set includes shared pages. Private commit is a separate measurement.

| Mode | Version | Working set KiB | Private commit KiB |
| --- | --- | --- | --- |
| Reclaim | 0.3 | 4064, 3648 | 700, 652 |
| Reclaim | 0.4 | 4080, 3672 | 728, 672 |
| Read-only | 0.3 | 4040, 3624 | 708, 660 |
| Read-only | 0.4 | 4064, 3652 | 728, 676 |

Reclaim's mean startup working set increased by 20 KiB and private commit by 24 KiB in this sample. These figures can vary between launches.

## v0.3.0 validation

| Run | Size MiB | Control before / 60s KiB | Trim before / immediate / 60s KiB | Adjusted drop at 60s KiB | Adjusted drop on reuse KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 4 | 4496 / 1312 | 4496 / 48 / 88 | 1224 | 156 |
| 1 | 16 | 16780 / 9084 | 16788 / 52 / 88 | 9004 | 164 |
| 2 | 4 | 4496 / 28 | 4496 / 48 / 24 | 4 | 4 |
| 2 | 16 | 16784 / 60 | 16784 / 52 / 24 | 36 | 36 |

Run 1 used the new probes before integrating the launcher report. Run 2 used the release source. All tags survived. Both controls shrank substantially in run 2.

These tests isolate target size. SelfTest checks ranking separately. Choosing the largest eligible helper can increase the immediate drop when a smaller helper appears first. Long-term gains depend on Windows memory pressure and page reuse. See [Windows working sets](https://learn.microsoft.com/en-us/windows/win32/memory/working-set) and [host-controlled WebView2 options](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance).

## v0.2.0 validation

| Run and arm | Before KiB | Immediate KiB | After 60 s KiB | After re-read KiB |
| --- | ---: | ---: | ---: | ---: |
| 1 control | 16784 | 16784 | 16772 | 16772 |
| 1 trim | 16784 | 52 | 100 | 16484 |
| 2 control | 16784 | 16784 | 16772 | 16772 |
| 2 trim | 16784 | 52 | 104 | 16488 |

The adjusted 60-second differences were 16672 and 16668 KiB. After the data was read again they were 288 and 284 KiB. Both runs verified all tags. Most of the observed reduction disappeared on reuse. The production helpers may be much smaller or never qualify.

In an earlier pilot, repeated page contents coincided with the control shrinking from 16780 to 544 KiB after one minute. The adjusted difference was just 468 KiB. That observation motivated distinct tags across pages and processes. The pilot does not establish why the OS reclaimed the control pages.

## Leak heuristics

SelfTest.exe replays synthetic private commit traces through the same per-process analysis code used by the monitor. A rising floor should trigger after six completed five-minute windows. A single spike, repeated rises followed by collection, and a gap in observation should not. A return below the last floor should clear an alert. These are simulated timestamps. The tests cannot establish the cause of a real process's growth.
