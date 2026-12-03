use aoc2026::{day_number_from_current_solution_file, get_lines};
use std::collections::HashMap;
use std::error::Error;

const EXAMPLE: bool = false;

fn calculate_steps(start_colour: char, target_colour: char) -> i32 {
    let mut steps = 0;

    // roygbv
    let initial_difference = match start_colour {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0,
    };
    steps -= initial_difference;

    let additional_steps = match target_colour {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0,
    };
    steps += additional_steps;

    if steps <= 0 {
        steps += 6;
    }

    steps
}

fn get_order(start_colour: char) -> Vec<char> {
    let pattern = match start_colour {
        'r' => "rvbgyo",
        'o' => "orvbgy",
        'y' => "yorvbg",
        'g' => "gyorvb",
        'b' => "bgyorv",
        'v' => "vbgyor",
        _ => "rvbgyo",
    };
    let mut order = Vec::new();
    for c in pattern.chars() {
        order.push(c);
    }
    order
}

fn main() -> Result<(), Box<dyn Error>> {
    let day = day_number_from_current_solution_file()?;
    let lines = get_lines(day, EXAMPLE)?;

    let mut total_steps = 0;
    let mut longest_total_steps = 0;

    for (i, program) in lines.iter().enumerate() {
        if EXAMPLE {
            println!("\n[{}] {} (len: {})", i + 1, program, program.len());
        }
        let mut start_colour = 'r';

        total_steps = 0;
        for (j, target_colour) in program.chars().enumerate() {
            if EXAMPLE {
                println!("  [{}] {}", j, target_colour);
            }
            total_steps += calculate_steps(start_colour, target_colour);
            start_colour = target_colour;
            if EXAMPLE {
                println!("     Current colour: {}", start_colour);
                println!("     Current total: {}", total_steps);
            }
        }
        if EXAMPLE {
            println!("[{}] Total: {}", i + 1, total_steps);
        }

        longest_total_steps = 0;

        let mut counts = HashMap::new();
        for colour in program.chars() {
            *counts.entry(colour).or_insert(0) += 1;
        }
        if EXAMPLE {
            println!("Init: {:?}", counts);
        }

        let mut next_colour: char;
        start_colour = 'r';
        while {
            let total_counts: i32 = counts.values().sum();
            total_counts > 0
        } {
            let order = get_order(start_colour);
            if EXAMPLE {
                println!("  [{}] Order: {:?}", start_colour, order);
            }
            for c in order {
                if counts.get(&c).is_some_and(|&v| v > 0) {
                    next_colour = c;
                    if EXAMPLE {
                        println!("    {}", next_colour);
                    }
                    longest_total_steps += calculate_steps(start_colour, next_colour);
                    start_colour = next_colour;
                    *counts.entry(c).or_insert(0) -= 1;
                    if EXAMPLE {
                        println!("    {:?}", counts);
                    }
                    break;
                }
            }
        }
        if EXAMPLE {
            println!("[{}] Longest Total: {}", i + 1, longest_total_steps);
        }
    }

    let result1 = total_steps;
    println!("\nQ1: {}", result1);
    let result2 = longest_total_steps;
    println!("Q2: {}", result2);
    Ok(())
}
