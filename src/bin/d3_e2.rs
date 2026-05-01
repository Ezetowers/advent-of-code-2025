use log::*;
use std::error::Error;
use std::io::{BufRead, BufReader};

use advent_of_code_2025::common;

/*---------------------------------------------------------------------------*/
// Finds the lexicographically largest subsequence of length (total_length - removal_count)
fn find_max_joltage(battery: &str, removal_count: usize) -> u64 {
    let l = battery.len();
    // The target length of the subsequence
    let target_length = l.saturating_sub(removal_count); 

    if target_length == 0 {
        return 0;
    }
    
    let chars: Vec<char> = battery.chars().collect();
    let mut stack: Vec<char> = Vec::new();
    let mut removed_count = 0;

    for i in 0..l {
        let current_char = chars[i];
        
        // Pop if we can improve the number's prefix by removing a smaller character,
        // and we still have removals allowed.
        while stack.len() > 0 && removed_count < removal_count && current_char > stack[stack.len() - 1] {
            stack.pop();
            removed_count += 1;
        }
        
        stack.push(current_char);
    }
    
    // If we still have removals left (i.e., the string was non-decreasing), 
    // we must remove the last elements to meet the exact length requirement.
    while stack.len() > target_length {
        stack.pop();
    }

    // Step 2: Reconstruct the number u64
    let joltage_str: String = stack.iter().collect();
    joltage_str.parse::<u64>().unwrap_or(0)
}

/*---------------------------------------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let _log2 = common::setup_logger();
    // The input path reads the batteries from the file.
    let reader = BufReader::new(common::setup_input()?);
    let mut total = 0;

    for line in reader.lines() {
        let line = line?;
        trace!("Line: {}", line);

        // We must remove exactly 3 digits (the removal count for this puzzle)
        let joltage = find_max_joltage(&line, 3);
        total += joltage;
    }

    info!("Day 3 - Exercise 2. Result: {}", total);
    Ok(())
}