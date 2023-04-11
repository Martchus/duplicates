use std::{collections::HashMap, io::{self, BufRead}};

fn main() {
    let stdin = io::stdin();
    let mut found = HashMap::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        // not using "let mut count = found.try_insert(line.clone(), 0).unwrap();" as it needed #![feature(map_try_insert)]
        if let Some(count) = found.get_mut(&line) {
            if *count == 1 {
                println!("{}", line);
            }
            *count += 1;
        } else {
            found.insert(line.clone(), 1);
        }
    }
}
