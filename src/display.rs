use crate::game::{Game, Team};
use smart_leds::RGB8;

pub const LED_COUNT: usize = 60;
const WIDTH: usize = 10;
const HEIGHT: usize = 6;

const RED: RGB8 = RGB8 { r: 1, g: 0, b: 0 };
const GREEN: RGB8 = RGB8 { r: 0, g: 1, b: 0 };
const OFF: RGB8 = RGB8 { r: 0, g: 0, b: 0 };

const DIGITS: [[&str; 5]; 10] = [
    ["###", "#.#", "#.#", "#.#", "###"],
    [".#.", "##.", ".#.", ".#.", "###"],
    ["###", "..#", "###", "#..", "###"],
    ["###", "..#", "###", "..#", "###"],
    ["#.#", "#.#", "###", "..#", "..#"],
    ["###", "#..", "###", "..#", "###"],
    ["###", "#..", "###", "#.#", "###"],
    ["###", "..#", "..#", "..#", "..#"],
    ["###", "#.#", "###", "#.#", "###"],
    ["###", "#.#", "###", "..#", "###"],
];

fn xy_to_index(x: usize, y: usize) -> usize {
    x * HEIGHT + (HEIGHT - 1 - y)
}

pub fn render(game: &Game) -> [RGB8; LED_COUNT] {
    let mut pixels = [OFF; LED_COUNT];
    let (serving_score, receiving_score, color) = match game.serving_team() {
        Team::A => (game.team_a_score(), game.team_b_score(), GREEN),
        Team::B => (game.team_b_score(), game.team_a_score(), RED),
    };

    draw_glyph(
        &mut pixels,
        &DIGITS[(serving_score % 10) as usize],
        0,
        color,
    );
    draw_glyph(
        &mut pixels,
        &DIGITS[(receiving_score % 10) as usize],
        4,
        color,
    );

    draw_server(&mut pixels, game.server_number(), color);
    pixels
}

fn draw_glyph(pixels: &mut [RGB8; LED_COUNT], glyph: &[&str; 5], offset_x: usize, color: RGB8) {
    for (y, row) in glyph.iter().enumerate() {
        for (x, cell) in row.bytes().enumerate() {
            if cell == b'#' {
                set_pixel(pixels, offset_x + x, y, color);
            }
        }
    }
}

fn draw_server(pixels: &mut [RGB8; LED_COUNT], server_number: u8, color: RGB8) {
    for y in 0..5 {
        set_pixel(pixels, 8, y, color);
        if server_number == 2 {
            set_pixel(pixels, 9, y, color);
        }
    }
}

fn set_pixel(pixels: &mut [RGB8; LED_COUNT], x: usize, y: usize, color: RGB8) {
    if x < WIDTH && y < HEIGHT {
        pixels[xy_to_index(x, y)] = color;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel_at(pixels: &[RGB8; LED_COUNT], x: usize, y: usize) -> RGB8 {
        pixels[xy_to_index(x, y)]
    }

    fn game_at_five_six_with_opponent_serving() -> Game {
        let mut game = Game::new();
        for _ in 0..5 {
            game.our_team_won_rally();
        }
        game.opponent_won_rally();
        for _ in 0..6 {
            game.opponent_won_rally();
        }
        game
    }

    #[test]
    fn physical_mapping_is_preserved() {
        assert_eq!(xy_to_index(0, 0), 5);
        assert_eq!(xy_to_index(0, 5), 0);
        assert_eq!(xy_to_index(9, 0), 59);
        assert_eq!(xy_to_index(9, 5), 54);
    }

    #[test]
    fn our_serve_is_serving_score_first_and_entirely_green() {
        let mut game = game_at_five_six_with_opponent_serving();
        game.our_team_won_rally();
        game.our_team_won_rally();

        assert_eq!((game.team_a_score(), game.team_b_score()), (5, 6));
        assert_eq!(game.serving_team(), Team::A);

        let pixels = render(&game);
        assert_eq!(pixel_at(&pixels, 0, 3), OFF);
        assert_eq!(pixel_at(&pixels, 4, 3), GREEN);
        assert_eq!(pixel_at(&pixels, 8, 2), GREEN);
        assert_eq!(pixel_at(&pixels, 9, 2), OFF);
        assert!(pixels.iter().all(|pixel| *pixel == OFF || *pixel == GREEN));
    }

    #[test]
    fn opponent_serve_swaps_scores_and_is_entirely_red() {
        let game = game_at_five_six_with_opponent_serving();

        assert_eq!((game.team_a_score(), game.team_b_score()), (5, 6));
        assert_eq!(game.serving_team(), Team::B);

        let pixels = render(&game);
        assert_eq!(pixel_at(&pixels, 0, 3), RED);
        assert_eq!(pixel_at(&pixels, 4, 3), OFF);
        assert_eq!(pixel_at(&pixels, 8, 2), RED);
        assert_eq!(pixel_at(&pixels, 9, 2), OFF);
        assert!(pixels.iter().all(|pixel| *pixel == OFF || *pixel == RED));
    }

    #[test]
    fn scores_above_nine_render_only_the_last_decimal_digit() {
        let mut game = Game::new();
        for _ in 0..10 {
            game.our_team_won_rally();
        }
        game.opponent_won_rally();
        for _ in 0..10 {
            game.opponent_won_rally();
        }
        game.our_team_won_rally();
        game.our_team_won_rally();
        game.our_team_won_rally();
        game.our_team_won_rally();

        assert_eq!((game.team_a_score(), game.team_b_score()), (12, 10));
        assert_eq!(game.serving_team(), Team::A);

        let pixels = render(&game);
        assert_eq!(pixel_at(&pixels, 0, 3), GREEN); // 12 displays as 2.
        assert_eq!(pixel_at(&pixels, 1, 3), OFF);
        assert_eq!(pixel_at(&pixels, 2, 3), OFF);
        assert_eq!(pixel_at(&pixels, 4, 2), GREEN); // 10 displays as 0.
        assert_eq!(pixel_at(&pixels, 5, 2), OFF);
        assert_eq!(pixel_at(&pixels, 6, 2), GREEN);
    }
}
