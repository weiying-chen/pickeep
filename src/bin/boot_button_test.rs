use esp_idf_hal::{
    delay::FreeRtos,
    gpio::{PinDriver, Pull},
    peripherals::Peripherals,
};
use std::time::{Duration, Instant};

const POLL_INTERVAL_MS: u32 = 10;
const DEBOUNCE_TIME: Duration = Duration::from_millis(30);

fn main() {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take().unwrap();
    let boot = PinDriver::input(peripherals.pins.gpio9, Pull::Up).unwrap();

    let mut stable_pressed = false;
    let mut candidate_pressed = boot.is_low();
    let mut candidate_since = Instant::now();
    let mut pressed_since: Option<Instant> = None;

    println!("BOOT button test ready (GPIO9, active LOW)");

    loop {
        let pressed = boot.is_low();

        if pressed != candidate_pressed {
            candidate_pressed = pressed;
            candidate_since = Instant::now();
        } else if candidate_pressed != stable_pressed
            && candidate_since.elapsed() >= DEBOUNCE_TIME
        {
            stable_pressed = candidate_pressed;

            if stable_pressed {
                println!("BOOT pressed");
                pressed_since = Some(Instant::now());
            } else {
                println!("BOOT released");
                if let Some(started) = pressed_since.take() {
                    println!("Held for: {} ms", started.elapsed().as_millis());
                }
            }
        }

        // Yield to FreeRTOS so its idle task can service the task watchdog.
        FreeRtos::delay_ms(POLL_INTERVAL_MS);
    }
}
