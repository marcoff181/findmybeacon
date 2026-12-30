# Recorded data

## `ble-rssi-1m.csv` — beacon at 1 m (issue #4)

- **When:** 2026-12-30, about 22:20 (UTC+1).
- **Where:** indoors, room of about 30 m².
- **Phone:** Samsung Galaxy S23 FE, Android 16.
- **Setup:** 1 m between phone and board, both still.
- **nRF Connect:** legacy advertising, non-connectable, interval 100 ms, TX power 1 dBm, Manufacturer Data `0xFFFF` + `0x484246`.
- **Collection:** firmware at commit `c2baa70` on the ESP32-C3, `just run` recorded with `script`, CSV extracted as described in the [main README](../../README.md#ble-scan-test). The advertiser was turned off at the end and the lines stopped.
- **Columns:** `t_ms` is milliseconds since boot, `rssi` is in dBm.

| Statistic | Value |
|---|---|
| Samples | 558 |
| Duration | 78.2 s |
| Samples per second | 7.1 |
| RSSI mean | -70.4 dBm |
| RSSI min / max | -81 / -63 dBm |
| Advertising interval set on the phone | 100 ms |
| Measured time between samples | about 140 ms (mean; median 137 ms) |
