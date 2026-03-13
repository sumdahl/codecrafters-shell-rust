#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    let mut command = String::new();

    loop {
        command.clear();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut command).unwrap();

        let command = command.trim();

        println!("{}: command not found", command);
    }
}
