pub mod day01;

use crate::solution::Solution;

pub fn get_solution(day: u32) -> Option<Box<dyn Solution>> {
    match day {
        1 => Some(Box::new(day01::Day01)),
        _ => None,
    }
}