use ferris_says::say;
use std::io::{BufWriter, stdout};

fn main() {
    let _stdout = stdout();
    let _message = String::from("Hello fellow Rustaceans!");
    let width = _message.chars().count();
    let mut writer = BufWriter::new(_stdout.lock());

    say(&_message, width, &mut writer).unwrap()
}
