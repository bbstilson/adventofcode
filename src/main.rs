#![allow(dead_code)]

use anyhow::{Ok, Result};

use adventofcode::AdventOfCode;

mod adventofcode;
mod api;
mod data;
mod grid;
mod y15;
mod y22;
mod y23;
mod y24;
mod y25;
mod y26;

use y26::Day;

fn main() -> Result<()> {
    Day::solve()?;

    Ok(())
}
