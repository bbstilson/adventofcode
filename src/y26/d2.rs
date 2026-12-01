use crate::adventofcode::AdventOfCode;

pub struct Day;

impl AdventOfCode for Day {
    fn solve() -> anyhow::Result<()> {
        let input = Day::input_lines(2026, 2)?;
        println!("{input:?}");
        Ok(())
    }
}
