use std::fs;


fn main() {
    let input = fs::read_to_string("input").unwrap().replace(&['\r', '\n'], "");
    println!("{}", find_instr_num(&input));
}

fn find_instr_num(barcode: &str) -> usize {
    'instr_len: for instr_num in 1..barcode.len() {
        let mut instructions = vec![None; instr_num];
        for (idx, color) in barcode.chars().enumerate() {
            if color == '?' { continue; }
            let instr = instructions[idx % instr_num];
            if instr == None {
                instructions[idx % instr_num] = Some(color);
            } else if instr != Some(color) {
                continue 'instr_len;
            }
        }
        return instr_num;
    }
    return barcode.len();
}
