fn main() {
    let input = include_str!("../../inputs/day02.txt");
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn color_index(c: char) -> usize {
    COLORS.iter().position(|&ch| ch == c).unwrap_or(0)
}

fn part1(input: &str) -> usize {
    let npos = COLORS.len();
    let mut start = 0;
    let mut total = 0;

    for c in input.trim().chars() {
        let next = color_index(c);
        if next == start {
            total += npos;
        } else {
            total += (next + npos - start) % npos;
            start = next;
        }
    }

    total
}

fn part2(input: &str) -> usize {
    let npos = COLORS.len();
    let mut counts = [0usize; 6];

    for c in input.trim().chars() {
        counts[color_index(c)] += 1;
    }

    let mut res = 0;
    let mut prev = 0;

    for s in (1..=npos).rev() {
        let x = s % npos;
        let mut c = counts[x];
        if c == 0 {
            continue;
        }
        if prev != x {
            res += (x + npos - prev) % npos;
            c -= 1;
            prev = x;
        }
        res += npos * c;
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}

