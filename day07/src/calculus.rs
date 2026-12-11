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
        let vars = Self::create_vars(instructions);
        let rows = Self::create_rows(instructions, vars, x);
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
            let factor = row.iter().find(|col| col != 0).map(|f| Rational32::new(1, f));
            if let Some(factor) = factor {
                let row = row.iter().map(|c| c * factor).collect();
                self.echolon_rows.push(row);
            } else {
                // row is useless
                self.echolon_rows.push(row);
            }
        }
    }
    
    fn reduce(&mut self, target: &str) -> Option<Rational32> {
        let target_col = Self::get_var_index(target, self.vars).unwrap();
        while let Some(row) = self.echolon_rows.pop() {
            if row.iter()
                .enumerate()
                .all(|(idx, c)|
                    idx == target_col && c == 1
                    || idx != target_col && c == 0
                    || idx == self.vars.len()) {
                return Some(row.last());
            }
            let significant_col = row.iter().enumerate().find(|(_, c)| c != 0).map(|(idx, _)| idx);
            if Some(significant_col) = significant_col {
                if row[significant_col] != 1 {
                    panic!("reduced constant is {} for some reason", row[significant_col]);
                }
                let value = row[self.vars.len()];
                for reduceable_row in self.echolon_rows {
                    let factor = reduceable_row[significant_col];
                    reduceable_row[self.vars.len()] -= factor * value;
                }
            }
        }
        None
    }

    fn create_vars(instructions: &Vec<Instruction>) -> Vec<String> {
        let mut vars = instructions.iter()
            .map(|i| i.name.clone())
            .collect::<Vec<_>>();
        vars.sort();
        vars.dedup();
        vars
    }

    fn create_rows(instructions: &Vec<Instruction>, vars: &Vec<String>, is_x: bool) -> Vec<Vec<Rational32>> {
        let ret = Vec::new();
        let rowlen = vars.len() + 1;
        let constant = vars.len();
        for instr in instructions {
            let row = vec![0; rowlen];
            match instr.location {
                Location::Coordinate(x, y) => {
                    let var_idx = get_var_index(instr.name, &vars).unwrap();
                    row[var_idx] = 1;
                    if is_x {
                        row[vars.len()] = x;
                    } else {
                        row[vars.len()] = y;
                    }
                },
                Location::Offset(a, x, y) => {
                    let var_idx = get_var_index(instr.name, &vars).unwrap();
                    let a_idx = get_var_index(a, &vars).unwrap();
                    row[var_idx] = 1;
                    row[a_idx] = -1;
                    if is_x {
                        row[constant] = x;
                    } else {
                        row[constant] = y;
                    }
                },
                Location::Between(a, b) => {
                    let var_idx = get_var_index(instr.name, &vars).unwrap();
                    let a_idx = get_var_index(a, &vars).unwrap();
                    let b_idx = get_var_index(b, &vars).unwrap();
                    row[var_idx] = 1;
                    row[a_idx] = Rational32::new(-1, 2);
                    row[b_idx] = Rational32::new(-1, 2);
                }
            };
            ret.push(row);
        }
        ret
    }

    fn get_var_index(var: &str, vars: &Vec<String>) -> Option<usize> {
        vars.iter().enumerate().find(|(_i, v)| v == var).map(|(i, _v)| i)
    }
}
