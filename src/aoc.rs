use std::{fs::read_to_string, io, path::PathBuf, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    PartOne,
    PartTwo,
}

impl FromStr for Part {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "1" => Ok(Part::PartOne),
            "2" => Ok(Part::PartTwo),
            _ => Err("unknown part".to_owned())
        }
    }
}

pub fn read_input(day_number: u32) -> io::Result<String> {
    let input_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day_{day_number}.txt"));

    read_to_string(input_path)
}
