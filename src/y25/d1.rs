use crate::adventofcode::AdventOfCode;

pub struct Day;

#[derive(Debug, PartialEq)]
enum Mode {
    A,
    B,
}

#[derive(Debug)]
struct Wheel {
    pos: u16,
    hits: u32,
    mode: Mode,
}

#[derive(Debug, Clone)]
enum Dir {
    L,
    R,
}

impl Wheel {
    pub fn init(mode: Mode, start: u16) -> Self {
        Self {
            mode,
            pos: start,
            hits: 0,
        }
    }

    pub fn rotate(&mut self, dir: Dir, amt: u16) {
        if self.mode == Mode::B {
            self.hits += ((self.pos + amt) / 100) as u32;
        }
        let amt = if amt == 100 { amt } else { amt % 100 };

        let a = match dir {
            Dir::L => self.pos.checked_sub(amt),
            Dir::R => self.pos.checked_add(amt),
        };

        if let Some(new) = a {
            self.pos = new % 100;
        } else {
            self.pos += 100 - amt
        }

        if self.pos == 0 {
            self.hits += 1;
        }
    }
}

impl AdventOfCode for Day {
    fn solve() -> anyhow::Result<()> {
        let input = Day::input_lines(2025, 1)?
            .into_iter()
            .map(|l| {
                let (dir, amt) = l.split_at(1);
                (
                    if dir == "R" { Dir::R } else { Dir::L },
                    amt.parse::<u16>().unwrap(),
                )
            })
            .collect::<Vec<_>>();

        let mut wheel = Wheel::init(Mode::A, 50);
        for (dir, amt) in input.clone() {
            wheel.rotate(dir, amt);
        }

        println!("part 1: {}", wheel.hits);

        let mut wheel = Wheel::init(Mode::B, 50);
        for (dir, amt) in input {
            wheel.rotate(dir, amt);
        }

        println!("part 2: {}", wheel.hits);

        Ok(())
    }
}

#[test]
fn ahh() {
    let input = vec![
        (Dir::L, 68),
        (Dir::L, 30),
        (Dir::R, 48),
        (Dir::L, 5),
        (Dir::R, 60),
        (Dir::L, 55),
        (Dir::L, 1),
        (Dir::L, 99),
        (Dir::R, 14),
        (Dir::L, 82),
    ];

    // let mut wheel = Wheel::init(Mode::A, 50);
    // for (dir, amt) in input {
    //     println!("{wheel:?} | dir = {dir:?} | amt = {amt}");
    //     wheel.rotate(dir, amt);
    // }
    // println!("part 1: {}", wheel.hits);

    let mut wheel = Wheel::init(Mode::B, 50);
    for (dir, amt) in input {
        println!("{wheel:?} | dir = {dir:?} | amt = {amt}");
        wheel.rotate(dir, amt);
    }
    println!("{wheel:?}");
    println!("part 2: {}", wheel.hits);
}

#[test]
fn ahhh() {
    let mut wheel = Wheel::init(Mode::A, 99);
    wheel.rotate(Dir::R, 100);
    println!("{wheel:?}");
    wheel.rotate(Dir::R, 1);
    println!("{wheel:?}");
}
