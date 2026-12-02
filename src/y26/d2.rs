use itertools::Itertools;

use crate::adventofcode::AdventOfCode;

pub struct Day;

impl AdventOfCode for Day {
    fn solve() -> anyhow::Result<()> {
        let input = Day::input_raw(2026, 2)?;
        let p1 = run(input.trim());
        let p2 = run(&max_dist(input.trim()));
        println!("part 1: {p1}");
        println!("part 2: {p2}");
        Ok(())
    }
}

fn max_dist(program: &str) -> String {
    program.chars().sorted_by_key(max_dist_sort).collect()
}

fn max_dist_sort(c: &char) -> i32 {
    match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        _ => 5,
    }
}

fn steps_to_color(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        _ => 5,
    }
}

fn run(program: &str) -> i32 {
    let mut curr = 'r';
    let mut steps = 0;
    for c in program.chars() {
        let dist = if c == curr {
            6
        } else {
            (steps_to_color(c) - steps_to_color(curr)).rem_euclid(6)
        };

        steps += dist;
        curr = c;
    }
    steps
}

#[test]
fn tests() {
    assert_eq!(run("roygbv"), 11);
    assert_eq!(run("vbgyor"), 30);
    assert_eq!(run("vvvvvv"), 35);

    assert_eq!(max_dist("vrvbvg"), "rvvvbg".to_string());
    assert_eq!(run(&max_dist("vrvbvg")), 33);
    assert_eq!(run(&max_dist("groovyyoyo")), 55);
    assert_eq!(run(&max_dist("roygbvroygbvroygbv")), 103);
}
