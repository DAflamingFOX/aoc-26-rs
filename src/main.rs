mod solution;
mod solutions;

use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("Usage: cargo run -- <day> <part> <input>");
        std::process::exit(1);
    }

    let day: u32 = args[1].parse().expect("Invalid day");
    let part: u32 = args[2].parse().expect("Invalid part");
    let path = &args[3];

    let input = fs::read_to_string(path)
        .expect("Failed to read input file");

    let solution = solutions::get_solution(day)
        .expect("Day not implemented");

    let result = match part {
        1 => solution.part1(&input),
        2 => solution.part2(&input),
        _ => panic!("Invalid part"),
    };

    println!("Day {} - Part {}: {}", day, part, result);
}