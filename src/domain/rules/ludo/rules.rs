use serde::{Deserialize, Serialize};

use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::GameStatus;

use super::board::{is_safe_square, LudoColor, LudoMove, LudoPlayer, TokenPosition};

/// The Ludo game state machine (2-player duel version).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LudoGame {
    pub players: [LudoPlayer; 2],
    pub current_player: usize, // 0 or 1
    pub status: GameStatus,
    pub last_dice_roll: Option<u8>,
    pub move_history: Vec<String>,
    pub consecutive_sixes: u8,
}

impl LudoGame {
    /// Create a new 2-player Ludo game (Red vs Blue).
    pub fn new() -> Self {
        Self {
            players: [
                LudoPlayer::new(LudoColor::Red),
                LudoPlayer::new(LudoColor::Blue),
            ],
            current_player: 0,
            status: GameStatus::InProgress,
            last_dice_roll: None,
            move_history: Vec::new(),
            consecutive_sixes: 0,
        }
    }

    pub fn turn_color(&self) -> LudoColor {
        self.players[self.current_player].color
    }

    /// Roll the dice using proper randomness.
    pub fn roll_dice(&mut self) -> u8 {
        use std::time::{SystemTime, UNIX_EPOCH};
        /*let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let roll = (seed % 6) as u8 + 1;
        */

        use rand::Rng;
        let roll = rand::thread_rng().gen_range(1..=6);
        self.last_dice_roll = Some(roll);
        roll
    }

    /// Set the dice roll (for testing or server-controlled rolls).
    pub fn set_dice_roll(&mut self, value: u8) {
        self.last_dice_roll = Some(value.clamp(1, 6));
    }

    /// Get all legal moves for the current player given the last dice roll.
    pub fn legal_moves(&self) -> Vec<LudoMove> {
        if self.status.is_terminal() {
            return vec![];
        }

        let dice = match self.last_dice_roll {
            Some(d) => d,
            None => return vec![],
        };

        let player = &self.players[self.current_player];
        let mut moves = Vec::new();

        for i in 0..4 {
            match player.tokens[i] {
                TokenPosition::Yard => {
                    // Can only leave yard on a 6
                    if dice == 6 {
                        moves.push(LudoMove::new(i, dice));
                    }
                }
                TokenPosition::Track(pos) => {
                    let new_pos = self.advance_track(player.color, pos, dice);
                    if new_pos.is_some() {
                        moves.push(LudoMove::new(i, dice));
                    }
                }
                TokenPosition::HomeStretch(pos) => {
                    let target = pos + dice;
                    // Can only move if exact or less than 6 (home)
                    if target <= 5 {
                        moves.push(LudoMove::new(i, dice));
                    }
                    // Exact 5 = reach home
                }
                TokenPosition::Home => {
                    // Already home, can't move
                }
            }
        }

        moves
    }

    /// Validate a move.
    pub fn validate_move(&self, mv: &LudoMove) -> LudusResult<()> {
        if self.status.is_terminal() {
            return Err(LudusError::GameAlreadyFinished);
        }
        if self.last_dice_roll.is_none() {
            return Err(LudusError::InvalidMove("Roll the dice first".to_string()));
        }

        let legal = self.legal_moves();
        if !legal.contains(mv) {
            return Err(LudusError::InvalidMove(format!(
                "Illegal move: {}",
                mv.to_notation()
            )));
        }

        Ok(())
    }

    /// Apply a move after dice roll.
    pub fn make_move(&mut self, mv: &LudoMove) -> LudusResult<String> {
        self.validate_move(mv)?;

        let dice = self.last_dice_roll.unwrap();
        let player_idx = self.current_player;
        let player_color = self.players[player_idx].color;
        let token_pos = self.players[player_idx].tokens[mv.token_index];

        let notation;

        match token_pos {
            TokenPosition::Yard => {
                // Enter the board at start position
                let start = player_color.start_position();

                // Check for capture at start position
                self.capture_at(player_idx, start);

                self.players[player_idx].tokens[mv.token_index] = TokenPosition::Track(start);
                notation = format!("T{} enters at {}", mv.token_index + 1, start);
            }
            TokenPosition::Track(pos) => {
                match self.advance_track(player_color, pos, dice) {
                    Some(TokenPosition::Track(new_pos)) => {
                        // Check for capture
                        self.capture_at(player_idx, new_pos);
                        self.players[player_idx].tokens[mv.token_index] =
                            TokenPosition::Track(new_pos);
                        notation = format!("T{}: {} → {}", mv.token_index + 1, pos, new_pos);
                    }
                    Some(TokenPosition::HomeStretch(h_pos)) => {
                        self.players[player_idx].tokens[mv.token_index] =
                            TokenPosition::HomeStretch(h_pos);
                        notation = format!("T{}: {} → H{}", mv.token_index + 1, pos, h_pos);
                    }
                    Some(TokenPosition::Home) => {
                        self.players[player_idx].tokens[mv.token_index] = TokenPosition::Home;
                        notation = format!("T{}: {} → Home!", mv.token_index + 1, pos);
                    }
                    _ => {
                        return Err(LudusError::InvalidMove("Invalid advance".to_string()));
                    }
                }
            }
            TokenPosition::HomeStretch(pos) => {
                let new_pos = pos + dice;
                if new_pos == 5 {
                    self.players[player_idx].tokens[mv.token_index] = TokenPosition::Home;
                    notation = format!("T{}: H{} → Home!", mv.token_index + 1, pos);
                } else if new_pos < 5 {
                    self.players[player_idx].tokens[mv.token_index] =
                        TokenPosition::HomeStretch(new_pos);
                    notation = format!("T{}: H{} → H{}", mv.token_index + 1, pos, new_pos);
                } else {
                    return Err(LudusError::InvalidMove("Overshoot".to_string()));
                }
            }
            TokenPosition::Home => {
                return Err(LudusError::InvalidMove("Token already home".to_string()));
            }
        }

        self.move_history.push(notation.clone());

        // Handle consecutive sixes and turn switching
        if dice == 6 {
            self.consecutive_sixes += 1;
            if self.consecutive_sixes >= 3 {
                // Three consecutive sixes: forfeit turn
                self.consecutive_sixes = 0;
                self.next_turn();
            }
            // Otherwise, rolling a 6 grants another turn (don't switch)
        } else {
            self.consecutive_sixes = 0;
            self.next_turn();
        }

        self.last_dice_roll = None;

        // Check for win
        self.update_status();

        Ok(notation)
    }

    /// Advance a token on the track, handling wrapping and home entry.
    fn advance_track(&self, color: LudoColor, current_pos: u8, steps: u8) -> Option<TokenPosition> {
        let home_entry = color.home_entry();

        // Calculate how many steps until home entry
        let steps_to_home = if current_pos <= home_entry {
            home_entry - current_pos
        } else {
            52 - current_pos + home_entry
        };

        if steps as u8 <= steps_to_home {
            // Still on the track
            let new_pos = (current_pos + steps) % 52;
            Some(TokenPosition::Track(new_pos))
        } else {
            // Entering home stretch
            let home_steps = steps as u8 - steps_to_home - 1;
            if home_steps > 5 {
                None // Overshoot
            } else if home_steps == 5 {
                Some(TokenPosition::Home) // Exact home
            } else {
                Some(TokenPosition::HomeStretch(home_steps))
            }
        }
    }

    /// Capture an opponent's token at the given track position (if not safe).
    fn capture_at(&mut self, moving_player: usize, pos: u8) {
        if is_safe_square(pos) {
            return; // Can't capture on safe squares
        }

        let opponent = 1 - moving_player;
        for i in 0..4 {
            if let TokenPosition::Track(opp_pos) = self.players[opponent].tokens[i] {
                if opp_pos == pos {
                    // Send opponent's token back to yard
                    self.players[opponent].tokens[i] = TokenPosition::Yard;
                }
            }
        }
    }

    /// Switch to the next player.
    fn next_turn(&mut self) {
        self.current_player = 1 - self.current_player;
    }

    /// Check for win condition.
    fn update_status(&mut self) {
        for player in &self.players {
            if player.all_home() {
                self.status = GameStatus::Checkmate; // Using as "Win"
                return;
            }
        }
        self.status = GameStatus::InProgress;
    }

    /// Resign the game.
    pub fn resign(&mut self) {
        self.status = GameStatus::Resigned;
    }

    /// Skip turn if no legal moves available.
    pub fn skip_turn(&mut self) {
        self.consecutive_sixes = 0;
        self.last_dice_roll = None;
        self.next_turn();
    }
}

impl Default for LudoGame {
    fn default() -> Self {
        Self::new()
    }
}

/// Implement the GameEngine trait for LudoGame.
impl super::super::game_engine::GameEngine for LudoGame {
    type Move = LudoMove;

    fn validate_move(&self, mv: &LudoMove) -> LudusResult<()> {
        self.validate_move(mv)
    }

    fn apply_move(&mut self, mv: &LudoMove) -> LudusResult<String> {
        self.make_move(mv)
    }

    fn status(&self) -> GameStatus {
        self.status
    }

    fn current_turn(&self) -> u8 {
        self.current_player as u8
    }

    fn legal_moves(&self) -> Vec<LudoMove> {
        self.legal_moves()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_game() {
        let game = LudoGame::new();
        assert_eq!(game.status, GameStatus::InProgress);
        assert_eq!(game.current_player, 0);
        // All tokens in yard
        for player in &game.players {
            assert_eq!(player.tokens_in_yard(), 4);
        }
    }

    #[test]
    fn test_no_moves_without_dice() {
        let game = LudoGame::new();
        assert!(game.legal_moves().is_empty());
    }

    #[test]
    fn test_need_six_to_enter() {
        let mut game = LudoGame::new();

        // Roll a 3: no tokens can move (all in yard, need 6)
        game.set_dice_roll(3);
        assert!(game.legal_moves().is_empty());

        // Roll a 6: can enter
        game.set_dice_roll(6);
        let moves = game.legal_moves();
        assert!(!moves.is_empty());
    }

    #[test]
    fn test_enter_board() {
        let mut game = LudoGame::new();

        game.set_dice_roll(6);
        let moves = game.legal_moves();
        let mv = moves[0].clone();

        game.make_move(&mv).unwrap();

        // Token should be at Red's start position (0)
        let player = &game.players[0];
        assert_eq!(player.tokens[mv.token_index], TokenPosition::Track(0));
    }

    #[test]
    fn test_six_gives_extra_turn() {
        let mut game = LudoGame::new();

        // Roll 6, player 0 enters
        game.set_dice_roll(6);
        let mv = game.legal_moves()[0].clone();
        game.make_move(&mv).unwrap();

        // After rolling 6, it's still player 0's turn (extra turn)
        assert_eq!(game.current_player, 0);
    }

    #[test]
    fn test_capture() {
        let mut game = LudoGame::new();

        // Set up: Red token at position 12, Blue token at position 15
        // Position 15 is NOT a safe square, so capture is allowed
        game.players[0].tokens[0] = TokenPosition::Track(12);
        game.players[1].tokens[0] = TokenPosition::Track(15);

        game.current_player = 0;
        game.set_dice_roll(3); // Move Red from 12 to 15

        let moves = game.legal_moves();
        let mv = moves.iter().find(|m| m.token_index == 0).unwrap().clone();
        game.make_move(&mv).unwrap();

        // Blue's token should be sent back to yard
        assert_eq!(game.players[1].tokens[0], TokenPosition::Yard);
    }

    #[test]
    fn test_safe_square_no_capture() {
        let mut game = LudoGame::new();

        // Position 8 is a safe square
        game.players[0].tokens[0] = TokenPosition::Track(5);
        game.players[1].tokens[0] = TokenPosition::Track(8);

        game.current_player = 0;
        game.set_dice_roll(3); // Move Red from 5 to 8

        let moves = game.legal_moves();
        let mv = moves.iter().find(|m| m.token_index == 0).unwrap().clone();
        game.make_move(&mv).unwrap();

        // Blue's token should NOT be captured (safe square)
        assert_eq!(game.players[1].tokens[0], TokenPosition::Track(8));
    }
}
