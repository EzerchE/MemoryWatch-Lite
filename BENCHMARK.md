# Measuring working set changes

## What the benchmark tests

On an x64 Windows machine with the Rust MSVC toolchain, run the following from the project root in PowerShell.

```powershell
.\build.ps1 -WithProbe
.\test.ps1
.\benchmark.ps1
```

Close the public monitor before the smoke tests. The benchmark starts four disposable processes in two pairs (4 MiB and 16 MiB). Each allocates the specified amount and touches every 4 KiB page with a unique tag. In each pair one acts as a control. The other calls the same working set trimming routine as Reclaim.exe on itself. This deliberately bypasses the production helper eligibility and idle thresholds. Neither probe operates on other applications. The probes wait 60 seconds and then read back every tag. If less than 512 MiB of physical RAM is available at startup a probe skips the test. The probes are excluded from the portable ZIP.

The metric is the fall in private resident KiB in the treatment process minus the same fall in the control. It is neither free system RAM nor a reduction in committed bytes. The benchmark does not measure reload latency, performance in a real browser, or long-term battery impact.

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
