use num_rational::Rational32;
use crate::Instruction;
use crate::instructions::Location;

pub struct Calculus {
    vars: Vec<String>,
    rows: Vec<Vec<Rational32>>,
    echolon_rows: Vec<Vec<Rational32>>,
}

impl Calculus {
    pub fn from_instructions(instructions: Vec<Instruction>, x: bool) -> Calculus {
        let vars = Self::create_vars(&instructions);
        let rows = Self::create_rows(&instructions, &vars, x);
        Calculus {
            vars,
            rows,
            echolon_rows: Vec::new(),
        }
    }

    pub fn solve_for(&mut self, target: &str) -> Option<Rational32> {
        self.make_echolon_rows();
        self.reduce(target)
    }

    fn make_echolon_rows(&mut self) {
        while let Some(row) = self.rows.pop() {
            if let Some((col_idx, factor)) = row.iter().enumerate().find(|(_i, col)| **col != 0.into()).map(|(idx, f)| (idx, f.recip())) {
                let row : Vec<_> = row.iter().map(|c| c * factor).collect();

                for other_row in &mut self.rows {
                    let factor = other_row[col_idx];
                    if factor == 0.into() { continue; }
                    for (idx, c) in other_row.iter_mut().enumerate() {
                        *c -= factor * row[idx];
                    }
                }

                self.echolon_rows.push(row);
            } else {
                // row is useless
                self.echolon_rows.push(row);
            }
        }
    }

    fn reduce(&mut self, target: &str) -> Option<Rational32> {
        let target_col = Self::get_var_index(target, &self.vars).unwrap();
        while let Some(reduced) = self.echolon_rows.iter().position(|r| r[..self.vars.len()].iter().fold(0, |acc, c| if *c != 0.into() { acc + 1 } else { acc }) == 1) {
            let mut row = self.echolon_rows.swap_remove(reduced);
            if row.iter()
                .enumerate()
                .all(|(idx, c)|
                    idx == target_col && *c == 1.into()
                    || idx != target_col && *c == 0.into()
                    || idx == self.vars.len()) {
                return row.last().copied();
            }
            let significant_col = row.iter().enumerate().find(|(_, c)| **c != 0.into()).map(|(idx, _)| idx);
            if let Some(significant_col) = significant_col {
                if row[significant_col] != 1.into() {
                    let factor = row[significant_col];
                    row[significant_col] = 1.into();
                    row[self.vars.len()] /= factor;
                }
                for reduceable_row in &mut self.echolon_rows {
                    let factor = reduceable_row[significant_col];
                    for (r, p) in reduceable_row.iter_mut().zip(&row) {
                        *r -= factor * p;
                    }
                }
            }
        }
        None
    }

    fn create_vars(instructions: &Vec<Instruction>) -> Vec<String> {
        let mut vars = Vec::new();
        for instr in instructions {
            vars.push(instr.name.clone());
            match instr.location {
                Location::Coordinate(_,_) => (),
                Location::Offset(ref a, _, _) => {
                    vars.push(a.clone());
                },
                Location::Between(ref a, ref b) => {
                    vars.push(a.clone());
                    vars.push(b.clone());
                }
            };
        }
        vars.sort();
        vars.dedup();
        vars
    }

    fn create_rows(instructions: &Vec<Instruction>, vars: &Vec<String>, is_x: bool) -> Vec<Vec<Rational32>> {
        let mut ret = Vec::new();
        let rowlen = vars.len() + 1;
        let constant = vars.len();
        for instr in instructions {
            let mut row = vec![Rational32::from_integer(0); rowlen];
            match instr.location {
                Location::Coordinate(x, y) => {
                    let var_idx = Self::get_var_index(&instr.name, &vars).unwrap();
                    row[var_idx] = 1.into();
                    if is_x {
                        row[vars.len()] = i32::try_from(x).unwrap().into();
                    } else {
                        row[vars.len()] = i32::try_from(y).unwrap().into();
                    }
                },
                Location::Offset(ref a, x, y) => {
                    let var_idx = Self::get_var_index(&instr.name, &vars).unwrap();
                    let a_idx = Self::get_var_index(&a, &vars).unwrap();
                    row[var_idx] = 1.into();
                    row[a_idx] = Rational32::from_integer(-1);
                    if is_x {
                        row[constant] = x.try_into().unwrap();
                    } else {
                        row[constant] = y.try_into().unwrap();
                    }
                },
                Location::Between(ref a, ref b) => {
                    let var_idx = Self::get_var_index(&instr.name, &vars).unwrap();
                    let a_idx = Self::get_var_index(&a, &vars).unwrap();
                    let b_idx = Self::get_var_index(&b, &vars).unwrap();
                    row[var_idx] = 1.into();
                    row[a_idx] = Rational32::new(-1, 2);
                    row[b_idx] = Rational32::new(-1, 2);
                }
            };
            ret.push(row);
        }
        ret
    }

    fn get_var_index(var: &str, vars: &Vec<String>) -> Option<usize> {
        vars.iter().enumerate().find(|(_i, v)| *v == var).map(|(i, _v)| i)
    }
}
