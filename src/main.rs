use anyhow::{Context, bail};
use clap::Parser;
use std::{fs, path::PathBuf};

mod days;

use days::Day;

#[derive(Debug, Parser)]
#[command(version, about = "Run Advent of Code 2026 solutions")]
struct Args {
    /// Day to run (1-25)
    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,

    /// Part to run
    #[arg(value_parser = clap::value_parser!(u8).range(0..=2))]
    part: u8,

    /// Input file; defaults to inputs/dayXX.txt
    #[arg(short, long, value_name = "FILE")]
    input: Option<PathBuf>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let input_path = match args.part {
        0 => args
            .input
            .as_ref()
            .cloned()
            .unwrap_or_else(|| PathBuf::from(format!("examples/day{:02}.txt", args.day))),
        1 | 2 => args
            .input
            .as_ref()
            .cloned()
            .unwrap_or_else(|| PathBuf::from(format!("inputs/day{:02}.txt", args.day))),
        _ => unreachable!("clap restricts part to 0, 1, or 2"),
    };

    let input = fs::read_to_string(&input_path)
        .with_context(|| format!("could not read input file `{}`", input_path.display()))?;

    let day: Box<dyn Day> = match args.day {
        1 => Box::new(days::day01::Day01),
        _ => bail!("day {} is not implemented yet", args.day),
    };

    let answer = match args.part {
        0 => day.example(&input),
        1 => day.part_one(&input),
        2 => day.part_two(&input),
        _ => unreachable!("clap restricts part to 1 or 2"),
    };

    println!("{answer}");
    Ok(())
}
