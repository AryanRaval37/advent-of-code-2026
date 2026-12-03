use itertools::Itertools;
use std::fs;
use std::ops::{Add, Sub};

// doint all this is a little overkill but why not
#[derive(Debug, Copy, Clone, PartialEq)]
struct Vector {
    x: i32,
    y: i32,
}

impl Sub for Vector {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Add for Vector {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

// all this is really poor code
// Vector and point should really be different times
// i shouldn't have to pass around the forest n and m
// better names because a property of inforest is not resonable for something named Vector
impl Vector {
    // rotated by 90 deg clockwise
    pub fn rotate(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }

    fn inbounds(self, n: usize, m: usize) -> bool {
        self.x >= 0 && self.y >= 0 && self.x < n as i32 && self.y < m as i32
    }

    pub fn inforest(self, forest: &Vec<Vec<i32>>, n: usize, m: usize) -> bool {
        if !self.inbounds(n, m) {
            return false;
        } else {
            if forest[self.y as usize][self.x as usize] == 1 {
                return true;
            } else {
                return false;
            }
        }
    }
}

fn find_squares_aligned(input: &str) -> u32 {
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

    // Apparently this method for taking input is garbage
    // lines.nth and chars.nth has to iterate through everything before to find the nth character.
    // for i in 0..m {
    //     for j in 0..n {
    //         // yikes for such kind of tasks iterators and options makes rust so messy
    //         // I would just prefer a C pointer to a buffer instead.
    //         if input.lines().nth(i).unwrap().chars().nth(j).unwrap() == '#' {
    //             forest[i][j] = 1;
    //             arr[i].push(j);
    //         }
    //     }
    // }

    // this is what i meant to do but couldn't think of enumerate
    for (i, line) in input.lines().enumerate() {
        for (j, c) in line.bytes().enumerate() {
            if c == b'#' {
                forest[i][j] = 1;
                arr[i].push(j);
            }
        }
    }

    let mut total: u32 = 0;
    for i in 0..m {
        // Obviously why would you only check ajacent ones, you have to check every combination
        // damn windows!? such a cool feature
        // for w in arr[i].windows(2) {

        // damn iterate every nC2 combination!? cool feature
        for [&a, &b] in arr[i].iter().array_combinations() {
            // for each horizontal edge see if it belongs to a square below it
            let side = b - a;
            if i + side >= m {
                continue;
            }
            // if it fits search for square with this side below
            // now instead of searching through this arr use forest
            // a row in forest is like the hashed version of a row of arr
            // thats how i got this idea to keep both representations
            if forest[i + side][a] == 1 && forest[i + side][b] == 1 {
                total += 1;
            }
        }
    }
    total
}

fn find_squares_all(input: &str) -> u32 {
    let n = input
        .lines()
        .nth(1)
        .map(|line| line.chars().count())
        .unwrap(); // horizontal
    let m = input.lines().count(); // vertical

    let mut forest = vec![vec![0; n]; m];
    let mut trees: Vec<Vector> = Vec::new();

    for (i, line) in input.lines().enumerate() {
        for (j, c) in line.bytes().enumerate() {
            if c == b'#' {
                forest[i][j] = 1;
                // right is x and positive
                // down is y and positive
                trees.push(Vector {
                    x: j as i32,
                    y: i as i32,
                });
            }
        }
    }

    let mut total = 0;

    // for every tree pair
    for [&a, &b] in trees.iter().array_combinations() {
        let side = b - a;
        let potential_d = a + side.rotate();
        let potential_c = potential_d + side;
        if potential_c.inforest(&forest, n, m) && potential_d.inforest(&forest, n, m) {
            total += 1;
        }
    }
    // each square counted twice
    total / 2
}

fn main() {
    let input = fs::read_to_string("inputs/day03.txt").unwrap();

    // I write my code for part 1 and realize its not really generalizable for part 2
    let mut total = find_squares_aligned(&input);
    println!("Aligned Squares: {total}");
    total = find_squares_all(&input);
    println!("All Squares: {total}");
}
