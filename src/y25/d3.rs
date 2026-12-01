use crate::adventofcode::AdventOfCode;

pub struct Day;

impl AdventOfCode for Day {
    fn solve() -> anyhow::Result<()> {
        // let input = Day::input_lines(2025, 3)?;
        // let racks = input
        //     .into_iter()
        //     .map(|l| {
        //         l.chars()
        //             .map(|c| c.to_string().parse::<u8>().unwrap())
        //             .collect::<Vec<_>>()
        //     })
        //     .collect::<Vec<_>>();

        Ok(())
    }
}

// fn max_jolt(bs: &[u8]) -> u8 {
//     // find the position of the largest value and second largest
//     // if largest is at the end, the second largest and largest are the best
//     // else, from largest position, find next largest

//     let max_idx = bs.len() - 1;
//     let mut max = 0u8;
//     let mut max_idx: usize = 0;
//     let mut max_2 = 0u8;
//     let mut max_2_idx: usize = 0;

//     // 223332

//     for (i, b) in bs.iter().enumerate() {
//         max = max.max(*b);
//     }

//     0
// }
