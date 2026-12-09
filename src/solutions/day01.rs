use crate::solution::Solution;
use std::collections::HashMap;

pub struct Day01;

impl Solution for Day01 {
    fn part1(&self, input: &str) -> String {
        let mut appearances: HashMap<u32, u32> = HashMap::new();

        // Count the appearance of each id.
        for line in input.trim().split("\n") {
            let key = line.parse::<u32>().unwrap();
            let val = appearances.get(&key).unwrap_or(&0);
            appearances.insert(key, val + 1);
        }

        let mut sorted: Vec<(&u32, &u32)> = appearances.iter().collect();
        // Sort in decending order based on appearance count
        sorted.sort_by(|a, b| b.1.cmp(a.1));

        let mut prod: u32 = 1;
        // Multiply the top 3 most common ids together.
        sorted.iter().take(3).for_each(|a| prod *= a.0);

        return prod.to_string();
    }

    fn part2(&self, input: &str) -> String {
        let mut appearances: HashMap<u32, u32> = HashMap::new();

        // Count the appearance of each id.
        for line in input.trim().split("\n") {
            let key = line.parse::<u32>().unwrap();
            let val = appearances.get(&key).unwrap_or(&0);
            appearances.insert(key, val + 1);
        }

        let mut sorted: Vec<(&u32, &u32)> = appearances.iter().collect();
        // Sort in accending order based on appearance count
        sorted.sort_by(|a, b| a.1.cmp(b.1));

        let mut prod: u32 = 1;
        // Multiply the 3 least common ids together.
        sorted.iter().take(3).for_each(|a| prod *= a.0);

        return prod.to_string();
    }
}
