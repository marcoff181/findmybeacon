# this file can be used with the just command runner to avoid remembering the exact commands to run/build/debug... 
# if you do not have just installed you can also use this file as a reference for the available commands

local_arch := `rustc -vV | sed -n 's/host: //p'`

# build, flash and run using espflash
[group('flash')]
run:   
    cargo run --release

# build, flash and run(+debug) using probe-rs
[group('flash')]
run-probe:
    cargo run --release --no-default-features --features probe-rs \
      --config 'target.riscv32imc-unknown-none-elf.runner = "probe-rs run --chip esp32c3 --preverify --always-print-stacktrace --no-location"'

# run the same tests as ci.yml
[group('CI')]
ci: fmt lint build test

[group('CI')]
fmt:
    cargo fmt --check

# uses clippy and fails on any warnings
[group('CI')]
lint: 
    # checks all crates in the workspace, with target arch of the ESP32-C3, with default espflash feature
    cargo clippy --workspace -- -D warnings
    # checks again root crate with the probe-rs feature instead 
    cargo clippy -p findmybeacon --no-default-features --features probe-rs -- -D warnings
    # checks fmb-core with local arch, which also allows checking the tests
    cargo clippy -p fmb-core --all-targets --target {{local_arch}} -- -D warnings

# builds the project with the two exclusive features 
[group('CI')]
build:
    cargo build --release
    cargo build --release --no-default-features --features probe-rs

# test pure logic (fmb-core) on the desktop, not on the board
[group('CI')]
test:
    cargo test -p fmb-core --target {{local_arch}}
