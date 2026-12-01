use num::Integer;

use crate::adventofcode::AdventOfCode;

pub struct Day;

impl AdventOfCode for Day {
    fn solve() -> anyhow::Result<()> {
        let input = Day::input_raw(2025, 2)?;
        let ranges = input.split(',').filter(|s| !s.is_empty()).map(|range| {
            let (start, end) = range.trim().split_once('-').unwrap();
            let start = start.parse::<u64>().unwrap();
            let end = end.parse::<u64>().unwrap();
            start..=end
        });

        let mut invalid_total: u64 = 0;
        for range in ranges {
            let start_pow = range.start().ilog10();
            let end_pow = range.end().ilog10();
            if start_pow == end_pow && start_pow.is_even() {
                continue;
            }
            for x in range {
                if is_mirror_number(x) {
                    invalid_total += x;
                }
            }
        }

        println!("part 1: {invalid_total}");
        Ok(())
    }
}

fn has_even_digits(i: u64) -> bool {
    let pow = i.ilog10();
    !pow.is_even()
}

fn is_mirror_number(i: u64) -> bool {
    if !has_even_digits(i) {
        return false;
    }
    let pow = 10u64.pow(i.ilog10() / 2 + 1);
    i / pow == i % pow
}

#[test]
fn test() {
    for x in 4u64..18u64 {
        dbg!((x, is_mirror_number(x)));
    }
}
