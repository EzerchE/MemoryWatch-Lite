# Changelog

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
