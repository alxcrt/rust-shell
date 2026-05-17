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
                match arg {
                    "exit" => {
                        println!("exit is a shell builtin")
                    }
                    "echo" => {
                        println!("echo is a shell builtin")
                    }
                    "type" => {
                        println!("type is a shell builtin")
                    }
                    _ =>
                        println!("{}: command not found", arg)
                }
            }
            _ => {
                println!("{}: command not found", command.trim())
            }
        }
    }
}
