use std::ops::{Add, Div, DivAssign, Mul};

pub type PointName = String;
pub type CoordOffset = (i32, i32);

pub fn gcd_i32(mut a: i32, mut b: i32) -> i32 {
    a = a.abs();
    b = b.abs();

    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }

    a
}

/// Represents 2D coordinates
#[derive(Clone, Copy, Debug)]
pub struct Coord {
    x: i32,
    y: i32,
}

impl Coord {
    pub fn new(x: i32, y: i32) -> Self {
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
    pub fn mid_with(&self, other: Self) -> Self {
        Coord::new(
            (self.x + other.x) / 2,
            (self.y + other.y) / 2,
        )
    }

    /// Calculates new point from offset
    pub fn from_offset(&self, offset: CoordOffset) -> Self {
        Coord::new(
            self.x + offset.0,
            self.y + offset.1,
        )
    }

    /// Exports self to CoordOffset
    pub fn to_offset(&self) -> CoordOffset {
        (self.x, self.y)
    }

    /// Exports to string (format for answer)
    pub fn to_string(&self) -> String {
        format!("{},{}", self.x, self.y)
    }

    /// Calculates `gcd(x, y)`.
    pub fn gcd(&self) -> i32 {
        gcd_i32(self.x, self.y)
    }
}

impl Add for Coord {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Coord::new(self.x + rhs.x, self.y + rhs.y)
    }
}
impl Add<i32> for Coord {
    type Output = Self;

    fn add(self, rhs: i32) -> Self::Output {
        Coord::new(self.x + rhs, self.y + rhs)
    }
}
impl Mul<i32> for Coord {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self::Output {
        Coord::new(rhs * self.x, rhs * self.y)
    }
}
impl Div<i32> for Coord {
    type Output = Self;

    fn div(self, rhs: i32) -> Self::Output {
        Coord::new(self.x / rhs, self.y / rhs)
    }
}
impl DivAssign<i32> for Coord {
    fn div_assign(&mut self, rhs: i32) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

/// Represents the target of an instruction
pub enum InstrTarget {
    At(Coord),
    Offset(CoordOffset, PointName),
    Between(PointName, PointName),
}

/// Represents an instruction
pub struct Instr {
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

    pub fn move_out(self) -> (PointName, InstrTarget) {
        (self.pt, self.pos)
    }
}

