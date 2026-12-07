use std::fs;


fn main() {
    let program = fs::read_to_string("input").unwrap();
    let mut current = 0;
    let mut distance = 0;
    for instr in program.chars() {
        if instr == '\n' || instr == '\r' { continue; }
        let next = color_to_index(instr);
        distance += calculate_next_distance(current, next);
        current = next;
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

fn color_to_index(color: char) -> u32 {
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
