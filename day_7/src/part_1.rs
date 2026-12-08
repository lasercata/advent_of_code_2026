use std::fs;
use std::collections::HashMap;

type PointName = String;
type CoordOffset = (i32, i32);

/// Represents 2D coordinates
#[derive(Clone, Copy)]
pub struct Coord {
    x: i32,
    y: i32,
}

impl Coord {
    fn new(x: i32, y: i32) -> Self {
        Coord { x, y }
    }

    fn from_str(s: &str) -> Option<Self> {
        let (xs, ys) = s.split_once(",")?;

        Some(Coord::new(
            xs.parse().ok()?,
            ys.parse().ok()?
        ))
    }

    /// Calculates the point (nearly) exactly halfway between self and `other`.
    /// (nearly because ignoring decimals)
    fn mid_with(&self, other: Self) -> Self {
        Coord::new(
            (self.x + other.x) / 2,
            (self.y + other.y) / 2,
        )
    }

    /// Calculates new point from offset
    fn from_offset(&self, offset: CoordOffset) -> Self {
        Coord::new(
            self.x + offset.0,
            self.y + offset.1,
        )
    }

    /// Exports self to CoordOffset
    fn to_offset(&self) -> CoordOffset {
        (self.x, self.y)
    }

    /// Exports to string (format for answer)
    pub fn to_string(&self) -> String {
        format!("{},{}", self.x, self.y)
    }
}

/// Represents the target of an instruction
enum InstrTarget {
    At(Coord),
    Offset(CoordOffset, PointName),
    Between(PointName, PointName),
}

/// Represents an instruction
struct Instr {
    pt: PointName,
    pos: InstrTarget,
}

impl Instr {
    fn new(pt: PointName, pos: InstrTarget) -> Self {
        Instr { pt, pos }
    }

    /// Creates a new Instr from the input string.
    /// Returns None on input error.
    pub fn from_str(instr_str: &str) -> Option<Self> {
        if instr_str.contains(" is at ") {
            let (pt_name, c) = instr_str.split_once(" is at ")?;

            Some(Instr::new(
                pt_name.to_string(),
                InstrTarget::At(Coord::from_str(c)?)
            ))
        }
        else if instr_str.contains(" from ") {
            let (pt_name, rest) = instr_str.split_once(" is ")?;
            let (offset, from_pt) = rest.split_once(" from ")?;

            Some(Instr::new(
                pt_name.to_string(),
                InstrTarget::Offset(
                    Coord::from_str(offset)?.to_offset(),
                    from_pt.to_string(),
                )
            ))
        }
        else if instr_str.contains(" is between ") {
            let (pt_name, rest) = instr_str.split_once(" is between ")?;
            let (pt1, pt2) = rest.split_once(" and ")?;

            Some(Instr::new(
                pt_name.to_string(),
                InstrTarget::Between(pt1.to_string(), pt2.to_string())
            ))
        }
        else {
            None
        }
    }
}

/// Represents all the instructions
pub struct Instructions {
    i: HashMap<PointName, InstrTarget>,
}

impl Instructions {
    pub fn new() -> Self {
        Instructions { i: HashMap::new() }
    }

    /// Fills the hash map from the string instructions
    pub fn from_str(&mut self, input: &str) {
        for line in input.lines() {
            if let Some(i) = Instr::from_str(line) {
                self.i.insert(i.pt, i.pos);
            }
            else {
                println!("Warning: error with input line: '{input}'");
            }
        }
    }

    /// Finds the coordinates of the requested point.
    /// Returns None if not found.
    pub fn find_coords(&self, pt_name: &str) -> Option<Coord> {
        let instr = self.i.get(pt_name)?;

        //TODO: to improve performance, it would be possible to make something to store calculated
        // points, so that no recursion is needed on the second time searching for them.
        // But the performance is acceptable like this (and it does not seems that points are reused
        // a lot).

        match instr {
            InstrTarget::At(pt) => Some(*pt),
            InstrTarget::Offset(offset, pt) => {
                let pt_coords = self.find_coords(pt)?;

                Some(pt_coords.from_offset(*offset))
            },
            InstrTarget::Between(pt1, pt2) => {
                let pt1_coords = self.find_coords(pt1)?;
                let pt2_coords = self.find_coords(pt2)?;

                Some(pt1_coords.mid_with(pt2_coords))
            },
        }
    }
}

pub fn sol(filename: &str) -> String {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    // let file = fs::File::open(filename).expect("File opening error");
    // let reader = BufReader::new(file);
    // for line in reader.lines() {}

    let mut instructions = Instructions::new();
    instructions.from_str(&file_content);

    instructions
        .find_coords("SHOVEL")
        .expect("Some point was not found!")
        .to_string()
}
