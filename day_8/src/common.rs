
/// Represent the input (password)
pub struct Pwd {
    seed: String,
    start: usize,
    len: usize,
}

impl Pwd {
    fn new(seed: String, start: usize, len: usize) -> Self {
        Pwd { seed, start, len }
    }

    /// Parses the input string into Self
    pub fn from_str(input: &str) -> Option<Self> {
        let mut seed: Option<String> = None;
        let mut start: Option<usize> = None;
        let mut len: Option<usize> = None;

        for line in input.trim().lines() {
            if line.starts_with("Seed: ") {
                let (_, s) = line.split_once(": ")?;
                seed = Some(s.to_string());
            }
            else if line.starts_with("Password start: ") {
                let (_, s) = line.split_once(": ")?;
                if let Ok(s) = s.parse() {
                    start = Some(s);
                }
            }
            else if line.starts_with("Password length: ") {
                let (_, s) = line.split_once(": ")?;
                if let Ok(s) = s.parse() {
                    len = Some(s);
                }
            }
        }

        Some(Pwd::new(seed?, start?, len?))
    }

    /// Calculates seed length.
    pub fn len(&self) -> usize {
        self.seed.len()
    }

    /// Returns `(start, len)`.
    pub fn get_params(&self) -> (usize, usize) {
        (self.start, self.len)
    }

    /// Creates a string from the indexes list `idx`.
    /// (in `idx`, indexes start from 0, and not from 1)
    pub fn make_word_from_idx(&self, idx: Vec<usize>) -> String {
        let mut s = "".to_string();
        let chars: Vec<char> = self.seed.chars().collect();

        for i in idx {
            s.push(chars[i]);
        }

        s
    }

    /// Finds the `n` letters that start from the `n`th letter in the string.
    /// Note: the `n`th letter in the string is at index `n - 1`.
    fn find_n_chars_at_n(&self, n: usize) -> &str {
        &self.seed[(n - 1)..(2 * n - 1)]
    }

    /// Makes a step in the generation algorithm.
    /// Uses `find_n_chars_at_n`, and copy the reverse of its result at the end of `self.seed`.
    /// (Note: first step is 1, not 0).
    fn make_step(&mut self, step: usize) {
        let to_add = self
            .find_n_chars_at_n(step)
            .chars()
            .rev()
            .collect::<String>();

        // println!("Step {step}; current string: {}, to_add: {}", self.seed, to_add);

        self.seed += &to_add;
    }

    /// Makes steps till the string is long enough.
    fn generate(&mut self) {
        let min_size = self.start + self.len;
        let mut step = 1;

        while self.seed.len() < min_size {
            self.make_step(step);
            step += 1;
        }
    }

    /// Generates the string and reads the password.
    pub fn read_password(&mut self) -> &str {
        self.generate();

        &self.seed[(self.start - 1)..(self.start - 1 + self.len)]
    }
}

#[cfg(test)]
mod test {
    use crate::common::Pwd;

    #[test]
    fn test_example() {
        let mut ex = Pwd::new("abcde".to_string(), 60, 8);

        assert_eq!(ex.read_password(), "dceacbed");
    }
}
