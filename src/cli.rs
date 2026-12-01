use aoc_26::Part;
use clap::Parser;

#[derive(Parser)]
struct ArgsParser {
    #[arg(help = "Day to solve", value_parser = clap::value_parser!(u8).range(1..=12))]
    day: u8,
    #[arg(long, help="Part to solve (1|2)", value_name = "PART", value_parser = clap::value_parser!(u8).range(1..=2))]
    part: Option<u8>,
}

pub struct Args {
    pub day: u8,
    pub part: Option<Part>,
}

pub fn parse_from_env() -> Result<Args, clap::Error> {
    let raw_cli = ArgsParser::try_parse()?;

    let part = raw_cli.part.map(|p| match p {
        1 => Part::One,
        2 => Part::Two,
        _ => unreachable!("value parser restricts part to 1..=2"),
    });

    Ok(Args {
        day: raw_cli.day,
        part,
    })
}
