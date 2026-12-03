use itertools::Itertools;
use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day03.txt").unwrap();
    let n = input
        .lines()
        .nth(1)
        .map(|line| line.chars().count())
        .unwrap(); // horizontal
    let m = input.lines().count(); // vertical

    // forest is just taking the same data from input and making a vector
    // 1 if # else 0
    let mut forest = vec![vec![0; n]; m];

    // array of all rows, for each row store list of indicies of where #
    // occurs in that row
    let mut arr: Vec<Vec<usize>> = vec![Vec::new(); m];

    for i in 0..m {
        for j in 0..n {
            // yikes for such kind of tasks iterators and options makes rust so messy
            // I would just prefer a C pointer to a buffer instead.
            if input.lines().nth(i).unwrap().chars().nth(j).unwrap() == '#' {
                forest[i][j] = 1;
                arr[i].push(j);
            }
        }
    }

    let mut total = 0;
    for i in 0..m {
        // Obviously why would you only check ajacent ones, you have to check every combination
        // damn windows!? such a cool feature
        // for w in arr[i].windows(2) {

        // damn iterate every nC2 combination!? cool feature
        for [a, b] in arr[i].iter().array_combinations() {
            // for each horizontal edge see if it belongs to a square below it
            let side = b - a;
            if i + side >= m {
                continue;
            }
            // if it fits search for square with this side below
            // now instead of searching through this arr use forest
            // a row in forest is like the hashed version of a row of arr
            // thats how i got this idea to keep both representations
            if forest[i + side][*a] == 1 && forest[i + side][*b] == 1 {
                total += 1;
            }
        }
    }

    // I write my code for part 1 and realize its totally not generalisable for part 2
    println!("Total: {total}");
}
