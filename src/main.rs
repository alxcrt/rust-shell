#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        let command = command.trim();


        match command {
            "exit" => {
                break;
            }
            _ if command.starts_with("echo ") => {
                println!("{}", &command[5..]);
            }
            _ if command.starts_with("type ") => {
                let arg = &command[5..];

                if arg == "exit" || arg == "echo" || arg == "type" {
                    println!("{} is a shell builtin", arg);
                } else {
                    println!("{}: not found", arg)
                }
            }
            _ => {
                println!("{}: command not found", command.trim())
            }
        }
    }
}
