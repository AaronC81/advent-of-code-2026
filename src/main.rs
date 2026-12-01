use std::error::Error;
use clap::Parser;

use crate::{aoc::{Part, read_input}, days::get_day_fn};

mod aoc;
mod days;

#[derive(Parser, Debug)]
#[command(version)]
struct Args {
    #[arg(short, long)]
    day: u32,

    #[arg(short, long)]
    part: Part,
}

fn main() -> Result<(), Box<dyn Error>> {
    let Args { day, part } = Args::parse();
    
    let func = get_day_fn(day)?;
    let input = read_input(day)?;
    let result = func(&input, part)?;

    println!("{result}");
    Ok(())
}
