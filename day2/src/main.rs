use std::fs;
use std::error::Error;
use std::collections::{HashMap};

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input/input.txt").expect("can't read file");
    println!("{}", input);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> i64 {
    let seqMap = HashMap::from([
        ("r", 0),
        ("o", 1),
        ("y", 2),
        ("g", 3),
        ("b", 4),
        ("v", 5),
    ]);

    let mut dist = 0;

    let mut spliced_input: Vec<&str> = input.split("").collect();
    spliced_input.remove(0);
    spliced_input.pop();

    println!("{:?}", spliced_input);
    let mut curr_idx = 0;

    // vbgyor
    // curr=0
    // ch = "v"

    // ch(v)-curr > 0 = great!
    //      dist += 
    // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
            // ^
    for ch in spliced_input {
        let next_point = seqMap.get(ch).expect("shouldnt happen");
        if next_point - curr_idx > 0 {
            dist += next_point - curr_idx;
        } else {
            dist += 5 - curr_idx + next_point + 1;
        }
        curr_idx = *next_point;
        println!("dist so far {dist}, we've reached {next_point} at {curr_idx}");
    }

    dist
}

fn part2(input: &str) -> i64 {
    let mut spliced_input: Vec<&str> = input.split("").collect();
    spliced_input.remove(0);
    spliced_input.pop();

    let mut counts = [0; 6];

    let seq_map = HashMap::from([
        ("r", 0),
        ("o", 1),
        ("y", 2),
        ("g", 3),
        ("b", 4),
        ("v", 5),
    ]);

    let seq_map_op = HashMap::from([
        (0, 'r'),
        (1, 'o'),
        (2, 'y'),
        (3, 'g'),
        (4, 'b'),
        (5, 'v'),
    ]);

    for ch in spliced_input {
        counts[*seq_map.get(ch).expect("hmmm")] += 1;
    }

    let mut new_seq = String::new();
    for _ in 0..counts[0] {
                new_seq.push(*seq_map_op.get(&0).expect("wot"));
        }
    println!("counts {:?}", counts);
    for i in (1..=5).rev() {
        // find the most counts right now
        for _ in 0..counts[i] {
                new_seq.push(*seq_map_op.get(&i).expect("wot"));
        }

        println!("now {:?}", new_seq);

    }

    println!("Best one is {:?}", new_seq);

    part1(&new_seq)
}