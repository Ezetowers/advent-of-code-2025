use log::*;
use std::error::Error;
use std::io::{BufRead, BufReader};

use advent_of_code_2025::common;

/*---------------------------------------------------------------------------*/
fn solve(line: &str) -> u64 {
    let line = line.trim();
    if line.len() < 12 {
        return 0;
    }

    let mut stack: Vec<char> = Vec::new();
    let mut removals = line.len() - 12;

    trace!("{}", line);
    for c in line.chars() {
        while removals > 0 && !stack.is_empty() && *stack.last().unwrap() < c {
            trace!("  Removed: {}", stack.pop().unwrap());
            removals -= 1;
        }
        stack.push(c);
        trace!("Line: {} - char: {} - stack: {:?}", line, c, stack);
    }

    // If we still need to remove digits, remove them from the end
    while removals > 0 && !stack.is_empty() {
        stack.pop();
        removals -= 1;
    }

    // The result is the first 12 digits of the stack (in case stack grew larger than 12)
    // Though the loop above should handle it if we only care about the first 12
    // actually, if we have leftover digits in stack, we take the first 12.
    // Wait, the stack might have more than 12 digits if removals reached 0.
    // The number of digits we want is exactly 12.
    let result_str: String = stack.iter().take(12).collect();
    result_str.parse::<u64>().unwrap_or(0)
}

/*---------------------------------------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let _log2 = common::setup_logger();
    let reader = BufReader::new(common::setup_input()?);
    let mut total = 0;

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        trace!("Line: {}", line);

        let joltage = solve(&line);

        debug!("Battery: {} - Joltage: {}", line, joltage);
        total += joltage;
    }

    info!("Day 3 - Exercise 2. Result: {}", total);
    Ok(())
}
