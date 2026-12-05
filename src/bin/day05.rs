// Not an enjoyable question
// its just a pain to parse the input
// I just let AI do it, the algorithm is pretty trivial
// the problem is solved for the sake of solving but no fun

use std::collections::HashSet;
use std::fs;

use crate::Button::*;

// AI'ed the command parsing and inputs
// really couldn't be bothered with that myself.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Button {
    Append(u32),     // [A]    append A (display 0 -> A)
    Mul(u32),        // [*A]   display * A
    Div(u32),        // [/A]   display / A, rounded down
    Replace(u8, u8), // [A->B] every digit A becomes B
    Oct,             // [oct]  display written in octal
    Bksp,            // [bksp] drop last digit (single digit -> 0)
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|tok| {
            let t = tok.trim_start_matches('[').trim_end_matches(']');
            if t == "oct" {
                Button::Oct
            } else if t == "bksp" {
                Button::Bksp
            } else if let Some(n) = t.strip_prefix('*') {
                Button::Mul(n.parse().unwrap())
            } else if let Some(n) = t.strip_prefix('/') {
                Button::Div(n.parse().unwrap())
            } else if let Some((a, b)) = t.split_once("->") {
                Button::Replace(a.parse().unwrap(), b.parse().unwrap())
            } else {
                Button::Append(t.parse().unwrap_or_else(|_| panic!("unknown button {tok}")))
            }
        })
        .collect()
}

fn press(x: u32, button: Button) -> u32 {
    match button {
        Append(a) if x == 0 => a,
        Append(a) => format!("{x}{a}").parse().unwrap(),
        Mul(a) => x * a,
        Div(a) => x / a,
        Replace(a, b) => {
            let (a, b) = ((b'0' + a) as char, (b'0' + b) as char);
            x.to_string().replace(a, &b.to_string()).parse().unwrap()
        }
        Oct => format!("{x:o}").parse().unwrap(), // octal digits read back as decimal
        Bksp => x / 10,
    }
}

// sum of every distinct display reachable in at most `num` presses
fn solve(buttons: Vec<Button>, num: u32) -> u64 {
    // num is 3 in our question
    let mut seen: HashSet<u32> = HashSet::from([0]);
    let mut frontier = seen.clone();
    for _ in 0..num {
        let mut next = HashSet::new();
        for &x in &frontier {
            for &b in &buttons {
                next.insert(press(x, b));
            }
        }
        seen.extend(&next);
        frontier = next;
    }
    seen.iter().map(|&x| x as u64).sum()
}

fn main() {
    let input = fs::read_to_string("inputs/day05.txt").unwrap();
    let buttons = parse(&input);
    println!("Total : {}", solve(buttons, 4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        assert_eq!(
            parse("[9] [*9] [/2] [1->9] [oct] [bksp]\n"),
            vec![Append(9), Mul(9), Div(2), Replace(1, 9), Oct, Bksp]
        );
    }

    #[test]
    fn test_press() {
        assert_eq!(press(0, Append(9)), 9);
        assert_eq!(press(9, Append(9)), 99);
        assert_eq!(press(9, Append(12)), 912);
        assert_eq!(press(9, Mul(9)), 81);
        assert_eq!(press(81, Div(2)), 40);
        assert_eq!(press(81, Oct), 121);
        assert_eq!(press(121, Replace(1, 9)), 929);
        assert_eq!(press(81, Bksp), 8);
        assert_eq!(press(8, Bksp), 0);
    }

    #[test]
    fn test_solve() {
        assert_eq!(solve(parse("[9] [*9] [/2] [1->9] [oct] [bksp]"), 3), 4268);
    }
}
