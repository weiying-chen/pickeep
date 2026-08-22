#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Team {
    A,
    B,
}

impl Team {
    fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Snapshot {
    team_a_score: u8,
    team_b_score: u8,
    serving_team: Team,
    server_number: u8,
    game_over: bool,
}

const UNDO_HISTORY_CAPACITY: usize = 10;

#[derive(Debug, PartialEq, Eq)]
pub struct Game {
    team_a_score: u8,
    team_b_score: u8,
    serving_team: Team,
    server_number: u8,
    game_over: bool,
    undo_history: [Option<Snapshot>; UNDO_HISTORY_CAPACITY],
    undo_history_len: usize,
}

impl Game {
    pub const fn new() -> Self {
        Self {
            team_a_score: 0,
            team_b_score: 0,
            serving_team: Team::A,
            server_number: 2,
            game_over: false,
            undo_history: [None; UNDO_HISTORY_CAPACITY],
            undo_history_len: 0,
        }
    }

    pub const fn team_a_score(&self) -> u8 {
        self.team_a_score
    }

    pub const fn team_b_score(&self) -> u8 {
        self.team_b_score
    }

    pub const fn serving_team(&self) -> Team {
        self.serving_team
    }

    pub const fn server_number(&self) -> u8 {
        self.server_number
    }

    pub const fn is_game_over(&self) -> bool {
        self.game_over
    }

    pub fn our_team_won_rally(&mut self) -> bool {
        self.resolve_rally(Team::A)
    }

    pub fn opponent_won_rally(&mut self) -> bool {
        self.resolve_rally(Team::B)
    }

    pub fn undo(&mut self) -> bool {
        if self.undo_history_len == 0 {
            return false;
        }

        self.undo_history_len -= 1;
        let previous = self.undo_history[self.undo_history_len]
            .take()
            .expect("occupied undo history entry");
        self.restore(previous);
        true
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    fn resolve_rally(&mut self, winner: Team) -> bool {
        if self.game_over {
            return false;
        }

        self.push_undo(self.snapshot());

        if winner == self.serving_team {
            let score = match winner {
                Team::A => &mut self.team_a_score,
                Team::B => &mut self.team_b_score,
            };
            *score = score.saturating_add(1);
            self.game_over = Self::has_won(self.team_a_score, self.team_b_score)
                || Self::has_won(self.team_b_score, self.team_a_score);
        } else if self.server_number == 1 {
            self.server_number = 2;
        } else {
            debug_assert_eq!(winner, self.serving_team.other());
            self.serving_team = winner;
            self.server_number = 1;
        }

        true
    }

    const fn snapshot(&self) -> Snapshot {
        Snapshot {
            team_a_score: self.team_a_score,
            team_b_score: self.team_b_score,
            serving_team: self.serving_team,
            server_number: self.server_number,
            game_over: self.game_over,
        }
    }

    fn push_undo(&mut self, snapshot: Snapshot) {
        if self.undo_history_len == UNDO_HISTORY_CAPACITY {
            self.undo_history.copy_within(1.., 0);
            self.undo_history_len -= 1;
        }

        self.undo_history[self.undo_history_len] = Some(snapshot);
        self.undo_history_len += 1;
    }

    fn restore(&mut self, snapshot: Snapshot) {
        self.team_a_score = snapshot.team_a_score;
        self.team_b_score = snapshot.team_b_score;
        self.serving_team = snapshot.serving_team;
        self.server_number = snapshot.server_number;
        self.game_over = snapshot.game_over;
    }

    const fn has_won(score: u8, opponent: u8) -> bool {
        score >= 11 && score >= opponent.saturating_add(2)
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn our_team_scores(game: &mut Game, points: usize) {
        for _ in 0..points {
            assert!(game.our_team_won_rally());
        }
    }

    fn opponent_scores(game: &mut Game, points: usize) {
        for _ in 0..points {
            assert!(game.opponent_won_rally());
        }
    }

    fn side_out_to_opponent(game: &mut Game) {
        assert_eq!(game.serving_team(), Team::A);
        if game.server_number() == 1 {
            game.opponent_won_rally();
        }
        game.opponent_won_rally();
        assert_eq!(game.serving_team(), Team::B);
        assert_eq!(game.server_number(), 1);
    }

    #[test]
    fn initial_state_is_zero_zero_two() {
        let game = Game::new();
        assert_eq!(game.team_a_score(), 0);
        assert_eq!(game.team_b_score(), 0);
        assert_eq!(game.serving_team(), Team::A);
        assert_eq!(game.server_number(), 2);
        assert!(!game.is_game_over());
    }

    #[test]
    fn our_team_winning_while_serving_scores() {
        let mut game = Game::new();
        game.our_team_won_rally();
        assert_eq!((game.team_a_score(), game.team_b_score()), (1, 0));
        assert_eq!(game.serving_team(), Team::A);
        assert_eq!(game.server_number(), 2);
    }

    #[test]
    fn our_team_winning_against_opponent_server_one_moves_them_to_server_two() {
        let mut game = Game::new();
        side_out_to_opponent(&mut game);
        game.our_team_won_rally();
        assert_eq!(game.serving_team(), Team::B);
        assert_eq!(game.server_number(), 2);
        assert_eq!((game.team_a_score(), game.team_b_score()), (0, 0));
    }

    #[test]
    fn our_team_winning_against_opponent_server_two_causes_side_out() {
        let mut game = Game::new();
        side_out_to_opponent(&mut game);
        game.our_team_won_rally();
        game.our_team_won_rally();
        assert_eq!(game.serving_team(), Team::A);
        assert_eq!(game.server_number(), 1);
        assert_eq!((game.team_a_score(), game.team_b_score()), (0, 0));
    }

    #[test]
    fn opponent_winning_while_serving_scores() {
        let mut game = Game::new();
        side_out_to_opponent(&mut game);
        game.opponent_won_rally();
        assert_eq!((game.team_a_score(), game.team_b_score()), (0, 1));
        assert_eq!(game.serving_team(), Team::B);
        assert_eq!(game.server_number(), 1);
    }

    #[test]
    fn opponent_winning_against_our_server_one_moves_us_to_server_two() {
        let mut game = Game::new();
        side_out_to_opponent(&mut game);
        game.our_team_won_rally();
        game.our_team_won_rally();
        assert_eq!(game.serving_team(), Team::A);
        assert_eq!(game.server_number(), 1);

        game.opponent_won_rally();
        assert_eq!(game.serving_team(), Team::A);
        assert_eq!(game.server_number(), 2);
    }

    #[test]
    fn opponent_winning_against_our_server_two_causes_side_out() {
        let mut game = Game::new();
        game.opponent_won_rally();
        assert_eq!(game.serving_team(), Team::B);
        assert_eq!(game.server_number(), 1);
        assert_eq!((game.team_a_score(), game.team_b_score()), (0, 0));
    }

    #[test]
    fn initial_server_two_loss_is_immediate_side_out() {
        let mut game = Game::new();
        game.opponent_won_rally();
        assert_eq!(game.serving_team(), Team::B);
        assert_eq!(game.server_number(), 1);
    }

    #[test]
    fn undo_after_point_restores_score() {
        let mut game = Game::new();
        game.our_team_won_rally();
        assert!(game.undo());
        assert_eq!(game, Game::new());
    }

    #[test]
    fn undo_several_rallies_walks_back_one_state_at_a_time() {
        let mut game = Game::new();
        our_team_scores(&mut game, 3);

        assert!(game.undo());
        assert_eq!(game.team_a_score(), 2);
        assert!(game.undo());
        assert_eq!(game.team_a_score(), 1);
        assert!(game.undo());
        assert_eq!(game, Game::new());
        assert!(!game.undo());
    }

    #[test]
    fn undo_after_server_change_restores_server_one() {
        let mut game = Game::new();
        side_out_to_opponent(&mut game);
        game.our_team_won_rally();
        assert_eq!(game.server_number(), 2);
        assert!(game.undo());
        assert_eq!(game.serving_team(), Team::B);
        assert_eq!(game.server_number(), 1);
    }

    #[test]
    fn undo_after_side_out_restores_server_two() {
        let mut game = Game::new();
        game.opponent_won_rally();
        assert_eq!(game.serving_team(), Team::B);
        assert!(game.undo());
        assert_eq!(game, Game::new());
    }

    #[test]
    fn undo_with_empty_history_does_nothing() {
        let mut game = Game::new();
        assert!(!game.undo());
        assert_eq!(game, Game::new());
    }

    #[test]
    fn new_rally_after_undo_continues_from_restored_state() {
        let mut game = Game::new();
        our_team_scores(&mut game, 2);
        assert!(game.undo());
        assert_eq!(game.team_a_score(), 1);

        game.opponent_won_rally();
        assert_eq!((game.team_a_score(), game.team_b_score()), (1, 0));
        assert_eq!(game.serving_team(), Team::B);
        assert_eq!(game.server_number(), 1);

        assert!(game.undo());
        assert_eq!(game.team_a_score(), 1);
        assert_eq!(game.serving_team(), Team::A);
        assert_eq!(game.server_number(), 2);
        assert!(game.undo());
        assert_eq!(game, Game::new());
        assert!(!game.undo());
    }

    #[test]
    fn undo_history_keeps_only_the_last_ten_rallies() {
        let mut game = Game::new();
        our_team_scores(&mut game, 11);

        for expected_score in (1..=10).rev() {
            assert!(game.undo());
            assert_eq!(game.team_a_score(), expected_score);
        }
        assert!(!game.undo());
        assert_eq!(game.team_a_score(), 1);
    }

    #[test]
    fn game_over_blocks_rallies_and_undo_restores_winning_point() {
        let mut game = Game::new();
        our_team_scores(&mut game, 11);
        assert!(game.is_game_over());
        assert!(!game.opponent_won_rally());
        assert_eq!((game.team_a_score(), game.team_b_score()), (11, 0));

        assert!(game.undo());
        assert_eq!((game.team_a_score(), game.team_b_score()), (10, 0));
        assert!(!game.is_game_over());
    }

    #[test]
    fn continues_at_ten_ten_and_wins_twelve_ten() {
        let mut game = Game::new();
        our_team_scores(&mut game, 10);
        side_out_to_opponent(&mut game);
        opponent_scores(&mut game, 10);
        assert_eq!((game.team_a_score(), game.team_b_score()), (10, 10));
        assert!(!game.is_game_over());

        game.our_team_won_rally();
        game.our_team_won_rally();
        our_team_scores(&mut game, 2);
        assert_eq!((game.team_a_score(), game.team_b_score()), (12, 10));
        assert!(game.is_game_over());
    }

    #[test]
    fn reset_restores_initial_state() {
        let mut game = Game::new();
        our_team_scores(&mut game, 3);
        game.reset();
        assert_eq!(game, Game::new());
        assert!(!game.undo());
    }
}
