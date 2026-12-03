use std::error::Error;
use std::num::ParseIntError;
use std::panic::Location;
use std::path::Path;
use std::{env, fs, io};

pub fn read_file(path: impl AsRef<Path>, trim: bool) -> io::Result<Vec<String>> {
    let contents = fs::read_to_string(path)?;
    if trim {
        Ok(contents
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect())
    } else {
        Ok(contents
            .lines()
            .map(str::trim)
            .map(str::to_owned)
            .collect())
    }
}

#[track_caller]
pub fn day_number_from_current_solution_file() -> Result<i32, ParseIntError> {
    let caller_file = Location::caller().file();
    let filename = Path::new(caller_file)
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap();
    let day_str = filename.get(3..).unwrap_or("");
    let day = day_str.parse::<i32>()?;
    Ok(day)
}

pub fn get_lines_not_trimmed(
    day: i32,
    trim: bool,
    example: bool,
) -> Result<Vec<String>, Box<dyn Error>> {
    let filename = if example {
        format!("day{:02}.example.txt", day)
    } else {
        format!("day{:02}.txt", day)
    };

    let current_dir = env::current_dir()?;
    if example {
        println!("Current Directory: {}", current_dir.to_string_lossy());
    }

    let path = current_dir.join("inputs").join(filename);
    if example {
        println!("Path: {}", path.to_string_lossy());
    }

    let lines = read_file(path, trim)?;
    if example {
        println!("No. lines: {}", lines.len());
    }
    Ok(lines)
}

pub fn get_lines(day: i32, example: bool) -> Result<Vec<String>, Box<dyn Error>> {
    get_lines_not_trimmed(day, true, example)
}
