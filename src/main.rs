use is_executable::IsExecutable;
use std::env;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::Command;


fn find_executable(command: &str) -> Option<String> {
    match env::var("PATH") {
        Ok(paths) => {
            for path in env::split_paths(&paths) {
                let full_path = path.join(command);
                if full_path.is_executable() {
                    return Some(full_path.to_str()?.to_string());
                }
            }
        }
        _ => return None
    }
    return None;
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        let (mut cmd, mut args) = command.split_once(' ').unwrap_or((&command, ""));

        cmd = cmd.trim();
        args = args.trim();

        match cmd {
            "exit" => break,
            "echo" => println!("{}", args),
            "type" =>
                match args {
                    "echo" | "exit" | "type" => {
                        println!("{} is a shell builtin", args);
                    }
                    _ => {
                        match find_executable(args) {
                            Some(path) => println!("{} is {}", args, path),
                            None => println!("{}: not found", args)
                        }
                    }
                }
            _ => {
                match find_executable(cmd) {
                    Some(path) => {
                        let output = Command::new(cmd)
                            .arg(args)
                            .output();
                        match output {
                            Ok(res) => {
                                println!("{:?}", res);
                            }
                            Err(_) => {}
                        }
                    }
                    _ => ()
                }
            }
            _ => println!("{}: command not found", command.trim())
        }
    }
}
