# this file can be used with the just command runner to avoid remembering the exact commands to run/build/debug... 
# if you do not have just installed you can also use this file as a reference for the available commands

# build, flash and run using espflash
run:   
    cargo run --release

# build, flash and run(+debug) using probe-rs
run-probe:
    cargo run --release --no-default-features --features probe-rs \
      --config 'target.riscv32imc-unknown-none-elf.runner = "probe-rs run --chip esp32c3 --preverify --always-print-stacktrace --no-location"'

# run the same tests as ci.yml
ci: fmt lint build test

fmt:
    cargo fmt --check

# uses clippy and fails on any warnings
lint: 
    cargo clippy -- -D warnings

build:
    cargo build --release

# test pure logic (fmb-core) on the desktop, not on the board
test:
    cargo test -p fmb-core --target "$(rustc -vV | sed -n 's/host: //p')"
