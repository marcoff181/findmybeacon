
# findmybeacon
 
`no_std` Rust firmware for the ESP32-C3 (`esp-hal`), logging with `defmt`.
Flash and monitor with either `espflash` or `probe-rs`(debug).

# Setup
Install Rust with [rustup](https://rustup.rs), then install the toolchain by running this once from the repository root:
```sh
rustup toolchain install
```
> this reads [rust-toolchain.toml](rust-toolchain.toml) which defines the desired rust channel, additional components and the target.


Now install the two flashing tools and the command runner [just](https://just.systems/man/en/) 
```sh
cargo install espflash probe-rs-tools just 
```

Lastly, you might need some additional configuration based on your system to be able to access the board. For Linux:
- when using `espflash` add your user to the `dialout` group (see [here](https://docs.rs/crate/espflash/latest#permissions-on-linux))
- for `probe-rs` see the udev rules needed [here](https://probe.rs/docs/getting-started/probe-setup/)


# Run
Plug in the board, then run the `just` command corresponding to the desired tool (`espflash` or `probe-rs`):
```sh
just run          # build, flash and monitor with espflash
just run-probe    # same with probe-rs + debug support
# ... TODO: expand if other commands are added
```
> - You can check the [Justfile](/justfile) to see the actual commands
> - Log level is set by DEFMT_LOG in [.cargo/esp-config.toml](.cargo/esp-config.toml).

# BLE scan test
The firmware scans passively and logs one `t_ms,rssi` line for each advertising packet of our test beacon.

1. On the phone, open nRF Connect and create an advertiser with a *Manufacturer Data* record: company ID `0xFFFF`, data `0x484246`. Set legacy advertising, non-connectable, interval 100 ms, TX power 1 dBm, then turn it on.
2. Flash and record the output, keeping the phone still; stop with `Ctrl+C`:
```sh
script -c "just run" ~/ble-raw.log
```
3. Extract the CSV (only the last run is kept if the board restarted):
```sh
{ echo t_ms,rssi
  sed -E 's/\x1b\[[0-9;]*m//g; s/\r//g' ~/ble-raw.log |
    sed -nE 's/^\[INFO ?\] ([0-9]+,-?[0-9]+) \(findmybeacon .*ble_scan\.rs.*/\1/p' |
    awk -F, '$1+0 < prev {n=0} {line[++n]=$0; prev=$1+0} END {for (i=1; i<=n; i++) print line[i]}'
} > ble-rssi.csv
```
To filter for a different beacon, change `COMPANY_ID` and `MAGIC` in [crates/fmb-core/src/beacon.rs](crates/fmb-core/src/beacon.rs).

# CI ![CI-dev](https://github.com/marcoff181/findmybeacon/actions/workflows/ci.yml/badge.svg?branch=dev)

Every push and pull request to `main,dev` runs [this action](.github/workflows/ci.yml).

The CI currently has 4 steps: Format, Lint, Build, Test(only non-esp crate). You can see the actual commands run for each step in the [justfile](/justfile). To run all the checks locally run:

```sh
just ci
```

# Tests
Pure logic lives in [crates/fmb-core](crates/fmb-core) and is tested on the desktop (not on the board):
```sh
just test         # cargo test -p fmb-core, built for the host target
```
> The firmware targets `riscv32imc-unknown-none-elf`, so plain `cargo test` does not work on it; `just test` passes the host target explicitly.

# Contributing
Documentation, testing and pull request rules are in [CONTRIBUTING.md](CONTRIBUTING.md). Technical decisions are logged in [docs/decisions.md](docs/decisions.md).
