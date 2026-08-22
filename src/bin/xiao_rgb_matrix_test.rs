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

const GREEN: RGB8 = RGB8 { r: 1, g: 0, b: 0 };
const OFF: RGB8 = RGB8 { r: 0, g: 0, b: 0 };

// 3x5 digits.
const DIGITS: [[&str; 5]; 10] = [
    ["###", "#.#", "#.#", "#.#", "###"], // 0
    [".#.", "##.", ".#.", ".#.", "###"], // 1
    ["###", "..#", "###", "#..", "###"], // 2
    ["###", "..#", "###", "..#", "###"], // 3
    ["#.#", "#.#", "###", "..#", "..#"], // 4
    ["###", "#..", "###", "..#", "###"], // 5
    ["###", "#..", "###", "#.#", "###"], // 6
    ["###", "..#", "..#", "..#", "..#"], // 7
    ["###", "#.#", "###", "#.#", "###"], // 8
    ["###", "#.#", "###", "..#", "###"], // 9
];

// Correct mapping for the 6x10 RGB Matrix for XIAO.
// The PCB is wired as 10 groups of 6 LEDs.
fn xy_to_index(x: usize, y: usize) -> usize {
    x * HEIGHT + (HEIGHT - 1 - y)
}

fn draw_digit(
    pixels: &mut [RGB8; LED_COUNT],
    digit: u8,
    offset_x: usize,
    offset_y: usize,
) {
    let bitmap = &DIGITS[digit as usize];

    for (y, row) in bitmap.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                let px = offset_x + x;
                let py = offset_y + y;

                if px < WIDTH && py < HEIGHT {
                    pixels[xy_to_index(px, py)] = GREEN;
                }
            }
        }
    }
}

fn draw_server(
    pixels: &mut [RGB8; LED_COUNT],
    server: u8,
) {
    // Column 7 is left blank as a separator.
    //
    // Server 1:
    //   column 8 = vertical bar
    //
    // Server 2:
    //   columns 8 and 9 = vertical bars

    for y in 0..5 {
        pixels[xy_to_index(8, y)] = GREEN;

        if server == 2 {
            pixels[xy_to_index(9, y)] = GREEN;
        }
    }
}

fn draw_score(
    pixels: &mut [RGB8; LED_COUNT],
    left_score: u8,
    right_score: u8,
    server: u8,
) {
    pixels.fill(OFF);

    // Logical 10x6 layout:
    //
    // Server 1:
    //
    // ###.###.#.
    // #...#...#.
    // ###.###.#.
    // ..#.#.#.#.
    // ###.###.#.
    // ..........
    //
    // Server 2:
    //
    // ###.###.##
    // #...#...##
    // ###.###.##
    // ..#.#.#.##
    // ###.###.##
    // ..........
    //
    // columns 0-2 = left score
    // column  3   = gap
    // columns 4-6 = right score
    // column  7   = gap
    // column  8   = server bar 1
    // column  9   = server bar 2

    draw_digit(pixels, left_score, 0, 0);
    draw_digit(pixels, right_score, 4, 0);
    draw_server(pixels, server);
}

fn main() {
    esp_idf_hal::sys::link_patches();
    EspLogger::initialize_default();

    log::info!("Starting XIAO pickleball display test");

    let peripherals = Peripherals::take().unwrap();

    // 6x10 RGB Matrix for XIAO data: D0 / GPIO2.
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
        &SpiConfig::new()
            .baudrate(Hertz(3_200_000))
            .write_only(true),
    )
    .unwrap();

    let mut leds = Ws2812::new(spi_device);
    let mut pixels = [OFF; LED_COUNT];

    loop {
        // 5-6-1
        draw_score(&mut pixels, 5, 6, 1);
        leds.write(pixels).unwrap();

        log::info!("Displaying 5-6-1");
        FreeRtos::delay_ms(2000);

        // 5-6-2
        draw_score(&mut pixels, 5, 6, 2);
        leds.write(pixels).unwrap();

        log::info!("Displaying 5-6-2");
        FreeRtos::delay_ms(2000);
    }
}
