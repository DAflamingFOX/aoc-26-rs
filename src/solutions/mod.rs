pub mod day01;
pub mod day02;

use crate::solution::Solution;

pub fn get_solution(day: u32) -> Option<Box<dyn Solution>> {
    match day {
        1 => Some(Box::new(day01::Day01)),
        2 => Some(Box::new(day02::Day02)),
        _ => None,
    }
}
