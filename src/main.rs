use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    // Program's name takes up the first value at args[0]
    let file_path = &args[1];
    let input = fs::read_to_string(file_path).expect("Should have been able to read the file");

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
    println!("{prod}");

    prod = 1;
    // Multiply the 3 least common ids together.
    sorted.iter().rev().take(3).for_each(|a| prod *= a.0);
    println!("{prod}");
}
