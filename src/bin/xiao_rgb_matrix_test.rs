use esp_idf_hal::{
    delay::FreeRtos,
    gpio::{AnyInputPin, PinDriver, Pull},
    peripherals::Peripherals,
    spi::{config::Config as SpiConfig, SpiBusDriver, SpiDriver, SpiDriverConfig},
    units::Hertz,
};
use smart_leds::{SmartLedsWrite, RGB8};
use std::time::{Duration, Instant};
use ws2812_spi::Ws2812;

const LED_COUNT: usize = 60;
const POLL_INTERVAL_MS: u32 = 10;
const DEBOUNCE_TIME: Duration = Duration::from_millis(30);
const DIM_GREEN: RGB8 = RGB8 { r: 0, g: 2, b: 0 };

fn main() {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take().unwrap();

    // The XIAO 6x10 RGB Matrix receives WS2812 data on D0 / GPIO2.
    let miso: Option<AnyInputPin> = None;
    let spi_bus = SpiDriver::new_without_sclk(
        peripherals.spi2,
        peripherals.pins.gpio2,
        miso,
        &SpiDriverConfig::new(),
    )
    .unwrap();
    let spi_device = SpiBusDriver::new(
        spi_bus,
        &SpiConfig::new().baudrate(Hertz(3_200_000)).write_only(true),
    )
    .unwrap();
    let mut leds = Ws2812::new(spi_device);

    // BOOT is active LOW. The pull-up keeps it released when untouched.
    let boot = PinDriver::input(peripherals.pins.gpio9, Pull::Up).unwrap();
    let mut pixels = [RGB8::default(); LED_COUNT];
    leds.write(pixels).unwrap();

    let mut stable_pressed = false;
    let mut candidate_pressed = boot.is_low();
    let mut candidate_since = Instant::now();
    let mut pressed_since: Option<Instant> = None;

    println!("XIAO RGB matrix test ready");
    println!("Hold BOOT to light pixel 0 dim green");

    loop {
        let pressed = boot.is_low();

        if pressed != candidate_pressed {
            candidate_pressed = pressed;
            candidate_since = Instant::now();
        } else if candidate_pressed != stable_pressed && candidate_since.elapsed() >= DEBOUNCE_TIME
        {
            stable_pressed = candidate_pressed;

            if stable_pressed {
                println!("BOOT pressed");
                pressed_since = Some(Instant::now());
                pixels[0] = DIM_GREEN;
                leds.write(pixels).unwrap();
            } else {
                println!("BOOT released");
                if let Some(started) = pressed_since.take() {
                    println!("Held for: {} ms", started.elapsed().as_millis());
                }
                pixels[0] = RGB8::default();
                leds.write(pixels).unwrap();
            }
        }

        FreeRtos::delay_ms(POLL_INTERVAL_MS);
    }
}
