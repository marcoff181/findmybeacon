//! Passive BLE scan that samples the signal strength of our beacon.
//!
//! - Input: advertising reports from the BLE controller; only those recognised
//!   by `fmb_core::beacon::is_our_beacon` are used, the others are ignored.
//! - Output: one `t_ms,rssi` defmt line per report of our beacon (milliseconds
//!   since boot, RSSI in dBm).
//! - Hardware: the BLE radio of the ESP32-C3. The scheduler that drives it is
//!   started by the caller.

use bt_hci::cmd::le::LeSetScanParams;
use bt_hci::controller::ControllerCmdSync;
use defmt::{error, info};
use embassy_futures::join::join;
use embassy_time::{Duration, Instant, Timer};
use trouble_host::prelude::*;

const CONNECTIONS_MAX: usize = 1;
const L2CAP_CHANNELS_MAX: usize = 1;

/// Scans forever and logs the RSSI of our beacon.
///
/// The scan is passive (nothing is sent to the beacon) and keeps duplicate
/// reports, because every packet is an RSSI sample.
pub async fn run<C>(controller: C)
where
    C: Controller + ControllerCmdSync<LeSetScanParams>,
{
    // Required by the stack; irrelevant for a passive scan.
    let address: Address = Address::random([0xff, 0x8f, 0x1b, 0x05, 0xe4, 0xff]);

    let mut resources: HostResources<_, DefaultPacketPool, CONNECTIONS_MAX, L2CAP_CHANNELS_MAX> =
        HostResources::new();
    let stack = trouble_host::new(controller, &mut resources)
        .set_random_address(address)
        .build();
    let central = stack.central();
    let mut runner = stack.runner();

    let handler = Printer;
    let mut scanner = Scanner::new(central);

    let host = async {
        // Without the runner no report is delivered: never fail silently.
        if let Err(e) = runner.run_with_handler(&handler).await {
            error!("BLE host runner stopped: {}", defmt::Debug2Format(&e));
        }
    };

    join(host, async {
        let config = ScanConfig {
            active: false, // passive: no scan requests
            phys: PhySet::M1,
            interval: Duration::from_millis(100),
            window: Duration::from_millis(100), // window == interval: always listening
            // filter_duplicates is Disabled by default: we need every packet.
            ..Default::default()
        };

        // The scan stops when the session is dropped, so keep it alive.
        let _session = scanner.scan(&config).await.unwrap();
        loop {
            Timer::after(Duration::from_secs(1)).await;
        }
    })
    .await;
}

struct Printer;

impl EventHandler for Printer {
    fn on_adv_reports(&self, mut it: LeAdvReportsIter<'_>) {
        while let Some(Ok(report)) = it.next() {
            if fmb_core::beacon::is_our_beacon(report.data) {
                let t_ms = Instant::now().as_millis();
                info!("{},{}", t_ms, report.rssi);
            }
        }
    }
}
