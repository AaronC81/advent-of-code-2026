use crate::{
    aoc::Part,
    days::{day_1::day_1, day_2::day_2, day_3::day_3, day_4::day_4},
};

pub mod day_1;
pub mod day_2;
pub mod day_3;
pub mod day_4;

pub type DayFn = dyn Fn(&str, Part) -> Result<String, String>;

pub const DAYS: [&'static DayFn; 4] = [&day_1, &day_2, &day_3, &day_4];

pub fn get_day_fn(day_number: u32) -> Result<&'static DayFn, String> {
    let Ok(index): Result<usize, _> = (day_number - 1).try_into() else {
        return Err("invalid day number".to_owned());
    };

    match DAYS.get(index) {
        Some(day) => Ok(*day),
        None => Err("unsupported day number".to_owned()),
    }
}
