use std::collections::HashMap;
use std::collections::HashSet;
use std::str::FromStr;
use std::sync::LazyLock;

use regex::Regex;

#[derive(Debug,PartialEq,Eq,Hash,Clone)]
pub struct Instruction {
    pub name: String,
    pub location: Location,
}

#[derive(Debug,PartialEq,Eq,Hash,Clone)]
pub enum Location {
    Coordinate(u32, u32),
    Offset(String, i32, i32),
    Between(String, String),
}

#[derive(Debug)]
pub struct InstructionParseError;

impl FromStr for Instruction {
    type Err = InstructionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (name, location) = s.split_once(' ').ok_or(InstructionParseError)?;
        let location : Location = location.parse().map_err(|_| InstructionParseError)?;
        Ok(Instruction { name: name.to_string(), location })
    }
}

impl FromStr for Location {
    type Err = InstructionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        static COORDINATE_REGEX: LazyLock<Regex> = LazyLock::new(||
            Regex::new(r"is at (\d+),(\d+)").unwrap()
        );
        static OFFSET_REGEX: LazyLock<Regex> = LazyLock::new(||
            Regex::new(r"is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap()
        );
        static BETWEEN_REGEX: LazyLock<Regex> = LazyLock::new(||
            Regex::new(r"is between ([A-Z]+) and ([A-Z]+)").unwrap()
        );
        let s = s.trim();
        if let Some(caps) = COORDINATE_REGEX.captures(s) {
            let a : u32 = caps[1].parse().unwrap();
            let b : u32 = caps[2].parse().unwrap();
            Ok(Location::Coordinate(a, b))
        } else if let Some(caps) = OFFSET_REGEX.captures(s) {
            let a : i32 = caps[1].parse().unwrap();
            let b : i32 = caps[2].parse().unwrap();
            Ok(Location::Offset((&caps[3]).to_string(), a, b))
        } else if let Some(caps) = BETWEEN_REGEX.captures(s) {
            Ok(Location::Between((&caps[1]).to_string(), (&caps[2]).to_string()))
        } else {
            Err(InstructionParseError)
        }
    }
}
