use std::{
    cmp::{max, min},
    str::FromStr,
};

use crate::aoc::Part;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl FromStr for Colour {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(Colour::Red),
            "o" => Ok(Colour::Orange),
            "y" => Ok(Colour::Yellow),
            "g" => Ok(Colour::Green),
            "b" => Ok(Colour::Blue),
            "v" => Ok(Colour::Violet),
            _ => Err(format!("unknown colour {s}")),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Barcode {
    items: Vec<BarcodeItem>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum BarcodeItem {
    Colour(Colour),
    Unknown,
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct PrinterInstructions {
    items: Vec<Colour>,
}

impl FromStr for BarcodeItem {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "?" => Ok(BarcodeItem::Unknown),
            c => {
                let colour = c.parse()?;
                Ok(BarcodeItem::Colour(colour))
            }
        }
    }
}

pub fn day_4(input: &str, part: Part) -> Result<String, String> {
    let barcodes: Vec<Barcode> = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| c.to_string().parse())
                .collect::<Result<Vec<BarcodeItem>, _>>()
                .map(|items| Barcode { items })
        })
        .collect::<Result<Vec<_>, _>>()?;

    match part {
        Part::PartOne => {
            let instructions = barcodes
                .iter()
                .map(find_instructions_for_barcode)
                .collect::<Vec<_>>();

            let total_instruction_count: usize =
                instructions.iter().map(|instrs| instrs.items.len()).sum();
            Ok(total_instruction_count.to_string())
        }

        Part::PartTwo => {
            let big_barcode = Barcode {
                items: barcodes
                    .iter()
                    .flat_map(|barcode| barcode.items.clone())
                    .collect(),
            };

            let instructions = find_instructions_for_barcode(&big_barcode);
            Ok(instructions.items.len().to_string())
        }
    }
}

fn find_instructions_for_barcode(barcode: &Barcode) -> PrinterInstructions {
    for length in 1..=barcode.items.len() {
        if let Some(instrs) = try_instruction_prefix_for_barcode(barcode, length) {
            return instrs;
        }
    }

    panic!("no working instruction prefix for {barcode:?}")
}

fn try_instruction_prefix_for_barcode(
    barcode: &Barcode,
    length: usize,
) -> Option<PrinterInstructions> {
    let mut instructions = barcode.items[0..length].to_vec();

    let mut pattern_check_start = length;
    while pattern_check_start < barcode.items.len() {
        let mut pattern_check_against = barcode.items
            [pattern_check_start..min(pattern_check_start + length, barcode.items.len())]
            .to_vec();

        // If the pattern is too short, pad with unknowns
        while pattern_check_against.len() < length {
            pattern_check_against.push(BarcodeItem::Unknown);
        }

        for (instr_item, check_item) in instructions.iter_mut().zip(pattern_check_against) {
            match (*instr_item, check_item) {
                // OK, no changes
                (BarcodeItem::Colour(c1), BarcodeItem::Colour(c2)) if c1 == c2 => {}
                (_, BarcodeItem::Unknown) => {}

                // OK, but we bind an unknown to a specific colour
                (BarcodeItem::Unknown, BarcodeItem::Colour(c)) => {
                    *instr_item = BarcodeItem::Colour(c);
                }

                // Not OK, two conflicting colours
                (BarcodeItem::Colour(_), BarcodeItem::Colour(_)) => {
                    return None;
                }
            }
        }

        pattern_check_start += length;
    }

    // If any fields are still unknown, just assign a random colour
    Some(PrinterInstructions {
        items: instructions
            .into_iter()
            .map(|instr| match instr {
                BarcodeItem::Colour(c) => c,
                BarcodeItem::Unknown => Colour::Red,
            })
            .collect(),
    })
}
