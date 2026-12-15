use std::{
    env,
    io::{Write, stdin, stdout},
    path::Path,
    process::Command,
};

pub mod lexer;
pub mod token;
fn main() {
    loop {
        print!("$> ");
        stdout().flush().unwrap();

        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        let mut parts = input.split_whitespace();
        let command = parts.next().unwrap();
        let args = parts;

        match command {
            "cd" => {
                let newdir = args.peekable().peek().map_or("/", |x| *x);
                let root = Path::new(newdir);
                if let Err(e) = env::set_current_dir(root) {
                    eprintln!("{}", e);
                }
            }
            "exit" => return,
            command => {
                let child = Command::new(command).args(args).spawn();

                match child {
                    Ok(mut child) => {
                        child.wait().unwrap();
                    }
                    Err(e) => eprintln!("{}", e),
                }
            }
        }
    }
}
