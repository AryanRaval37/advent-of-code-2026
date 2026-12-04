use std::cmp;
use std::fs;

// first ideas:
// conjectures: the optimal solution never needs characters other than already in the code - pretty convinced
// brute force? - not that many letters in the barcode and not that many question marks to try out everything

// true if barcode is just its first k chars repeated
// (last copy is allowed to be cut short)
fn is_repeating_of_len(barcode: &[u8], k: usize) -> bool {
    for i in k..barcode.len() {
        // every char must match the one k places before it
        if barcode[i] != barcode[i - k] {
            return false;
        }
    }
    true
}

// cost = length of the shortest repeating pattern
fn calculate_cost(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    for k in 1..=bytes.len() {
        if is_repeating_of_len(bytes, k) {
            return k;
        }
    }
    0 // only reached for an empty barcode
}

// Lot of AI help required for dealing with mutability and recurssion😔
fn guess(arr: &mut Vec<char>, colours: &[char], min_so_far: usize) -> usize {
    // end of recurssion case
    // let i be position of first ? or if there is none then return cost
    let Some(i) = arr.iter().position(|&c| c == '?') else {
        let s: String = arr.iter().collect();
        return cmp::min(calculate_cost(&s), min_so_far);
    };

    let mut best = min_so_far;
    for &c in colours {
        arr[i] = c; // mutate
        best = guess(arr, colours, best); // reborrow &mut for the recursive call
    }
    arr[i] = '?';
    best
}

fn solve(barcode: &str) -> usize {
    let mut arr: Vec<char> = barcode.chars().collect();
    // colours = the distinct letters already in the barcode
    let mut colours: Vec<char> = arr.iter().copied().filter(|&c| c != '?').collect();
    if colours.is_empty() {
        return 1;
    }
    colours.sort();
    colours.dedup();
    guess(&mut arr, &colours, usize::MAX)
}

fn main() {
    let input = fs::read_to_string("inputs/day04.txt").unwrap();
    let input = input.trim();
    let mut total = 0;
    for barcode in input.lines() {
        total += solve(barcode.trim());
    }
    println!("Total : {total}");

    // shit i just saw part 2
    // its over for me
    // there is no way brute force is going to work for this gigantic barcode...
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples() {
        assert_eq!(solve("?rv"), 2);
        assert_eq!(solve("o??v???y"), 5);
        assert_eq!(solve("??bg?v??"), 4);
        assert_eq!(solve("??b?????"), 1);
        assert_eq!(solve("????"), 1);
    }
}
