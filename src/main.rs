use std::{io::stdin, str::FromStr};

use clap::Parser;
use simeq::{Equation, solver::LinearSystem};

#[derive(Debug, clap::Parser)]
struct Args {
    #[arg(long, short)]
    show_details: bool,
}

fn main() {
    let Args { show_details } = Args::parse();

    let mut equations = Vec::new();

    let mut buf = String::new();

    loop {
        let bytes_read = stdin().read_line(&mut buf).expect("Failed to read line");

        if bytes_read == 0 || buf.trim().is_empty() {
            break;
        }

        for line in buf.lines() {
            match Equation::from_str(line.trim()) {
                Ok(eq) => equations.push(eq),
                Err(err_msg) => println!("Parse error: {err_msg}"),
            }
        }

        buf.clear();
    }

    let mut linear_system = LinearSystem::from_equation_vec(equations);

    if show_details {
        println!("Linear system:\n{}", linear_system);
    }

    linear_system.row_echelon_form();

    if show_details {
        println!("Row Echelon Form Linear system:\n{}", linear_system);
    }

    linear_system.reduced_row_echelon_form();

    if show_details {
        println!("Reduced Row Echelon Form Linear system:\n{}", linear_system);
    }

    let solution = linear_system.solve();

    println!("Solution\n{solution}")
}
