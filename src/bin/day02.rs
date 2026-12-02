use std::fs;

const fn color(c: char) -> Option<i32> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn solve(input: &str) -> i32 {
    let mut cur = 0;
    let mut total = 0;
    for c in input.chars() {
        let x = color(c).unwrap();
        // for some reason rust mod is not like python and gievs negative mod values also for negative inputs.
        let mut jump = (x - cur).rem_euclid(6);
        if x == cur {
            jump += 6;
        }
        total += jump;
        cur = x;
    }
    total
}

fn solve_max(input: &str) -> i32 {
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by_key(|&c| {
        let x = color(c).unwrap();
        if x == 0 { 0 } else { 6 - x }
    });
    let rearranged: String = chars.into_iter().collect();
    solve(&rearranged)
}

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").unwrap();
    let mut total = solve(input.trim());
    println!("Total jump is {total}");
    total = solve_max(input.trim());
    println!("Max jump is {total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        assert_eq!(solve("obbvb"), 16);
        assert_eq!(solve("roygbv"), 11);
        assert_eq!(solve("vbgyor"), 30);
        assert_eq!(solve("vvvvvv"), 35);
    }

    #[test]
    fn test_solve_max() {
        assert_eq!(solve_max("rybryb"), 32);
        assert_eq!(solve_max("vrvbvg"), 33);
        assert_eq!(solve_max("groovyyoyo"), 55);
        assert_eq!(solve_max("roygbvroygbvroygbv"), 103);
    }
}
