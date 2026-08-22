use esp_idf_hal::{
    delay::FreeRtos,
    gpio::AnyInputPin,
    peripherals::Peripherals,
    spi::{config::Config as SpiConfig, SpiBusDriver, SpiDriver, SpiDriverConfig},
    units::Hertz,
};
use esp_idf_svc::log::EspLogger;
use smart_leds::{SmartLedsWrite, RGB8};
use ws2812_spi::Ws2812;

const LED_COUNT: usize = 60;
const WIDTH: usize = 6;

const DIM_GREEN: RGB8 = RGB8 { r: 0, g: 2, b: 0 };
const OFF: RGB8 = RGB8 { r: 0, g: 0, b: 0 };

// 3x5 digit bitmaps.
// # = LED on
// . = LED off
const DIGIT_1: [&str; 5] = [".#.", "##.", ".#.", ".#.", "###"];

const DIGIT_0: [&str; 5] = ["###", "#.#", "#.#", "#.#", "###"];

const DIGIT_6: [&str; 5] = ["###", "#..", "###", "#.#", "###"];

fn draw_digit(pixels: &mut [RGB8; LED_COUNT], digit: &[&str; 5]) {
    pixels.fill(OFF);

    // Center the 3x5 digit in the 6x10 matrix.
    let offset_x = 1;
    let offset_y = 2;

    for (y, row) in digit.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                let px = offset_x + x;
                let py = offset_y + y;

                let index = py * WIDTH + px;

                if index < LED_COUNT {
                    pixels[index] = DIM_GREEN;
                }
            }
        }
    }
}

fn main() {
    esp_idf_hal::sys::link_patches();
    EspLogger::initialize_default();

    log::info!("Starting XIAO RGB matrix digit test");

    let peripherals = Peripherals::take().unwrap();

    // XIAO 6x10 RGB Matrix data input is connected to D0 / GPIO2.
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
    let mut pixels = [OFF; LED_COUNT];

    log::info!("Cycling digits: 1 -> 0 -> 6");

    loop {
        draw_digit(&mut pixels, &DIGIT_1);
        leds.write(pixels).unwrap();
        log::info!("Displaying 1");
        FreeRtos::delay_ms(1000);

        draw_digit(&mut pixels, &DIGIT_0);
        leds.write(pixels).unwrap();
        log::info!("Displaying 0");
        FreeRtos::delay_ms(1000);

        draw_digit(&mut pixels, &DIGIT_6);
        leds.write(pixels).unwrap();
        log::info!("Displaying 6");
        FreeRtos::delay_ms(1000);
    }
}
