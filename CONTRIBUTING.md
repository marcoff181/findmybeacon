# Contributing

Rules shared by all 4 team members. Every member must be able to explain every
part of the code at the oral exam, so documentation and tests are part of the
work and of the grade, not an extra.

## Workflow

- One issue = one pull request, with one author and one reviewer.
  Exception: for `docs` issues, all the other team members are reviewers.
- Create your branch from `dev` and open the PR against `dev`.
- Fill in the PR template.
- Delete the branch after the merge.

### Branch names

Format: `type/issue-number-short-description`

Examples: `docs/2-contributing-rules`, `feat/7-lidar-parser`, `fix/12-rssi-overflow`.

- `type` is the same as in commit messages: `feat`, `fix`, `docs`, `chore`,
  `test`, `refactor`.
- The issue number is always present (one issue = one PR).
- The description is short, lowercase, in English, words separated by hyphens.

### Commit messages

One line, in English, format `type: short description #issue-number`
(e.g. `docs: add pull request template #2`), using the same types as above.
The message always ends with `#` followed by the number of the issue.

## Project layout

The firmware builds for `riscv32imc-unknown-none-elf` (see
[.cargo/config.toml](.cargo/config.toml)), so `cargo test` cannot run on it
directly. The repo is therefore a Cargo workspace:

- `src/`: firmware for the ESP32-C3 (depends on `esp-hal`).
- `crates/fmb-core`: pure logic, `no_std` on the chip, testable on the desktop.

If code does not need the hardware, put it in `fmb-core` and unit-test it.

## Documentation rules

- Code comments are written in English.
- Every public item (module, struct, enum, function) has a doc comment (`///`)
  explaining **why**, not only what.
- Every module starts with a module-level doc comment (`//!`) with its purpose,
  inputs/outputs and the hardware it touches (e.g. `ble`, `lidar`, `motors`,
  `imu`, `fsm`, `web`, `battery`).
- Technical decisions (stack choice, protocol format, power supply,
  thresholds) go in [docs/decisions.md](docs/decisions.md): date, decision,
  alternatives, reason.
- Hardware facts (pins, voltages, addresses) go only in `docs/hardware.md`,
  always with their source (datasheet or measurement).

## Test rules

- **Pure logic** (LiDAR parser, message protocol, FSM, RSSI filter,
  motor/battery conversions) has unit tests that run on the desktop with
  `just test`, using recorded or synthetic data.
- **Hardware-facing code** (drivers, PWM, UART, ADC, I2C) has no automated
  tests. Its PR description contains a **manual test checklist**: what was
  tested on the board and the result.

## Merge requirements

A PR is merged only if:

- `just test` (`cargo test`), `cargo clippy` and `cargo fmt --check` pass;
- it has one reviewer who is not the author (`docs` issues: all the other team
  members are reviewers);
- the documentation is updated (see above).
