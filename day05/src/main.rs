use std::collections::BTreeSet;
use std::fs;
use crate::instructions::Instruction;

mod instructions;

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let instructions: Vec<Instruction> = input
        .split_ascii_whitespace()
        .map(|i| i.parse().unwrap())
        .collect();

    let mut possible = BTreeSet::new();
    possible.insert(0);

    loop {
        let mut after = possible.clone();
        for instr in &instructions {
            for base in &possible {
                let next = instr.apply_to(base);
                if next < 10_000 {
                    after.insert(next);
                }
            }
        }
        if possible.len() >= after.len() {
            break;
        }
        possible = after;
    }

    println!("{}", possible.iter().fold(0, |acc, x| acc + x));
}


