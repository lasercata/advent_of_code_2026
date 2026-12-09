use std::{collections::HashMap, fs};

use crate::common::{self, Coord, Instr, InstrTarget};

/// Represent the instructions in an augmented matrix (linear algebra)
/// such that
/// COEF * X = PARAM
struct AugMatrix {
    idx: HashMap<String, usize>, // {pt_name: idx}
    coef: Vec<Vec<i32>>, // Rectangular matrix containing the coefficients
    param: Vec<Coord>,
    nb_points: usize, // length of filled idx (number of points, number of columns)
    nb_instr: usize, // number of instructions (number of lines, length of param)
}

impl AugMatrix {
    fn new() -> Self {
        AugMatrix {
            idx: HashMap::new(),
            coef: Vec::new(),
            param: Vec::new(),
            nb_points: 0,
            nb_instr: 0
        }
    }

    /// Parses input to fill `self.idx`.
    fn fill_idx(&mut self, input: &str) {
        for line in input.lines() {
            if let Some(i) = Instr::from_str(line) {
                let (pt, pos) = i.move_out();

                if !self.idx.contains_key(&pt) {
                    self.idx.insert(pt, self.nb_points);
                    self.nb_points += 1;
                }

                match pos {
                    InstrTarget::Offset(_, pt1) => {
                        if !self.idx.contains_key(&pt1) {
                            self.idx.insert(pt1, self.nb_points);
                            self.nb_points += 1;
                        }
                    },
                    InstrTarget::Between(pt1, pt2) => {
                        if !self.idx.contains_key(&pt1) {
                            self.idx.insert(pt1, self.nb_points);
                            self.nb_points += 1;
                        }
                        if !self.idx.contains_key(&pt2) {
                            self.idx.insert(pt2, self.nb_points);
                            self.nb_points += 1;
                        }
                    },
                    _ => (),
                }
            }
            else {
                println!("Warning: error with input line: '{input}'");
            }
        }
    }

    /// Fills the matrix from input string.
    /// If fails somewhere, returns None. Else returns Some(()).
    fn fill_matrix(&mut self, input: &str) -> Option<()> {
        for line in input.lines() {
            if let Some(i) = Instr::from_str(line) {
                let (pt, pos) = i.move_out();
                let &idx = self.idx.get(&pt)?;

                match pos {
                    InstrTarget::At(c) => { // A = (x, y)
                        // For coef
                        let mut m_line = vec![0; self.nb_points];
                        m_line[idx] = 1;
                        self.coef.push(m_line);

                        // For param
                        self.param.push(c);

                        self.nb_instr += 1;
                    },
                    InstrTarget::Offset(offset, pt1) => { // A - B = (dx, dy)
                        // For coef
                        let mut m_line = vec![0; self.nb_points];

                        let &idx1 = self.idx.get(&pt1)?;
                        m_line[idx] = 1;
                        m_line[idx1] = -1;

                        self.coef.push(m_line);

                        // For param
                        self.param.push(Coord::new(0, 0).from_offset(offset));

                        self.nb_instr += 1;
                    },
                    InstrTarget::Between(pt1, pt2) => { // 2A - B - C = 0
                        // For coef
                        let mut m_line = vec![0; self.nb_points];

                        let &idx1 = self.idx.get(&pt1)?;
                        let &idx2 = self.idx.get(&pt2)?;

                        m_line[idx] = 2;
                        m_line[idx1] = -1;
                        m_line[idx2] = -1;

                        self.coef.push(m_line);

                        // For param
                        self.param.push(Coord::new(0, 0));

                        self.nb_instr += 1;
                    },
                }
            }
            else {
                println!("Warning: error with input line: '{input}'");
            }
        }

        Some(())
    }

    /// Parses the input string
    fn from_str(input: &str) -> Option<Self> {
        let mut am = AugMatrix::new();

        // 1. Count all points labels, and assign them an idx
        // (needed to find the number of points)
        am.fill_idx(input);

        // 2. Fill the matrix
        if am.fill_matrix(input) == None {
            println!("Error while filling the matrix.");
        }

        // println!("nb pt (cols): {}, nb instr (rows): {}", am.nb_points, am.nb_instr);
        // if let Some(x_rows) = am.find_pt_coef_idx("X") {
        //     println!("{:?}", x_rows);
        //     // println!("{:?}", am.coef[x_rows[0]]);
        // }

        Some(am)
    }

    /// Calculates the column of coefficients of index `idx`, and returns it.
    fn get_col_coef(&self, idx: usize) -> Vec<i32> {
        let mut col: Vec<i32> = Vec::new();

        for row in &self.coef {
            col.push(row[idx]);
        }

        col
    }

    /// Calculates where to find point `pt_name` in coef matrix.
    /// More precisely, it looks in the column corresponding to `pt_name`, and calculates the
    /// (line) indexes where it is not 0.
    fn find_pt_coef_idx(&self, pt_name: &str) -> Option<Vec<usize>> {
        let x_idx = self.idx.get(pt_name)?;
        let res = self
            .get_col_coef(*x_idx)
            .iter()
            .enumerate()
            .filter(|(_, v)| **v != 0)
            .map(|(idx, _)| idx)
            .collect::<Vec<usize>>();

        Some(res)
    }

    /// Applies linear combination of rows at `idx1` and `idx2`, and stores result in row at `idx1`.
    /// If row at `idx1` (resp. `idx2`) is L1 (resp. L2), then this does:
    ///     L1 <- aL1 + bL2
    /// It also simplifies the line (divides by the GCD).
    fn lin_combi(&mut self, a: i32, idx1: usize, b: i32, idx2: usize) {
        let c2_row = self.coef[idx2].clone();

        self.coef[idx1]
            .iter_mut()
            .enumerate()
            .for_each(|(i, c)| {
                *c = a * (*c) + b * c2_row[i]
            });

        // println!("({idx1} & {idx2}) {:?} * {} + {:?} * {}", self.param[idx1], a, self.param[idx2], b);
        self.param[idx1] = self.param[idx1] * a + self.param[idx2] * b;

        // Simplify the line with GCD
        self.simplify_row(idx1);
    }

    /// Simplifies the row at index `idx`.
    /// I.e divides by the GCD.
    fn simplify_row(&mut self, idx: usize) {
        let gcd_coef = self.coef[idx].iter().fold(0, |acc, &c| common::gcd_i32(acc, c));
        let gcd_param = self.param[idx].gcd();
        let gcd_glob = common::gcd_i32(gcd_coef, gcd_param);

        if gcd_glob <= 1 {
            return;
        }

        self.coef[idx]
            .iter_mut()
            .for_each(|c| *c = *c / gcd_glob);

        self.param[idx] /= gcd_glob;
    }

    /// Swaps lines of indexes `i` and `j`.
    fn swap_rows(&mut self, i: usize, j: usize) {
        self.coef.swap(i, j);
        self.param.swap(i, j);
    }

    /// Proceeds to Gauss elimination
    fn gauss_elim(&mut self) {
        let mut i_row: usize = 0;
        let mut i_col: usize = 0;
        let mut pivot_cols: Vec<usize> = Vec::new();

        // Forward phase
        while i_row < self.nb_instr && i_col < self.nb_points {
            // Find the pivot starting from current row (first elem in current column not null)
            let Some(i_row_pivot) = self.coef
                .iter()
                .enumerate()
                .skip(i_row)
                .find(|(_, row)| row[i_col] != 0)
                .map(|(i, _)| i)
                else {
                    i_col += 1;
                    continue;
                };

            // Make the row containing pivot at current row index
            self.swap_rows(i_row, i_row_pivot);

            let pivot = self.coef[i_row][i_col];

            // For all rows below pivot
            for i_row_2 in (i_row + 1)..self.nb_instr {
                let b = self.coef[i_row_2][i_col];
                if b != 0 {
                    self.lin_combi(pivot, i_row_2, -b, i_row);
                }
            }

            pivot_cols.push(i_col);
            i_row += 1;
            i_col += 1;
        }

        // Backward phase
        for i_row in (0..pivot_cols.len()).rev() {
            let i_col = pivot_cols[i_row]; // Column of pivot
            let pivot = self.coef[i_row][i_col];

            // Put 0s in the pivot column for all rows above
            for i in 0..i_row {
                let b = self.coef[i][i_col];

                if b != 0 {
                    self.lin_combi(pivot, i, -b, i_row);
                }
            }
        }
    }

    /// Finds the searched point. Uses gauss_elim.
    fn search(&mut self, pt_name: &str) -> Option<Coord> {
        // Solve the equation
        self.gauss_elim();

        // Find row with result
        let col_idx = *self.idx.get(pt_name)?;
        let row_idx = *self.find_pt_coef_idx(pt_name)?.get(0)?;

        // Calculate value (coef * X = coord  =>  X = coord/coef)
        let coef = self.coef[row_idx][col_idx];

        Some(self.param[row_idx] / coef)
    }
}

pub fn sol(filename: &str, pt_name: &str) -> String {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let mut am = AugMatrix::from_str(&file_content).expect("Error while parsing file");

    let Some(c) = am.search(pt_name) else {
        return "Not found!".to_string();
    };

    c.to_string()
}
