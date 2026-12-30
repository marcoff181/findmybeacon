# Technical decisions

Log of technical decisions (stack choice, protocol format, power supply,
thresholds), newest first. Each entry records the date, the decision, the
alternatives considered and the reason, so anyone can explain it at the oral
exam.

## Entry format

```
### YYYY-MM-DD — Title
- **Decision:** what we chose.
- **Alternatives:** what we considered and discarded.
- **Reason:** why.
```

---

### 2026-12-30 — Beacon filtered by Manufacturer Data (issue #4)
- **Decision:** recognise our beacon by the test company ID `0xFFFF` followed by
  the magic bytes `48 42 46` in the Manufacturer Data, never by MAC address.
- **Alternatives:** MAC address; device name; service UUID, a valid alternative
  that we did not use.
- **Reason:** phones often change their MAC address. The name can end up in the
  scan response, which a passive scan does not receive. Company ID and magic
  bytes are in the advertising packet and are enough to tell our beacon apart.

---

### 2026-12-29 — BLE stack: `esp-radio` + `trouble-host` (issue #4)
- **Decision:** `esp-radio` drives the BLE controller, `trouble-host` is the
  host stack, `esp-rtos` with the Embassy executor runs them. The scanner lives
  in `src/ble_scan.rs`.
- **Alternatives:** parsing raw HCI events from the `esp-radio` connector
  ourselves; the ESP-IDF C stack through `esp-idf-sys` (needs `std`).
- **Reason:** keeps the project `no_std` on top of `esp-hal`, and the host stack
  already handles scanning and advertising reports.

---

### 2026-12-29 — 72 KiB heap for `esp-radio` (issue #4)
- **Decision:** enable `esp-alloc` with a 72 KiB heap, set in `src/bin/main.rs`.
- **Alternatives:** a smaller heap tuned by measurement (not done yet); no
  allocator, which `esp-radio` does not support.
- **Reason:** value taken from the `trouble` example, to be minimised later.

---

### 2026-12-09 — Beacon samples emitted with `defmt::info!` (issue #4)
- **Decision:** the BLE scan spike emits each matching packet as
  `defmt::info!("{},{}", t_ms, rssi)`, with `t_ms` from
  `embassy_time::Instant::now().as_millis()`. The CSV is obtained on the host
  by filtering the decoded output (regex in the stats script), e.g. from
  `[INFO ] 1234,-60 (findmybeacon src/ble_scan.rs:75)`.
- **Alternatives:** `esp_println::println!` for plain-text CSV (mixes text with
  binary defmt frames, unverified with the `espflash` monitor, invisible with
  `probe-rs`/RTT); switching the project to `log` + `println!` (breaks
  `probe-rs` support and reworks the logging setup, too invasive for a spike).
- **Reason:** works with both flashing tools, leaves the existing logging setup
  untouched, and does not depend on the defmt timestamp. Cost: other `INFO`
  lines (radio init) share the stream and the filter must discard them.

---

### 2026-12-09 — Pure logic in a separate host-testable crate
- **Decision:** a Cargo workspace with the firmware in `src/` and the pure
  logic in `crates/fmb-core` (`no_std` on the chip, `std` under test). Tests
  run with `just test`, which passes the host target explicitly.
- **Alternatives:** testing everything on the board (e.g. with
  `embedded-test`); keeping pure logic in the firmware crate behind `cfg`s.
- **Reason:** `.cargo/config.toml` fixes the RISC-V target, so `cargo test`
  cannot run on the firmware crate. A separate crate gives fast tests with no
  board and keeps hardware code apart from logic.
