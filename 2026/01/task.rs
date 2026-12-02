use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let mut counts = HashMap::new();

    for line in read_to_string("input.txt").unwrap().lines() {
        let num: u32 = line.parse().unwrap();
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by_key(|entry| entry.1);

    let least = sorted
        .first_chunk::<3>()
        .map(|chunk| chunk.iter().map(|e| *e.0).product::<u32>())
        .unwrap_or(0);

    let top = sorted
        .last_chunk::<3>()
        .map(|chunk| chunk.iter().map(|e| *e.0).product::<u32>())
        .unwrap_or(0);

    dbg!(top);
    dbg!(least);
}
