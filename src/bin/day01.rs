use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").unwrap();
    let arr: Vec<u32> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut table = HashMap::new();

    for id in arr {
        let freq = table.entry(id).or_insert(0);
        *freq += 1;
    }

    let mut sorted: Vec<_> = table.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let mut prod = 1;
    for i in 0..3 {
        let (id, freq) = sorted[i];
        prod *= id;
        println!("{id}: {freq}");
    }
    println!("Most Product is {prod}");

    prod = 1;
    for i in 0..3 {
        let (id, freq) = sorted[table.len() - i - 1];
        prod *= id;
        println!("{id}: {freq}");
    }
    println!("Min Product is {prod}");
}
