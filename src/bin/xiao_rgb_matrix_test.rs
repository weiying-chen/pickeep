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
const WIDTH: usize = 10;
const HEIGHT: usize = 6;

const GREEN: RGB8 = RGB8 { r: 0, g: 2, b: 0 };
const OFF: RGB8 = RGB8 { r: 0, g: 0, b: 0 };

const DIGIT_5: [&str; 5] = ["###", "#..", "###", "..#", "###"];

const DIGIT_6: [&str; 5] = ["###", "#..", "###", "#.#", "###"];

// The PCB is physically wired as 10 groups of 6 LEDs, all in the same
// direction. Rotate that native 6x10 layout into a logical 10x6 canvas.
fn xy_to_index(x: usize, y: usize) -> usize {
    x * HEIGHT + (HEIGHT - 1 - y)
}

fn draw_digit(pixels: &mut [RGB8; LED_COUNT], digit: &[&str; 5], offset_x: usize, offset_y: usize) {
    for (y, row) in digit.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                let px = offset_x + x;
                let py = offset_y + y;

                if px < WIDTH && py < HEIGHT {
                    let index = xy_to_index(px, py);
                    pixels[index] = GREEN;
                }
            }
        }
    }
}

fn main() {
    esp_idf_hal::sys::link_patches();
    EspLogger::initialize_default();

    log::info!("Starting XIAO RGB matrix score test");

    let peripherals = Peripherals::take().unwrap();

    // XIAO RGB Matrix data: D0 / GPIO2.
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

    // Logical 10x6 display:
    //
    // ###.###...
    // #...#.....
    // ###.###...
    // ..#.#.#...
    // ###.###...
    // ..........
    //
    // 5: columns 0-2
    // gap: column 3
    // 6: columns 4-6
    // free: columns 7-9

    draw_digit(&mut pixels, &DIGIT_5, 0, 0);
    draw_digit(&mut pixels, &DIGIT_6, 4, 0);

    leds.write(pixels).unwrap();

    log::info!("Displaying 5-6");

    loop {
        FreeRtos::delay_ms(1000);
    }
}
