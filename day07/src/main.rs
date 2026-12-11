use std::collections::HashSet;
use std::fs;
use crate::calculus::Calculus;
use crate::instructions::Instruction;

mod instructions;
mod calculus;

fn main() {
    let input = fs::read_to_string("sample").unwrap();
    let instructions = input.lines().map(|l| l.parse().unwrap()).collect();
    let x_calc = Calculus::from_instructions(instructions, true);
    let y_calc = Calculus::from_instructions(instructions, true);
    let x = x_calc.solve_for("X").unwrap();
    let y = y_calc.solve_for("X").unwrap();
    println!("{x},{y}");
}
