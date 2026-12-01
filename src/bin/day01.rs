#[allow(unused_imports)]
use aoc2026::ints;
#[allow(unused_imports)]
use itertools::Itertools;
#[allow(unused_imports)]
use rustc_hash::{FxHashMap, FxHashSet};

fn part1(input: &str) -> i64 {
    let mut counts: FxHashMap<i64, usize> = FxHashMap::default();
    for id in ints(input) {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i64, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|pair| pair.1);
    pairs.reverse();

    pairs[0].0 * pairs[1].0 * pairs[2].0
}

fn part2(input: &str) -> i64 {
    let mut counts: FxHashMap<i64, usize> = FxHashMap::default();
    for id in ints(input) {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i64, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|pair| pair.1);

    pairs[0].0 * pairs[1].0 * pairs[2].0
}

fn main() {
    aoc2026::run(env!("CARGO_BIN_NAME"), part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
