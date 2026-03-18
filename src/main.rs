mod game;
mod gallow;
mod utils;
mod config;

fn main() {
    // Get words
    let base = env!("CARGO_MANIFEST_DIR");

    let words_path = format!("{}/words/{}", base, config::WORDS_FILENAME);
    let words_str = utils::binary_to_string(&words_path);
    let words = words_str.split('\n').map(|w| w.to_string()).collect() 

    game::game_loop(&words);
}
