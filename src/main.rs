use std::{collections::HashMap, io::{self, BufRead}};
use clap::Parser;
use clap_num::number_range;

fn valid_min_occurrences(s: &str) -> Result<u32, String> {
    number_range(s, 2, u32::MAX)
}

#[derive(Parser)]
struct Cli {
    #[arg(short, long, default_value_t = 2, value_parser=valid_min_occurrences)]
    min_occurrences: u32,
}

fn handle_next_line(found: &mut HashMap<String, u32>, line: String, args: &Cli) {
    // not using "let mut count = found.try_insert(line.clone(), 0).unwrap();" as it needed #![feature(map_try_insert)]
    if let Some(count) = found.get_mut(&line) {
        *count += 1;
        if *count == args.min_occurrences {
            println!("{}", line);
        }
    } else {
        found.insert(line.clone(), 1);
    }
}

fn main() {
    let args = Cli::parse();

    let stdin = io::stdin();
    let mut found = HashMap::new();
    for line in stdin.lock().lines() {
        handle_next_line(&mut found, line.unwrap(), &args);
    }
}
