use aoc2026::{day_number_from_current_solution_file, get_lines_not_trimmed};
use std::{collections::HashSet, error::Error};

use itertools::Itertools;

const EXAMPLE: bool = false;

fn main() -> Result<(), Box<dyn Error>> {
    let day = day_number_from_current_solution_file()?;
    let lines = get_lines_not_trimmed(day, false, EXAMPLE)?;

    let mut list_of_maps = Vec::new();
    let mut current_map = Vec::new();
    let mut new_map = true;
    for line in lines {
        if line.is_empty() {
            list_of_maps.push(current_map);
            current_map = Vec::new();
            new_map = true;
        } else {
            current_map.push(line);
            new_map = false;
        }
    }
    if !new_map {
        list_of_maps.push(current_map);
    }

    if EXAMPLE {
        println!("{}", list_of_maps.len());
    }

    let mut list_of_mapsets = Vec::new();
    for map in list_of_maps {
        let mut current_map = HashSet::new();
        for (y, line) in map.iter().enumerate() {
            for (x, c) in line.chars().enumerate() {
                if c == '#' {
                    current_map.insert((x as i32, y as i32));
                }
            }
        }
        list_of_mapsets.push(current_map);
    }

    if EXAMPLE {
        println!();
    }
    let mut current_squares = HashSet::new();
    let mut current_squares_rotated: HashSet<[(i32, i32); 4]> = HashSet::new();
    for mapset in list_of_mapsets {
        if EXAMPLE {
            println!("{:?}", mapset.clone().iter().sorted().collect::<Vec<_>>());
        }
        current_squares = HashSet::new();
        current_squares_rotated = HashSet::new();
        for pair in mapset.iter().combinations(2) {
            let x0 = pair[0].0;
            let y0 = pair[0].1;

            let x1 = pair[1].0;
            let y1 = pair[1].1;

            // non-rotated logic
            if x0 != x1 && y0 != y1 {
            } else {
                let mut coords;

                if x0 == x1 {
                    let height = (y0 - y1).abs();
                    let x0_left = x0 - height;
                    let x1_left = x1 - height;

                    if mapset.contains(&(x0_left, y0)) && mapset.contains(&(x1_left, y1)) {
                        coords = [(x0_left, y0), (x1_left, y1), (x1, y1), (x0, y0)];
                        coords.sort();
                        current_squares.insert(coords);
                    }

                    let x0_right = x0 + height;
                    let x1_right = x1 + height;
                    if mapset.contains(&(x0_right, y0)) && mapset.contains(&(x1_right, y1)) {
                        coords = [(x0_right, y0), (x1_right, y1), (x1, y1), (x0, y0)];
                        coords.sort();
                        current_squares.insert(coords);
                    }
                } else {
                    let width = (x0 - x1).abs();

                    let y0_up = y0 + width;
                    let y1_up = y1 + width;

                    if mapset.contains(&(x0, y0_up)) && mapset.contains(&(x1, y1_up)) {
                        coords = [(x0, y0_up), (x1, y1_up), (x1, y1), (x0, y0)];
                        coords.sort();
                        current_squares.insert(coords);
                    }

                    let y0_down = y0 - width;
                    let y1_down = y1 - width;

                    if mapset.contains(&(x0, y0_down)) && mapset.contains(&(x1, y1_down)) {
                        coords = [(x0, y0_down), (x1, y1_down), (x1, y1), (x0, y0)];
                        coords.sort();
                        current_squares.insert(coords);
                    }
                }
            }

            // rotated logic
            let horizontal = x1 - x0;
            let vertical = y1 - y0;
            if EXAMPLE {
                println!("\nPair: {:?} Hor: {} Ver: {}", pair, horizontal, vertical);
            }

            let x2 = x1 - vertical;
            let y2 = y1 + horizontal;
            let x3 = x2 - horizontal;
            let y3 = y2 - vertical;
            if mapset.contains(&(x2, y2)) && mapset.contains(&(x3, y3)) {
                let mut coords = [(x0, y0), (x1, y1), (x2, y2), (x3, y3)];
                coords.sort();
                if EXAMPLE {
                    println!("Coords 1: {:?}", coords);
                }
                current_squares_rotated.insert(coords);
            }
        }

        if EXAMPLE {
            println!("Total Squares (non-rotated): {}", current_squares.len());
            println!(
                "    Total Squares (rotated): {}\n",
                current_squares_rotated.len()
            );
        }
    }

    let result1 = current_squares.len();
    println!("\nQ1: {}", result1);
    let result2 = current_squares_rotated.len();
    println!("Q2: {}", result2);

    Ok(())
}
