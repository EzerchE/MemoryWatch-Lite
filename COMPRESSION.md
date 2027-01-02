# Memory compression in MemoryWatch Lite v0.60

## Confidence and paired decisions

The Rust monitor uses an integer Wilson score lower bound with z=2 on historical warning precision. It reports no estimate without scored warnings. The same calculation runs independently on the last eight resolved disagreements between the early warning and a one-sample delay. Eight favorable results give a lower bound of 66% rounded down. A delay requires eight observations and a bound of at least 65%, so even seven favorable results out of eight cannot authorize a delay.

The original decision remains active until the alternative qualifies. Both are evaluated against the same stream for 60 seconds. Repeated warning conditions before the deadline, a matched onset or the 85 °C guard count against delaying. A clear window without these signals favors delay. Interrupted observations are excluded. A later unfavorable comparison automatically withdraws eligibility. Decisions can influence subsequent temperatures and successive samples can be correlated. The score is a conservative screening heuristic, not proof of causality, an independent trial or an instantaneous probability.

MW59 adds an eight-bit result mask and sample count to each MW57 thermal record. Only resolved results persist. Older records retain their original aggregates and begin without comparison evidence. No additional timer or worker is used. Heat protection skips optional discovery while keeping the normal monitoring and restoration paths.

## Frequency and load

The energy loop requests Processor Information(_Total) counters 33 and 34, the raw ActualFrequency numerator and base, using the same Windows performance API as the thermal counters. The identifiers were checked on the test machine via [counter registration](https://learn.microsoft.com/en-us/windows/win32/api/perflib/nf-perflib-perfquerycountersetregistrationinfo) and raw counter measurements. Two snapshots 15–45 seconds apart give an estimated CPU-wide average in MHz. The base may wrap. A zero or implausible denominator, regressing numerator, invalid record or value outside 100–15,000 MHz prevents filtering. Query failure backs off for five minutes. No per-core scan, background worker or persistent frequency trace.

The existing predictor must first issue a candidate. A candidate comparison requires a previous false alarm on this zone and power source, three matched clear readings, no open forecast and no recent deferral. CPU load must have fallen by at least 12 percentage points to below 65% and the clock by at least 10%. The zone must be below 80 °C and more than 1 °C below the forecast threshold. Unknown frequency or ambiguous reasons disable deferral.

A candidate can be held for one sample. A second deferral is blocked for 60 seconds of continuous evidence. If a matched onset is missed during that interval, the profile loses deferral eligibility for the rest of its session residency. Misses still adjust the learned threshold. Session flags are discarded when the profile is evicted or the monitor restarts. Frequency can change for reasons unrelated to heat. These signals cannot guarantee fewer false alarms without lost lead time.

## Heat prediction

The monitor adds the optional [Windows throttle reason](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/examples--requirements-and-diagnostics) to the existing thermal query. It combines reason bits across zones. Bit 0 means thermal limitation and bit 1 means electrical current limitation. An unavailable reason stays unknown. A reported heat limit on any zone activates the existing heat guard.

Learning matches the hottest zone to the reason counter using a short hash of its instance label. The temperature counter type is part of the profile key. A heat limit in a different zone activates protection but cannot train this zone. A clear sample followed by a thermal-only limit counts once per onset. Mean onset temperatures from 50 to 120 °C use a running average with at most seven prior samples of weight. After three observations the base becomes the lesser of the mean and 85 °C.

The forecast needs three consecutive readings of the same zone on the same power source, 15–45 seconds apart. Both slopes must reach 2 °C/min, CPU load must reach 35%, and the latest temperature must be within 10 °C below the forecast threshold or above it but below 85 °C. The slower slope must project to the threshold within 60 seconds. Any reported limit suppresses a new forecast.

An eligible warning opens one 60-second observation window after three clean readings. A matched onset in time is a hit. A window ending clear is a false alarm. A matched onset after three clear readings without an open forecast is a miss. Electrical limits, missing labels, power or zone switches, timing gaps and onsets first observed across the deadline invalidate scoring. Events between polls may escape detection. A prevented event and a false alarm cannot be distinguished. Precision is hits divided by hits plus false alarms. Counts halve at 32,768 to retain recent evidence.

Each miss shifts the forecast threshold down 1 °C and each false alarm shifts it up 1 °C. The cumulative offset stays within ±4 °C and the threshold within 65–85 °C. Each positive degree of offset also shortens extrapolation by five seconds. The scoring window stays at 60 seconds. This never raises the existing 85 °C heat guard.

The MW57 history format adds four 18-byte records to the previous MW52 data. Each power source keeps two slots, replacing the oldest day of evidence when full. The record holds a zone key, day, mean, event count, offset and three outcome counts. Profiles expire after 30 days without evidence and are ignored on a memory-capacity mismatch. No zone names, pending alerts, raw time series or extra files are stored.

The optional [HWiNFO SM2](https://www.hwinfo.com/forum/threads/shared-memory-interface-v2.1032/) reader opens the local shared mapping read-only, checks the version, polling timestamp and record bounds, and closes its views after the sample. It accepts versions 1 and 2 with declared strides, up to 512 sensors, 4096 readings and 4 MiB mapped. It rejects timestamps older than 30 seconds at read time. A changed header discards the scan. Individual readings can still change during scanning. Recognized Celsius and Fahrenheit readings are displayed in Celsius. No remote sources, additional timers or driver installation. The existing energy loop retries absent data after at least 60 seconds and checks a live source at most once per 15 seconds. The older daily CSV reader remains optional.

## Devices without Windows zones

A fresh component reading can populate the main panel without training the heat predictor. [Core Temp shared memory](https://www.alcpu.com/CoreTemp/developers.html) is read via a temporary read-only view of the local CoreTempMappingObjectEx prefix. The reader checks counts and units, converts Fahrenheit and ignores delta mode. No producer timestamp is available. A stalled publisher may leave stale values. The system volume reader also tries the NVMe adapter query when the device query fails. No vendor tools are installed.

The HWiNFO reader uses case-insensitive sensor tokens and additional temperature labels, informed by the detection approach in [win-hw-sensors](https://github.com/latence-labs/win-hw-sensors/blob/2b467e85f43b74d5aef73ed6355e1cf2a83a54d2/src/hwinfo_shm.rs). It keeps original labels and avoids user renames. [NVEnc's GPU-Z layout](https://github.com/rigaya/NVEnc/blob/08254babea7a9882cb369a67a8f4abc7b9b3ceb2/NVEncCore/gpuz_info.h) and [the v1 header](https://github.com/JohnnyUT/GpuzShMem/blob/master/GpuzShMem/GpuzShMem.h) were references for an independent Rust reader. No third-party binaries or source files are bundled. The GPU-Z reader skips busy, stale, changing or unrecognized v1 records and only accepts GPU-labeled temperatures with known units. Local shared memory can be supplied by other processes. None of these optional readings authorize an intervention.

## Component readings

The Rust tray reuses the energy loop. Labeled firmware zones ride the existing Windows counter query. GPU and system SSD checks use independent 60-second minimum intervals, backing off to five minutes on failure. A power event can reset the cache. The heat cycle meter includes the zone and CPU frequency queries.

- [WDDM adapter performance data](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/ns-d3dkmthk-_d3dkmt_adapter_perfdata) gives tenths of a degree. Missing exports, unsupported adapters and zero temperatures yield no reading.
- [Windows NVMe queries](https://learn.microsoft.com/en-us/windows/win32/fileio/working-with-nvme-devices) expose the SMART composite temperature in kelvin. The alternative [temperature descriptor](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-storage_temperature_data_descriptor) is queried for NVMe or devices reporting no seek penalty. A virtual volume or storage controller can hide the underlying hardware or its type.
- The optional importer follows [LibreHardwareMonitor v0.9.6 Logger.cs](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/blob/v0.9.6/LibreHardwareMonitor/Utilities/Logger.cs). No linked runtime, network listener or driver. At most 32 KiB are read per check from the daily file. Both the local timestamp on the last complete row and the file modification time must be within one minute at read time. A partial final row skips the sample. Only recognized temperature identifiers contribute. The external file can contain other metrics. No rows or paths are saved by MemoryWatch Lite.
- Values outside 1–130 °C are ignored for direct and log sources. Peaks can represent different sensors across samples. A super I/O input can be mislabeled by firmware. No external temperature drives automatic priorities or fan control.

## CPU feedback and Windows events

[QueryThreadCycleTime](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-querythreadcycletime) measures the calling thread before and after selected work. The displayed cost is thousands of cycles per measured call, rounded up and smoothed with one-quarter weight. Cycles vary with hardware and clock speed. They exclude other threads and are never converted to elapsed time or CPU percent. Missing or regressing counters and deltas above two billion cycles reset the quiet streak.

The monitor requires two consecutive low-yield samples at a smoothed cost of at least 500,000 cycles, or four at 100,000 cycles. These are scheduling heuristics. A new signal resets the streak.

- Context includes dependency analysis. A stable, low-risk pass with a known paging estimate and no new dependency veto can count toward replacing one full pass after three fast replies instead of five. The current lightweight CPU and memory guard still has to pass.
- Discovery measures completed scans. If two costly scans have no matches or tracked processes and no risk signal, the wait can go directly to 120 seconds. Foreground and pressure events still cancel the extended wait.
- Service cost covers the final synchronous sampling pass. Stable host counts, valid measurements and less than 750 ms aggregate service CPU without memory pressure can move routine reports to 30 minutes. The paired measurement and manual reports keep their timing.
- Valid temperature readings always count as useful. Only repeated costly misses may extend the missing-source retry interval.

The hidden tray window receives [power status changes](https://learn.microsoft.com/en-us/windows/win32/power/pbt-apmpowerstatuschange) and [automatic resume](https://learn.microsoft.com/en-us/windows/win32/power/pbt-apmresumeautomatic). The existing message loop coalesces bursts within two seconds, brings routine polling forward, retries sensor discovery on the next eligible energy check and requests restoration of temporary hints. No new subscription or worker is required. Periodic sampling remains necessary because the availability of [ACPI thermal zones](https://learn.microsoft.com/en-us/windows-hardware/drivers/bringup/acpi-defined-devices) depends on OEM implementation. The counter provider may expose neither temperature source.

The monitor reads all instances of Thermal Zone Information counter 3 or counter 0 and reports the highest plausible zone in the selected source. It uses a 2 KiB buffer and permits one temporary allocation up to 16 KiB if [PerfQueryCounterData](https://learn.microsoft.com/en-us/windows/win32/api/perflib/nf-perflib-perfquerycounterdata) requests more space. It does not claim CPU package, GPU or SSD temperature.

## Cost-aware monitoring

A bounded streak tracks routine replies up to 16 ms. Three qualifying checks permit a four-second interval. Five permit replacing one full context pass with a system snapshot when the previous pass was 4.0–4.4 seconds ago. The snapshot must show less than 70% CPU, at most 96 MiB change in free memory and 128 MiB change in commit headroom, with both above reserve. The monitor requires a valid previous trend, two disk samples, recent throughput below 8 MiB/s and no protected workload. The next pass cannot skip again at the same age. The existing nine-second validity gate still rejects delayed samples.

Pressure, pending interventions, recent stalls, expensive paging and suspicious measurements prevent longer waits. Low-memory notifications, service work and rollback deadlines retain their own scheduling. Activity within one window may take up to the idle interval to notice. Foreground and pressure events shorten the routine wait. The frequency policy uses no additional persistent data.

## Comparing memory priority on return

The Rust monitor uses existing eligible windows. It first needs a completed, verified memory reduction from priority 5 to 4, a valid short-window result and successful restoration. It then measures the first validated window reply on return. A later eligible window for the same built-in app or installation token on the same power source can keep priority 5 throughout the ten-second observation. It runs the same quiet checks without a priority write. This comparison never relaxes the original eligibility, safety, profile or trial gates.

Only one return is pending at a time. A new intervention, context break or identity mismatch can discard a pending observation. The monitor checks the window, process ID and creation time for each return. It rejects stalls, replies outside the five-second probe window, unknown paging context, changed power at return, missing counters and counter deltas outside the stored range. The two observations must match on paging cost class at window end. Starting private working set and seconds from window end to foreground must each agree within 25% of the smaller value. Available RAM at window end must agree within 128 MiB and probe timing within one second.

A kept-priority reply must improve by at least 16 ms with at most 256 KiB of added process reads and 64 additional page faults since window end. A reply slower by at least 16 ms is adverse. Other matched outcomes are neutral. Reads include cached and non-disk I/O. Faults include soft faults. Neither counter directly measures physical SSD reads. The window reply is a responsiveness proxy. Fixed ordering, application activity and varying cache state limit causal conclusions.

Four 41-byte MW52 records hold a key, power source, minute stamp, reduced-priority sample, kept reply, outcome and win streak. A completed mismatch drops its reference. A match consumes the reference and cannot be scored twice. A win defers further memory reductions for one day, then seven days on successive wins. Neutral and adverse results clear the streak. Rows expire after fourteen days. Active protection is excluded from capacity eviction. Pending process and window identities never enter history. MW51 and older compatible checkpoints migrate without comparison evidence.

## Durable baselines and return protection

The MW51 checkpoint extends MW45 by 12 bytes of disk averages and weight plus 24 eight-byte return rows. Each row follows an existing hashed app slot and stores mean absence in whole seconds, reply latency, visit and probe weights, timing error and a two-bit reuse score. Eviction clears the row. No file list, page addresses, process IDs, active delay or pending return is restored. Checkpoint age, not time since each individual observation, controls decay. A matching RAM bucket is a compatibility check and cannot detect a drive replacement.

A validated return within five seconds earns one point (maximum three) when a stall or reply of at least 48 ms coincides with a paging estimate no older than five seconds, with at least four weighted observations, at least 20 ms/s and twice the updated baseline. A fast return subtracts one. This association cannot establish which application generated the I/O. Two points, two visits, two probes and a current departure are required. Within 180 seconds either side of the expected return, up to 30 minutes away, this rule vetoes or ends a memory priority trial. Other protections remain independent. The model protects the app working set as a whole. Windows chooses individual pages.

Old checkpoints retain their existing fields. A seven-day save gap halves weights and scores. A gap of 14 days drops these additional summaries. Session-only state includes raw counters, hot streaks and foreground context. Normal history clearing applies.

## Read latency and paging cost

The monitor reuses [DISK_PERFORMANCE](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-disk_performance) from the Windows volume. It divides the change in cumulative read time by completed reads to estimate microseconds per read. The measure includes the storage stack and works with SSDs and hard drives. There is no synthetic I/O, extra polling timer or external runtime.

The optional x64 [native performance counters](https://processhacker.sourceforge.io/doc/struct___s_y_s_t_e_m___p_e_r_f_o_r_m_a_n_c_e___i_n_f_o_r_m_a_t_i_o_n.html) provide system-wide page input and page read operation counts. This internal Windows layout may change. Missing data, rejected lengths, counter regressions, intervals outside 4–9 seconds and fewer than four reads break the streak. The last decision expires after 12 seconds. Existing compression and responsiveness checks continue independently.

Estimated cost in ms/s equals average volume read time in microseconds multiplied by page read operations and divided by interval milliseconds. This approximates aggregate service demand. Concurrent reads can overlap. Mapped files contribute, paging may occur on another volume and average reads may differ from fault reads. The result cannot establish user-visible stall time or attribute costs to one process.

After four valid intervals, each new sample is compared against two learned averages before updating them with weight 1/8 and bounded outlier contributions. A high interval requires at least four page reads per second and 20 ms/s estimated demand, plus either double the usual latency with a 1 ms floor or triple the usual demand with a 60 ms/s floor. Two consecutive high intervals add 10 seconds plus one second per 4 ms/s, capped at 60 seconds, to the RAM idle threshold only. This guard never grants permission to intervene. Only fresh intervals can contribute to a high streak after restart.

## Dynamic intervention timing

The original app-specific idle threshold and negative feedback cooldowns still apply. A foreground reply updates a smoothed latency using one-quarter weight after the first sample. The sample expires after 15 seconds. Each two milliseconds above 24 ms adds one second of required inactivity, capped at 60 seconds. A confirmed stall triggers the full latency delay and a 30-second exploration pause. Windows compression load above 5% of one logical CPU adds two seconds per additional percentage point for memory trials, capped at 60 seconds. A missing reading adds no numerical delay. Other risk checks remain independent.

The decision is evaluated against time already spent away. It does not start a new timer or sleep the target process. A changed condition can end a trial early. The underlying temporary priority adjustment stays limited to ten seconds. These parameters are heuristics, not a measured optimum.

The process scanner keeps one 384-entry array. New results replace matched rows in place after comparing PID and creation time. Unmatched rows move into spare capacity. If both sets exceed capacity, an older comparison can be lost. It cannot be attributed to a different identity. The table reduction is 12 KiB on Windows x64. Snapshot padding starts at 4 KiB, temporarily expands to 16 KiB after an undersized query, then shrinks on success.

## Virtual memory and SSD projects

[System commit](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-performance_information) is checked on existing energy samples. New learning trials are held at 95% or higher for as long as readings remain fresh. [Page file usage](https://learn.microsoft.com/en-us/windows/desktop/api/Psapi/ns-psapi-enum_page_file_information) is summed only when requesting diagnostics or a test report. File names are ignored.

Windows can grow a [system-managed page file](https://learn.microsoft.com/en-us/troubleshoot/windows-client/performance/how-to-determine-the-appropriate-page-file-size-for-64-bit-versions-of-windows) as demand rises, subject to disk capacity and other limits. [Configuration changes](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-pagefilesetting) may take effect at startup. Fixed sizing, forced working set purges and disk writes intended to induce paging are outside the monitor’s scope.

| Project | Relevance |
|---|---|
| [Microsoft mimalloc](https://github.com/microsoft/mimalloc) | Releases unused allocator pages. MemoryWatch uses fixed arrays and a temporary native allocation. It does not replace another program’s allocator. |
| [DirectStorage](https://github.com/microsoft/DirectStorage) | An application can optimize asset reads from NVMe storage and [benchmark GPU decompression](https://github.com/microsoft/DirectStorage/blob/main/Samples/GpuDecompressionBenchmark/README.md). This cannot transparently replace the Windows page file. |
| [System Informer](https://github.com/winsiderss/systeminformer) | Useful for investigating per-process resource pressure independently. No extra driver or monitor is bundled. |
| [Windows Rust bindings](https://github.com/microsoft/windows-rs) | A reference for native integration. This release continues to use small Rust FFI declarations. |

No additional project dependencies or services are installed.

## Windows counter and prediction accuracy

The x64 Rust monitor dynamically resolves [NtQuerySystemInformation](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation) and requests SystemProcessInformation. It walks bounded entries looking for the exact Memory Compression name in session zero. CPU is the change in kernel plus user time divided by elapsed time for a matching PID and creation time. One logical CPU at full utilization is 100%. A missing pair is unknown. This is process activity, not a count of compressed pages or an attribution to a particular app.

The native layout is version-sensitive. Invalid lengths, ambiguous matches, failed queries and incompatible records are rejected. The previous direct CPU reading is the fallback. A temporary allocation is capped at 768 KiB. The monitor checks that its measured private working set plus the rounded request fits within 1,984 KiB before allocating. Other pages can still become resident during a call. This is a budget check, not a hard limit. No snapshot is written to disk. The buffer is released before other diagnostic scans. Sampling targets 30 seconds normally and 15 seconds during opening or memory pressure, subject to existing wakeups.

Each application has an eight-bit rolling hit history. After four results a hit rate below 50% suppresses the prediction for planning. A miss in that state decays the transition row by half before the new transition is added. The candidate remains protected and is scored silently to permit recovery. Accuracy windows reset on model eviction or restart. The normal transition history retains its existing persistence rules.

For a return with at least two prior visits, the prediction error is calculated before learning the new interval. Absolute error in seconds is capped at 120 and blended with a one-quarter weight. This widens existing protective margins without allowing a longer margin than 120 seconds.

## Predictive memory guards

A memory priority trial still requires actual low headroom. The return model can only veto an eligible trial or request restoration. It does not modify Windows compression, read other applications’ data or prefetch pages.

| Observation | How it changes the decision |
|---|---|
| App return interval | Record time away up to 30 minutes at approximately one-second resolution. Blend up to four samples per app. With at least two, keep a 35-second margin on either side of the predicted return. |
| Foreground reply | Consume only the first matching window and PID probe within five seconds of a return. A confirmed stall is scored as 180 ms. A mean of at least 48 ms across two or more samples widens the margin to 120 seconds. |
| RAM demand | An expected dip of at least 32 MiB from the existing next-app model widens the margin to at least 60 seconds. A slow-return app is protected while that forecast or elevated compression cost holds. |
| Local packed model | Time one decode, count update and encode with the performance counter. This is elapsed time including overhead, not Windows CPU. Skip samples over 5 ms. Two consecutive accepted updates of at least 50 microseconds mark the next 60 seconds as costly. Show a smoothed mean in nanoseconds. |
| Windows compression | Use CPU time deltas for a readable Memory Compression process with matching PID and creation time over 15–45 seconds. A sample at or above 10% of one logical CPU sets a 30-second guard at refresh. Ignore inaccessible data. The process total does not isolate compression from decompression. |
| Combined risk | Elevated cost widens the margin to 120 seconds. Elevated cost together with predicted RAM demand defers memory hints across candidates. CPU scheduling decisions retain the previous rules. |

These are conservative engineering thresholds. The short desktop test does not establish their optimality. The timing estimates are keyed by the existing app model, not individual documents or windows. All new timing data expires when learning is cleared or the process exits.

## What actually shrank

The prediction model maintains 24 rows of 24 transition counters. On a normal update a row whose total has reached 32 is halved before incrementing one entry. Import rejects totals above 32. Eviction only removes counts. These invariants allow an exact representation using one bit per observed transition and one separator per counter. A row needs at most 32 + 24 = 56 bits. Zero padding is deterministic.

The Rust implementation stores 24 × 7 = 168 bytes instead of 576 bytes. It decodes only the row being accessed into a temporary 24-byte array. Prediction, decay and eviction use the original counter values. The existing on-disk format remains readable. No codec library, heap dictionary, timer or accelerator is required. The new encoding is always used because its maximum size is fixed and smaller than the raw row. Waiting for memory pressure would require retaining space for both layouts.

The coding tests cover all ordered pairs of counter positions for each split of a budget of 32 plus distributed rows of every total from zero to 32. Prediction, eviction and persistence have separate integration tests. This saves 408 bytes inside one structure. Page allocation, code size and Windows working-set decisions prevent translating that figure into a guaranteed reduction in physical RAM. See [measurements](BENCHMARK.md).

## Techniques reviewed

| Technique | Trade-off and decision |
|---|---|
| Windows memory manager and memory priority | [Windows manages physical memory](https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/windows-kernel-mode-memory-manager). [ProcessMemoryPriority](https://learn.microsoft.com/en-us/windows/desktop/api/processthreadsapi/nf-processthreadsapi-setprocessinformation) influences which pages Windows may trim. It does not select the store codec or force a particular compression ratio. The monitor keeps reversible priority hints and leaves global settings unchanged. |
| Page combining and disposable caches | [MMAgent](https://learn.microsoft.com/en-us/powershell/module/mmagent/enable-mmagent?view=windowsserver2025-ps) describes sharing identical pages. [OfferVirtualMemory](https://learn.microsoft.com/en-us/windows/desktop/api/memoryapi/nf-memoryapi-offervirtualmemory) allows data to be discarded. Only the owner can decide which data it can rebuild. Neither is a safe general-purpose compressor for another program’s live data. |
| XPRESS, XPRESS Huffman, MSZIP, LZMS | The [Windows Compression API](https://learn.microsoft.com/en-us/windows/desktop/cmpapi/using-the-compression-api) works on supplied buffers. Higher ratios can require more memory and computation. A general codec has no guaranteed win on a 24-byte row. |
| LZ4 and Zstandard | [LZ4](https://github.com/lz4/lz4) favors speed. [Zstandard](https://github.com/meta/zstd) supports multiple levels and trained dictionaries. Consider these for future large, owned cold blocks only after accounting for workspace, headers, decode latency and the uncompressed fallback. |
| Compressed swap and staged recompression | Linux [zswap](https://docs.kernel.org/admin-guide/mm/zswap.html) trades CPU for swap I/O. [zram](https://docs.kernel.org/admin-guide/blockdev/zram.html) can recompress idle or poorly compressed pages. Both rely on kernel integration. No Windows driver ships here. |
| Experimental hot and cold page policies | [Ariadne](https://arxiv.org/abs/2502.12826) studies different treatment by access frequency and compression unit size on mobile systems. [Zswap Boost](https://inno-open.oss-accelerate.aliyuncs.com/open/paper/atc26-zswap-boost.pdf) studies Linux compressed swap overhead. The transferable idea is to bound work on the return path. Their results cannot be extrapolated to a Windows notebook. |
| Upscaling and frame generation | [Frame generation and super resolution](https://developer.nvidia.com/blog/now-available-nvidia-dlss-3-for-unreal-engine-5/) reconstruct visual output. A predicted byte is unsafe for application state. Prediction can decide when to prepare a block, but decoding must be bit-exact. This release never reconstructs process memory from a model. |

## When stronger compression would be useful

For a future app-owned cache, compare fixed-size chunks under similar pressure with and without a second compression pass. Include codec workspace, CPU time, faults, energy, and high-percentile time to resume the foreground application. Keep the original if round-trip validation fails or the compressed representation is larger. Skip recompression during active use, thermal stress or low battery. None of these prospective system-level savings is claimed for this release.
