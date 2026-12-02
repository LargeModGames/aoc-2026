#[allow(unused_imports)]
use aoc2026::ints;
#[allow(unused_imports)]
use itertools::Itertools;
#[allow(unused_imports)]
use rustc_hash::{FxHashMap, FxHashSet};

fn part1(input: &str) -> usize {
    let colours = "roygbv";
    let mut current = 0;
    let mut total = 0;
    for c in input.trim().chars() {
        let target = colours.find(c).unwrap();
        let distance = (target + 5 - current) % 6 + 1;
        total += distance;
        current = target;
    }
    total
}

fn part2(input: &str) -> usize {
    let colours = "roygbv";
    let mut counts = [0; 6];
    for c in input.trim().chars() {
        counts[colours.find(c).unwrap()] += 1;
    }

    let mut current = 0;
    let mut total = 0;
    let mut left = input.trim().len();
    while left > 0 {
        let mut distance = 6;
        while counts[(current + distance) % 6] == 0 {
            distance -= 1;
        }
        current = (current + distance) % 6;
        counts[current] -= 1;
        total += distance;
        left -= 1;
    }
    total
}

fn main() {
    aoc2026::run(env!("CARGO_BIN_NAME"), part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
obbvb
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), 32);
    }
}
