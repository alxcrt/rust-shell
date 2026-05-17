#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        let (cmd, args) = command.split_once(' ').unwrap();


        match cmd {
            "exit" => {
                break;
            }
            _ if cmd == "echo" => {
                println!("{}", args);
            }
            _ if cmd == "type " => {
                if matches!(args, "echo" | "exit" | "type") {
                    println!("{} is a shell builtin", args);
                } else {
                    println!("{}: not found", args)
                }
            }
            _ => {
                println!("{}: command not found", command.trim())
            }
        }
    }
}
