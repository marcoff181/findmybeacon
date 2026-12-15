//! Pure logic of findmybeacon (parsers, protocol, FSM, filters, conversions).
//!
//! This crate is `no_std` when built for the ESP32-C3 but links `std` under
//! test, so `cargo test` runs on the desktop without the board. It must never
//! depend on `esp-hal`: anything that touches hardware belongs in the firmware
//! crate, anything that does not belongs here.
//!
//! Modules are added by the issues that introduce the logic.

#![cfg_attr(not(test), no_std)]

pub mod parser; // TODO: if parser ends up with many internal functions, maybe expose just needed ones

#[cfg(test)]
mod tests {
    /// Smoke test: proves the host test setup (`just test`) works.
    #[test]
    fn host_tests_run() {
        assert_eq!(2 + 2, 4);
    }
}
