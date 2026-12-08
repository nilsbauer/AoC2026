use std::collections::HashMap;
use std::fs;
use crate::instructions::Instruction;

mod instructions;

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let mut coordinates = HashMap::new();
    for line in input.lines() {
        let instruction : Instruction = line.parse().unwrap();
        coordinates.insert(instruction.name.clone(), instruction);
    }
    let (x, y) = coordinates["SHOVEL"].calculate(&coordinates);
    println!("{x},{y}");
}
