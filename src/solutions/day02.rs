use std::collections::HashMap;

use crate::solution::Solution;

pub struct Day02;

const COLORS: &str = "roygbv";

const COLORS_SIZE: usize = COLORS.len();

fn color_value(color: char) -> u32 {
    return COLORS.find(color).unwrap() as u32 + 1;
}

fn distance(a: u32, b: u32) -> u32 {
    if a < b {
        return b - a;
    } else if a > b {
        return (COLORS_SIZE as u32) - a + b;
    } else {
        //  a == b
        return COLORS_SIZE as u32;
    }
}

impl Solution for Day02 {
    fn part1(&self, input: &str) -> String {
        let mut count: u32 = 0;
        let mut current_val: u32 = color_value('r');

        for waypoint in input.trim().chars() {
            let next_val: u32 = color_value(waypoint);

            count += distance(current_val, next_val);

            current_val = next_val;
        }

        return count.to_string();
    }

    fn part2(&self, input: &str) -> String {
        let mut waypoint_occurances: HashMap<char, u32> = HashMap::new();

        input.trim().chars().for_each(|a| {
            waypoint_occurances.insert(a, waypoint_occurances.get(&a).unwrap_or(&0) + 1);
        });

        let mut count: u32 = 0;
        let mut current_val: u32 = color_value('r');

        while !waypoint_occurances.is_empty() {
            let mut waypoints_left: Vec<char> = waypoint_occurances.keys().copied().collect();
            waypoints_left.sort_by(|a, b| {
                distance(current_val, color_value(*a)).cmp(&distance(current_val, color_value(*b)))
            });

            let furthest_waypoint = *waypoints_left.last().unwrap();
            let furthest_waypoint_count = waypoint_occurances.remove(&furthest_waypoint).unwrap();

            count += distance(current_val, color_value(furthest_waypoint));
            count += COLORS_SIZE as u32 * (furthest_waypoint_count - 1);

            current_val = color_value(furthest_waypoint);
        }

        return count.to_string();
    }
}
