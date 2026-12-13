use std::collections::HashSet;
use std::fs;
use crate::calculus::Calculus;
use crate::instructions::Instruction;

mod instructions;
mod calculus;

fn main() {
    let input = fs::read_to_string("sample").unwrap();
    let instructions : Vec<_> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut x_calc = Calculus::from_instructions(instructions.clone(), true);
    x_calc.print_rows();
    //let mut y_calc = Calculus::from_instructions(instructions, true);
    let x = x_calc.solve_for("X").unwrap();
    //let y = y_calc.solve_for("X").unwrap();
    println!("{x}");
    //println!("{x},{y}");
}
