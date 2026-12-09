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

### 2026-12-09 — Pure logic in a separate host-testable crate
- **Decision:** a Cargo workspace with the firmware in `src/` and the pure
  logic in `crates/hbf-core` (`no_std` on the chip, `std` under test). Tests
  run with `just test`, which passes the host target explicitly.
- **Alternatives:** testing everything on the board (e.g. with
  `embedded-test`); keeping pure logic in the firmware crate behind `cfg`s.
- **Reason:** `.cargo/config.toml` fixes the RISC-V target, so `cargo test`
  cannot run on the firmware crate. A separate crate gives fast tests with no
  board and keeps hardware code apart from logic.
