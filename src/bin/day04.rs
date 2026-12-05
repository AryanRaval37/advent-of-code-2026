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

// new plan:
// generate the repeated sequence one by one starting with blank sequence
// update sequence only when you see a non question mark, the existing sequence always works if for questions after the point it already works
// first non ? is g, so new sequence you make g
// then it works for all question marks till the next v,
//
// lets actually start with a simpler case (probably not as general)
// g is the start ignore the 3 question marks for now. so sequence is atleast starting with a g
// next you see v on place 3 but sequence length 2 with v at the end cannot have v on third place so sequence length 3,
// so currently sequence is g?v, you see next is a v again at place 8, 8 mod 3 is 2 which is ? from our code so ? must be v
// so we have gvv so far
// but next is a y at 13 with sequence length i such that 13
//
// wait the key is that whenever you see a digit you have already used then you wait, obviously you can't add every single new
// digit you see to your code then its stupid, but you have to add every new digit somewhere
// so g?v and you see new v i guess you just keep that on hold and then you see a y, has to start with a g, y could go to 4 other places
// before after question mark and after v or replace the question mark.
// with sequence length of 3, 13 % 3 = 1 so y as to be first in seq so length 3 not possible so can't be question mark
// with length 4, 13 % 4 = 1 so again length 4 is not possible
//
// if i want to see v on 3rd place i have a long repeating string with v in its third place. length 1 or 2 not possible
// if i want to see v on 8th place i have a long repeating string g?v????v. len 3 not possible (8%3=1 which is g) length 4 possible
// but then it has to be g?vv, length 5 possible g?v?? length 6 possible gvv??? length 7 not possible, length 8 g?v????v
// so then looking at g v and v so far it can only be length 4, 5, 6, and 8 or bigger length with these respective positions left
// now about y, is length 4 fine? no 13%4=1 where g is, length 5? 13%5=3 where v must be. length 6? 13%6=1 nope
// length 8 - 13%8 = 5 so g?v?y??v, length 9 everything about g v v is fine after 8 if you have g?v????v?????
// or how many ever question marks you want at the end.
// 13%9=4 so it must be g?vy???v?, 10 not fine, 11 fine gyv????v??? 12 not fine, 13 is fine with g?v????v????y and everything bigger also fine
// now lets see b at 15th
// 8 was fine so 15%8=7 so g?v?y?bv
// 9 was fine so 15%9=6 so g?vy?b?v?
// 11 fine 15%11=4 gyvb???v???
// 13 was fine but 15%13 = 2 where v is fixed so not fine.
// 14 and onwards ok only b poses restrictions now g?v????v????y thats length 13, then add ? at the end
// 15%14 = 1 so no good, 15 is fine g?v????v????y??b
// so the algorithm seems ready, this stack store this string with question mark for every possible length
// at the end the lowest length will be your answer.
//
// new new strategy:
// for checking if len 1 repeating codes possible check every space
// for checking len 2, check every place that is 0 mod 2 first and it should have only ? and one letter and similarly with 1 mod 2
// if you see another letter in that place then check len 3, keep going
// basically simpler version of above algorithm
// O(n^2) still
//
// I AI'ed my approaches and within a second it suggested something and fft was mentioned🤡
// somehow it can be done in O(nlogn)

fn solve_better(barcode: &str) -> usize {
    // check repeating codes of every length
    for i in 1..barcode.len() {
        let mut repeat = vec!['?'; i];
        let mut ok = true;
        for (j, c) in barcode.chars().enumerate() {
            if c == '?' {
                continue;
            }
            if repeat[j % i] == '?' {
                repeat[j % i] = c;
            }
            if repeat[j % i] != c {
                ok = false;
                break;
            }
        }
        if ok {
            return i;
        }
    }
    barcode.len()
}

fn main() {
    let input = fs::read_to_string("inputs/day04.txt").unwrap();
    let input = input.trim();
    let mut total = 0;
    for barcode in input.lines() {
        total += solve_better(barcode.trim());
    }
    println!("Total : {total}");

    // shit i just saw part 2
    // its over for me
    // there is no way brute force is going to work for this gigantic barcode...
    // had to cook up a much more simple algorithm
    // shame on me to not see it before

    let input = input.replace('\n', "");
    total = solve_better(&input);
    println!("Total : {total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        assert_eq!(solve("?rv"), 2);
        assert_eq!(solve("o??v???y"), 5);
        assert_eq!(solve("??bg?v??"), 4);
        assert_eq!(solve("??b?????"), 1);
        assert_eq!(solve("????"), 1);
    }

    #[test]
    fn test_solve_better() {
        assert_eq!(solve_better("?rv"), 2);
        assert_eq!(solve_better("o??v???y"), 5);
        assert_eq!(solve_better("??bg?v??"), 4);
        assert_eq!(solve_better("??b?????"), 1);
        assert_eq!(solve_better("????"), 1);
    }
}
