use std::{fs, io, path::Path};

use aoc_26::{Part, Solution, SolverConfig};

use crate::cli::Args;

mod cli;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");

        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::parse_from_env()?;

    let input = read_input(args.day)?;

    let config = read_config(&args);

    let solution = aoc_26::solve(args.day, &input, config)?;

    report_solution(solution, config);

    Ok(())
}

fn read_input(day: u8) -> Result<String, io::Error> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("aoc_input")
        .join(format!("{day:02}.txt"));

    fs::read_to_string(&path)
        .map_err(|e| io::Error::other(format!("could not read file {}: {e}", path.display())))
}

fn read_config(args: &Args) -> SolverConfig {
    let require_part_one = args.part.is_none_or(|p| p == Part::One);
    let require_part_two = args.part.is_none_or(|p| p == Part::Two);

    SolverConfig {
        require_part_one,
        require_part_two,
    }
}

fn report_solution(solution: Solution, settings: SolverConfig) {
    if settings.require_part_one && settings.require_part_two {
        println!(
            "{}, {}",
            solution.part_one.unwrap_or(String::from("N/A")),
            solution.part_two.unwrap_or(String::from("N/A"))
        );
    } else if settings.require_part_one {
        println!("{}", solution.part_one.unwrap_or(String::from("N/A")));
    } else if settings.require_part_two {
        println!("{}", solution.part_two.unwrap_or(String::from("N/A")));
    }
}
