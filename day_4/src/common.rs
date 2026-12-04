use std::collections::HashSet;

/// Represent a barecode (as given)
pub struct Barecode {
    b: Vec<char>,
}

impl Barecode {
    pub fn new(line: &str) -> Self {
        Barecode { b: line.chars().collect() }
    }

    /// Counts the number of different colors (letters), ignoring '?'.
    fn count_different_colors(&self) -> usize {
        let mut count = 0;

        let mut seen: HashSet<char> = HashSet::new();

        for c in &self.b {
            if *c != '?' && !seen.contains(c) {
                seen.insert(*c);
                count += 1;
            }
        }

        count
    }

    /// Calculates the minimum number of required instructions to make the barecode with the printer
    /// (solution for part 1)
    pub fn calc_min_instructions(&self) -> usize {
        let nb_colors = self.count_different_colors();

        // If there is 0 or 1 color only (e.g ??? or ??b???), then the barecode can be generated
        // with one instruction only.
        if nb_colors == 0 || nb_colors == 1 {
            return 1;
        }

        // At least one instruction per color is needed.
        for instr_count in nb_colors .. self.b.len() {
            let w = Window::new(&self.b, instr_count);

            if w.is_enough() {
                return instr_count;
            }
        }

        // If no window works, all colors have to be given
        self.b.len()
    }
}

/// Represent the instructions to repeat (used to check if it could work)
struct Window<'a> {
    // b: &'a Barecode,
    b: &'a Vec<char>,
    size: usize,
}

impl<'a> Window<'a> {
    fn new(b: &'a Vec<char>, size: usize) -> Self {
        Window { b, size }
    }

    /// Checks if the window `test_win` could fit at window index `win_idx`, and, if applicable,
    /// sets the '?' in the test window to the values found in the barecode.
    fn do_win_idx_fit(&self, test_win: &mut Vec<char>, win_idx: usize) -> bool {
        let b_min = win_idx * self.size;
        let b_max = ((win_idx + 1) * self.size).min(self.b.len());
        let barecode_win = &self.b[b_min .. b_max];

        // println!("b_min: {}, b_max: {}, len: {}", b_min, b_max, self.b.len());
        // println!("{:?}", barecode_win);

        // Check char by char
        for k in 0 .. (b_max - b_min) {
            if test_win[k] == '?' {  // Set the '?' char in test_win to the one from barecode
                test_win[k] = barecode_win[k];
            }

            if barecode_win[k] != '?' && test_win[k] != barecode_win[k] {
                return false;
            }
        }

        true
    }

    /// Checks if `self.size` is enough instructions to generate the barecode
    fn is_enough(&self) -> bool {
        // Copy the window (to be able to set '?' to values without changing the reference)
        let mut test_win = Vec::from(&self.b[..self.size]);

        // Number of window overlap over the whole barecode (including the very first one, and
        // including the very last one, even if not complete).
        let nb_checks = if self.b.len() % self.size == 0 {
            self.b.len() / self.size
        }
        else {
            1 + self.b.len() / self.size
        };

        // Check if window fits for all indexes
        for win_idx in 1..nb_checks {
            if !self.do_win_idx_fit(&mut test_win, win_idx) {
                return false;
            }
        }

        true
    }
}
