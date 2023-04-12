use std::{collections::HashMap, io::{self, BufRead, Write}};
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

fn handle_next_line(output: &mut dyn Write, found: &mut HashMap<String, u32>, line: String, args: &Cli) {
    // not using "let mut count = found.try_insert(line.clone(), 0).unwrap();" as it needed #![feature(map_try_insert)]
    if let Some(count) = found.get_mut(&line) {
        *count += 1;
        if *count == args.min_occurrences {
            write!(output, "{}\n", line).unwrap();
        }
    } else {
        found.insert(line.clone(), 1);
    }
}

fn read_lines(output: &mut dyn Write, input: &mut dyn BufRead, args: &Cli) {
    let mut found = HashMap::new();
    for line in input.lines() {
        handle_next_line(output, &mut found, line.unwrap(), &args);
    }
}

fn main() {
    read_lines(&mut io::stdout().lock(), &mut io::stdin().lock(), &Cli::parse());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Cursor, Seek, SeekFrom};

    fn test_read_lines(expected: &[u8], input_data: &[u8], args: &Cli) {
        let mut input = Cursor::new(Vec::new());
        let mut output = Cursor::new(Vec::new());

        // write some test data
        input.write_all(&input_data).unwrap();
        input.seek(SeekFrom::Start(0)).unwrap();

        // read the test data
        read_lines(&mut output, &mut input, &args);

        // check the output
        let mut result = Vec::new();
        output.seek(SeekFrom::Start(0)).unwrap();
        output.read_to_end(&mut result).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_read_lines_one_match_1() {
        test_read_lines(b"foo\n", b"foo\nbar\nfoo\nfoo", &Cli{ min_occurrences: 2 });
    }
    #[test]
    fn test_read_lines_one_match_2() {
        test_read_lines(b"foo\n", b"foo\nbar\nfoo\nfoo", &Cli{ min_occurrences: 3 });
    }
    #[test]
    fn test_read_lines_no_match() {
        test_read_lines(b"", b"foo\nbar\nfoo\nfoo", &Cli{ min_occurrences: 4 });
    }
    #[test]
    fn test_read_lines_two_matches() {
        test_read_lines(b"bar\nfoo\n", b"foo\nbar\nbar\nfoo\nfoo", &Cli{ min_occurrences: 2 });
    }
}
