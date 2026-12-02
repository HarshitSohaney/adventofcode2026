use std::fs;

#[derive(Debug)]
struct Item {
    id: i32,
    freq: i32
}

fn main() {
    let contents = fs::read_to_string("day1/input/input.txt")
                                    .expect("can't read file");
    let mut map = [0; 1000];

    for i in contents.lines() {
        map[i.parse::<usize>().unwrap()] += 1
    }

    println!("map {:?}", map);
    let mut top: Vec<Item> = Vec::new();
    for i in 0..map.len() {
        if top.len() < 3 && map[i] > 0 {
            top.push(Item { id: i as i32, freq: map[i]});
            top.sort_by_key(|a| a.freq);
            println!("top {:?}", top);
        } else if map[i] != 0 && map[i] < top[2].freq {
            top[2] = Item { id: i as i32, freq: map[i]};
            top.sort_by_key(|a| a.freq);
            println!("top {:?}", top);
        }
    }

    println!("ans {:?}", top[0].id * top[1].id * top[2].id);
}
