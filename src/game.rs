use crate::gallow::{print_gallow, MAX_ERRORS_ALLOWED};
use crate::utils;

use rand::prelude::*;

pub struct GameData {
    word: String,
    errors: u8,
    is_win: bool,
}

// Starts the game, ends when the user prompts not to continue.
pub fn game_loop(words: &Vec<String>) -> Vec<GameData> {
    let game_to_continue: bool = true;
    let mut rng = rand::rng();

    let mut games_data: Vec<GameData> = Vec::new();
    utils::handle_clear_screen();
    while game_to_continue {
        let mut curr_game = GameData {
            word: words[rng.random_range(0..words.len())].clone(),
            errors: 0,
            is_win: false,
        };
        game(&mut curr_game);
        games_data.push(curr_game);
        break;
    }
    games_data
}

// Game rules
pub fn game(stats: &mut GameData) -> () {
    let mut char_guessed = 0;
    let mut errors_made = 0;

    while char_guessed < stats.word.len() || errors_made <= MAX_ERRORS_ALLOWED {
        print_gallow(errors_made);
        print_input();
        break;
    }

    stats.errors = errors_made;
    stats.is_win = errors_made < MAX_ERRORS_ALLOWED { true } else { false };
}

fn print_input(word: &String, curr_idx: usize) {
    
}
