use std::fs;


fn main() {
    let program = fs::read_to_string("input").unwrap();
    let mut already_found = [false; 6];
    let mut distance = 0;
    for instr in program.chars() {
        if instr == '\n' || instr == '\r' { continue; }
        let instr = color_to_index(instr);
        if instr == 0 {
            distance += 6;
            continue;
        }
        if already_found[instr] {
            distance += 6;
        }
        already_found[instr] = true;
    }
    let mut next_distance = 5;
    for i in (1..6).rev() {
        if already_found[i] {
            distance += next_distance;
            next_distance = 5;
        } else {
            next_distance -= 1;
        }
    }
    println!("{distance}");
}

fn calculate_next_distance(current: u32, next: u32) -> u32 {
    if next > current {
        next - current
    } else {
        next + 6 - current
    }
}

fn color_to_index(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _c => panic!("not a color: \'{_c}\'")
    }
}
