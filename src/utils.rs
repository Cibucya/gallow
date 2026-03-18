use std::fs;
use crate::config;

pub fn handle_clear_screen() {
    if config::USE_CLEAR_SCREEN {
        clear_screen();
    } else {
        println!("\n");
    }
}

pub fn clear_screen() {
    print!("{}[2J", 27 as char);
    // print!("{esc}[2J{esc}[1;1H", esc = 27 as char);
}

pub fn binary_to_string(path: &str) -> String {
    let mut data: Vec<u8> = fs::read(path)
        .expect("Failed to read binary file");

    if data.last() == Some(&b'\n') {
        data.pop();
    }

    String::from_utf8(data).expect("File is not a valid UTF-8")
}
