use std::fs;


fn main() {
    let input = fs::read_to_string("input").unwrap();
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_once(": ").map(|(_, s)| s.trim()).unwrap();
    let start : usize = lines.next().unwrap().split_once(": ").map(|(_, s)| s.parse().unwrap()).unwrap();
    let start = start - 1;
    let length : usize = lines.next().unwrap().split_once(": ").map(|(_, s)| s.parse().unwrap()).unwrap();

    let mut pass = String::new();
    for i in start..start + length {
        pass.push(find_char_at_index(seed, i));
    }
    println!("{pass}");
}

fn find_char_at_index(seed: &str, index: usize) -> char {
    let mut idx = index;
    loop {
        if let Some(c) = seed.chars().nth(idx) {
            return c;
        }
        idx = get_index_from_offset(idx - seed.len() + 1);
    }
}

fn get_index_from_offset(offset: usize) -> usize {
    let s = ((8*offset-7).isqrt() + 1) / 2;
    (s*s + 3*s) / 2 - offset - 1
}
