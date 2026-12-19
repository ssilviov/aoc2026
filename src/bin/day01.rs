use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::cmp::Reverse;

fn main() {
    let input = include_str!("../../inputs/day01.txt");
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn counts(input: &str) -> Result<HashMap<i64, usize>, std::num::ParseIntError> {
    let mut map = HashMap::new();
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let n = trimmed.parse::<i64>()?;
        *map.entry(n).or_default() += 1;
    }
    Ok(map)
}

fn solve_with_order<O: Ord>(
    input: &str,
    k: usize,
    mut to_key: impl FnMut(i64, usize) -> O,
) -> i64 {
    let counts = counts(input).expect("valid integer input");
    let mut heap: BinaryHeap<Reverse<(O, i64)>> = BinaryHeap::new();

    for (value, count) in counts {
        heap.push(Reverse((to_key(value, count), value)));
        if heap.len() > k {
            heap.pop();
        }
    }

    heap.into_iter().map(|Reverse((_, value))| value).product()
}

fn part1(input: &str) -> i64 {
    solve_with_order(input, 3, |value, count| (count, value))
}

fn part2(input: &str) -> i64 {
    solve_with_order(input, 3, |value, count| Reverse((count, value)))
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
"57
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
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
