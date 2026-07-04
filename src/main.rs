// Copyright © 2026 rida-hdj <https://github.com/rida-hdj>

use owo_colors::OwoColorize;
use std::io::Write;
use std::io::{self};

mod commands;
mod os;

fn main() {
    if os::os_authenticator() {
        // ask user about his decide
        // update repos
        let repos_update = String::from("Update nixos repos? [Y/n]: ");
        print!("{}", repos_update.white());
        std::io::stdout().flush().unwrap(); //fix print! problem
        let repos_decide = take_input();
        // rebuild nixos
        let nixos_rebuild = String::from("Rebuild nixos? [Y/n]: ");
        print!("{}", nixos_rebuild.white());
        std::io::stdout().flush().unwrap();
        let rebuild_decide = take_input();
        // clean garbage
        let nixos_clean = String::from("Clean garbage? [Y/n]: ");
        print!("{}", nixos_clean.white());
        std::io::stdout().flush().unwrap();
        let clean_decide = take_input();
        // execute function depend on user choice
        if repos_decide {
            commands::repos();
        }

        if rebuild_decide {
            commands::rebuild();
        }

        if clean_decide {
            commands::clean_all();
        }
    } else {
        println!("this is not nixos");
        std::process::exit(0)
    }
}

// take input as boolean
pub fn take_input() -> bool {
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim().to_lowercase();

        match input.as_str() {
            "yes" | "y" | "1" => return true,
            "no" | "n" | "0" => return false,
            _ => {
                println!("Invalid input. Please enter yes/no");
                print!("> ");
                std::io::stdout().flush().unwrap();
                continue;
            }
        };
    }
}

// print status ( done / failed )
pub fn print_status(status: std::process::ExitStatus) {
    if status.success() {
        println!("{}", "done".green());
    } else {
        println!("{}", "failed".red());
    }
}
