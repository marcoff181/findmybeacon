#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

#[cfg(all(feature = "espflash", feature = "probe-rs"))]
compile_error!("enable only one of `espflash` or `probe-rs`");
#[cfg(not(any(feature = "espflash", feature = "probe-rs")))]
compile_error!("enable one of `espflash` or `probe-rs`");

use embassy_executor::Spawner;
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;
use esp_radio::ble::controller::BleConnector;
use trouble_host::prelude::ExternalController;

// references the crates so that they are linked by rustc
#[cfg(feature = "probe-rs")]
use panic_rtt_target as _;
#[cfg(feature = "espflash")]
use {esp_backtrace as _, esp_println as _};

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "the async main holds the BLE controller and stack resources"
)]
#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    #[cfg(feature = "probe-rs")]
    rtt_target::rtt_init_defmt!();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // Heap for esp-radio (value from the trouble example; to be minimised later).
    esp_alloc::heap_allocator!(size: 72 * 1024);

    // The scheduler needs a timer and the FROM_CPU0 software interrupt.
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let connector = BleConnector::new(peripherals.BT, Default::default()).unwrap();
    let controller: ExternalController<_, 20> = ExternalController::new(connector);

    findmybeacon::ble_scan::run(controller).await;
}
