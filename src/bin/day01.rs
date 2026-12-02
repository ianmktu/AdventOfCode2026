use aoc2026::{day_number_from_current_solution_file, get_lines};
use std::collections::HashMap;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let example = false;
    let day = day_number_from_current_solution_file()?;
    let lines = get_lines(day, example)?;

    let mut numbers = Vec::new();
    for line in &lines {
        let number = line.parse::<i32>()?;
        numbers.push(number);
    }

    let mut counts = HashMap::new();

    for number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }
    if example {
        println!("Dict size: {}", counts.len());
        println!("Counts: {:?}", counts);
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_unstable_by(|a, b| b.1.cmp(a.1));
    if example {
        println!("Sorted tuples: {:?}", sorted);
    }

    let result1: i32 = sorted.iter().take(3).map(|e| *e.0).product();
    println!("Q1: {}", result1);

    sorted.reverse();
    let result2: i32 = sorted.iter().take(3).map(|e| *e.0).product();
    println!("Q2: {}", result2);
    Ok(())
}
