#![no_std]
#![no_main]
#[unsafe(link_section = ".boot2")]
#[unsafe(no_mangle)]
#[used]
pub static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

use cortex_m_rt::entry;
use embedded_hal::digital::OutputPin;
use panic_halt as _;
use rp2040_hal as _;
use rp2040_hal::pac;
use rp2040_hal::{Sio, Timer, Watchdog, gpio::Pins};

#[entry]
fn main() -> ! {
    // Get access to peripherals
    let mut pac = pac::Peripherals::take().unwrap();
    let mut watchdog = Watchdog::new(pac.WATCHDOG);
    let sio = Sio::new(pac.SIO);

    // Init clocks (using the standard 12MHz crystal for Pico)
    let clocks = rp2040_hal::clocks::init_clocks_and_plls(
        12_000_000u32,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    // Init Timer for delay function
    let timer = Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);

    // Init GPIO pin
    let pins = Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // Pico's onboard LED is pin GPIO 25.
    let mut led_pin = pins.gpio25.into_push_pull_output();

    loop {
        led_pin.set_high().unwrap();
        delay(&timer, 500_000); // 500ms
        led_pin.set_low().unwrap();
        delay(&timer, 500_000);
    }
}

fn delay(timer: &Timer, micros: u32) {
    let start = timer.get_counter_low();
    while timer.get_counter_low().wrapping_sub(start) < micros {}
}
