use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Reads `inputs/<bin>.txt` (or the path in argv[1]) and prints both parts with timings.
pub fn run<A: Display, B: Display>(bin: &str, part1: fn(&str) -> A, part2: fn(&str) -> B) {
    let path = std::env::args().nth(1).map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("inputs")
                .join(format!("{bin}.txt"))
        },
        PathBuf::from,
    );
    let input = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e} (run ./fetch first?)", path.display()));
    let t = Instant::now();
    println!("part1: {}  ({:.2?})", part1(&input), t.elapsed());
    let t = Instant::now();
    println!("part2: {}  ({:.2?})", part2(&input), t.elapsed());
}

/// All integers in `s`. A '-' is a sign only when not preceded by a digit, so "3-7" gives 3, 7.
pub fn ints(s: &str) -> impl Iterator<Item = i64> + '_ {
    let b = s.as_bytes();
    let mut i = 0;
    std::iter::from_fn(move || {
        while i < b.len() {
            let neg = b[i] == b'-'
                && b.get(i + 1).is_some_and(u8::is_ascii_digit)
                && (i == 0 || !b[i - 1].is_ascii_digit());
            if neg || b[i].is_ascii_digit() {
                let start = i;
                i += 1;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
                return Some(s[start..i].parse().unwrap());
            }
            i += 1;
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::ints;

    fn all(s: &str) -> Vec<i64> {
        ints(s).collect()
    }

    #[test]
    fn parses_signs_and_ranges() {
        assert_eq!(all("x=-5, y=12"), [-5, 12]);
        assert_eq!(all("3-7,10-20"), [3, 7, 10, 20]);
        assert_eq!(all("-3 --4 a-b 5-"), [-3, -4, 5]);
        assert_eq!(all("no numbers"), [] as [i64; 0]);
        assert_eq!(all("1\n22\n333\n"), [1, 22, 333]);
    }
}
