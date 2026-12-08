use std::str::FromStr;


#[derive(Debug)]
pub enum Instruction {
    Digit(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Instruction {
    pub fn apply_to(&self, num: &u32) -> u32 {
        use Instruction::*;
        match self {
            Digit(a) => num*10 + a,
            Multiply(a) => num*a,
            Divide(a) => num/a,
            Replace(a, b) => {
                num.to_string()
                    .replace(&a.to_string(), &b.to_string())
                    .parse()
                    .unwrap()
            },
            Octal => {
                format!("{num:o}")
                    .parse()
                    .unwrap()
            },
            Backspace => num/10,
        }
    }
}

#[derive(Debug)]
pub struct InstructionParseError;

impl FromStr for Instruction {
    type Err = InstructionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or(InstructionParseError)?;
        if s == "oct" {
            Ok(Self::Octal)
        } else if s == "bksp" {
            Ok(Self::Backspace)
        } else if let Some((a, b)) = s.split_once("->") {
            let a = a.parse().map_err(|_| InstructionParseError)?;
            let b = b.parse().map_err(|_| InstructionParseError)?;
            Ok(Self::Replace(a, b))
        } else if let Some(a) = s.strip_prefix('*') {
            let a = a.parse().map_err(|_| InstructionParseError)?;
            Ok(Self::Multiply(a))
        } else if let Some(a) = s.strip_prefix('/') {
            let a = a.parse().map_err(|_| InstructionParseError)?;
            Ok(Self::Divide(a))
        } else {
            let a = s.parse().map_err(|_| InstructionParseError)?;
            Ok(Self::Digit(a))
        }
    }
}
