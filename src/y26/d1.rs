use crate::{adventofcode::AdventOfCode, data::freq_map::FreqMap};

pub struct Day;

impl AdventOfCode for Day {
    fn solve() -> anyhow::Result<()> {
        let input = Day::input_lines(2026, 1)?;
        let numbers = input.into_iter().map(|s| s.parse::<u64>().unwrap());

        let freqs = FreqMap::from_iter(numbers);
        let ans1: u64 = freqs.n_most_common(3).into_iter().product();
        let ans2: u64 = freqs.n_least_common(3).into_iter().product();

        println!("part 1: {ans1}");
        println!("part 2: {ans2}");

        Ok(())
    }
}
