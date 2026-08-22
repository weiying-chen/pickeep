mod dimming;
mod display;
mod game;

use display::LED_COUNT;
use esp_idf_hal::{
    delay::FreeRtos,
    gpio::{AnyInputPin, PinDriver, Pull},
    peripherals::Peripherals,
    spi::{config::Config as SpiConfig, SpiBusDriver, SpiDriver, SpiDriverConfig},
    units::Hertz,
};
use esp_idf_svc::log::EspLogger;
use game::Game;
use smart_leds::{SmartLedsWrite, RGB8};
use std::time::{Duration, Instant};
use ws2812_spi::Ws2812;

const DISPLAY_LOOP_DELAY_MS: u32 = 1;
const DIMMING_STEPS: u8 = 4;
const DIMMING_ON_STEPS: u8 = 1;
const DIMMING_STEP_DURATION: Duration = Duration::from_millis(2);
const DEBOUNCE_DURATION: Duration = Duration::from_millis(30);
const DOUBLE_PRESS_WINDOW: Duration = Duration::from_millis(350);
const LONG_PRESS_DURATION: Duration = Duration::from_millis(800);
const VERY_LONG_PRESS_DURATION: Duration = Duration::from_millis(2_500);

#[derive(Clone, Copy)]
enum Action {
    OurTeamWon,
    OpponentWon,
    Undo,
    Reset,
}

fn main() {
    esp_idf_hal::sys::link_patches();
    EspLogger::initialize_default();
    assert!(DIMMING_STEPS > 0 && DIMMING_ON_STEPS <= DIMMING_STEPS);

    let peripherals = Peripherals::take().unwrap();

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

    let boot = PinDriver::input(peripherals.pins.gpio9, Pull::Up).unwrap();
    let mut game = Game::new();
    let mut score_frame = display::render(&game);
    let off_frame = [RGB8::default(); LED_COUNT];
    let mut dimming_phase = 0;
    let mut display_is_on = dimming::phase_is_on(dimming_phase, DIMMING_STEPS, DIMMING_ON_STEPS);
    if display_is_on {
        leds.write(score_frame).unwrap();
    } else {
        leds.write(off_frame).unwrap();
    }
    let mut next_dimming_step = Instant::now() + DIMMING_STEP_DURATION;
    log_state(&game);

    let mut stable_pressed = false;
    let mut candidate_pressed = boot.is_low();
    let mut candidate_since = Instant::now();
    let mut pressed_since: Option<Instant> = None;
    let mut pending_short_press: Option<Instant> = None;

    loop {
        let now = Instant::now();
        let raw_pressed = boot.is_low();
        let mut action = None;

        if raw_pressed != candidate_pressed {
            candidate_pressed = raw_pressed;
            candidate_since = now;
        } else if candidate_pressed != stable_pressed
            && now.duration_since(candidate_since) >= DEBOUNCE_DURATION
        {
            stable_pressed = candidate_pressed;

            if stable_pressed {
                if pending_short_press
                    .is_some_and(|first| now.duration_since(first) > DOUBLE_PRESS_WINDOW)
                {
                    action = Some(Action::OurTeamWon);
                    pending_short_press = None;
                }
                pressed_since = Some(now);
            } else if let Some(started) = pressed_since.take() {
                let held = now.duration_since(started);
                if held >= VERY_LONG_PRESS_DURATION {
                    pending_short_press = None;
                    action = Some(Action::Reset);
                } else if held >= LONG_PRESS_DURATION {
                    pending_short_press = None;
                    action = Some(Action::Undo);
                } else if pending_short_press
                    .is_some_and(|first| now.duration_since(first) <= DOUBLE_PRESS_WINDOW)
                {
                    pending_short_press = None;
                    action = Some(Action::OpponentWon);
                } else {
                    pending_short_press = Some(now);
                }
            }
        }

        if action.is_none()
            && !stable_pressed
            && pending_short_press
                .is_some_and(|first| now.duration_since(first) > DOUBLE_PRESS_WINDOW)
        {
            pending_short_press = None;
            action = Some(Action::OurTeamWon);
        }

        if let Some(action) = action {
            if handle_action(action, &mut game) {
                score_frame = display::render(&game);
                if display_is_on {
                    leds.write(score_frame).unwrap();
                }
            }
        }

        let refresh_now = Instant::now();
        if refresh_now >= next_dimming_step {
            while next_dimming_step <= refresh_now {
                dimming_phase = (dimming_phase + 1) % DIMMING_STEPS;
                next_dimming_step += DIMMING_STEP_DURATION;
            }

            let should_be_on = dimming::phase_is_on(dimming_phase, DIMMING_STEPS, DIMMING_ON_STEPS);
            if should_be_on != display_is_on {
                if should_be_on {
                    leds.write(score_frame).unwrap();
                } else {
                    leds.write(off_frame).unwrap();
                }
                display_is_on = should_be_on;
            }
        }

        FreeRtos::delay_ms(DISPLAY_LOOP_DELAY_MS);
    }
}

fn handle_action(action: Action, game: &mut Game) -> bool {
    let changed = match action {
        Action::OurTeamWon => {
            log::info!("Our team won the rally");
            game.our_team_won_rally()
        }
        Action::OpponentWon => {
            log::info!("Opponent won the rally");
            game.opponent_won_rally()
        }
        Action::Undo => {
            log::info!("Undo");
            game.undo()
        }
        Action::Reset => {
            log::info!("Reset");
            game.reset();
            true
        }
    };

    if changed {
        log_state(game);
    } else {
        log::info!("Action had no effect");
    }

    changed
}

fn log_state(game: &Game) {
    log::info!(
        "Score {}-{}; serving team {:?}; server {}; game over: {}",
        game.team_a_score(),
        game.team_b_score(),
        game.serving_team(),
        game.server_number(),
        game.is_game_over()
    );
}
