use std::collections::{HashMap, HashSet};

#[cfg(test)]
mod tests;

/// List of available instructions
pub type InstrList<'a> = HashSet<&'a str>;

/// Represents the fancy microwave
pub struct Microwave<'a> {
    available_instr: InstrList<'a>,
}

impl<'a> Microwave<'a> {
    pub fn new(available_instr: InstrList<'a>) -> Self {
        Microwave { available_instr }
    }

    /// Finds all the numbers that it is possible to generate from the `available_instr`, when using
    /// at most `max_instr` (if not None). When `max_instr` is None, the apply function used is the
    /// one for part2.
    fn find_all_possible_numbers(&self, max_instr: Option<usize>) -> HashSet<u32> {
        let mut possible_numbers: HashMap<u32, InstrSeq> = HashMap::new();
        possible_numbers.insert(0, InstrSeq::new());

        loop {  // While new numbers are found
            let mut to_add: Vec<(u32, InstrSeq)> = Vec::new();

            // Search for new numbers by trying to add an instruction to the already found numbers
            for (nb, instr_seq) in &possible_numbers {
                // Limit to `max_instr` if not None
                if max_instr.is_some_and(|i| instr_seq.len() >= i) {
                    continue;
                }

                // Test all instructions
                for instr_str in &self.available_instr {
                    let instr = Instr::new(instr_str).expect("Invalid instruction");
                    let potential_new_nb = match max_instr {
                        None => instr.apply_2(*nb),
                        Some(_) => instr.apply(*nb)
                    };

                    // If new number found, add it
                    if ! possible_numbers.contains_key(&potential_new_nb) {
                        let mut new_instr_seq = instr_seq.clone();
                        new_instr_seq.push(instr);

                        to_add.push((potential_new_nb, new_instr_seq));
                    }
                }
            }

            // If no new number found, exit
            if to_add.len() == 0 {
                break;
            }

            // Add newly found numbers to the possible numbers
            for (nb, instr_seq) in to_add {
                possible_numbers.insert(nb, instr_seq);
            }
        }

        possible_numbers.keys().cloned().collect()
    }

    /// Solution of the problem: finds all possible numbers with at most `max_instr` 'button
    /// presses', and sum them.
    pub fn get_sum_of_possible_numbers(&self, max_instr: Option<usize>) -> u32 {
        self.find_all_possible_numbers(max_instr).iter().sum()
    }
}

/// Represents an instruction
// struct Instr {
//     i: String,
// }
#[derive(Copy, Clone, Eq, Hash, PartialEq)]
enum Instr {
    Append(u32),        // [A]
    Mult(u32),          // [*A]
    Div(u32),           // [/A]
    Replace(u32, u32),  // [A->B]
    Octal,              // [oct]
    Backspace,          // [bksp]
}

impl Instr {
    fn new(i: &str) -> Result<Self, String> {
        // Instr { i }

        let inner = i
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("Invalid instruction: no bracket in token '{i}'"))?;

        if inner == "bksp" {
            Ok(Instr::Backspace)
        }
        else if inner == "oct" {
            Ok(Instr::Octal)
        }
        else if let Some(nb) = inner.strip_prefix('*') {
            Ok(Instr::Mult(nb.parse().map_err(|e| format!("{e}"))?))
        }
        else if let Some(nb) = inner.strip_prefix('/') {
            Ok(Instr::Div(nb.parse().map_err(|e| format!("{e}"))?))
        }
        else if let Some((a, b)) = inner.split_once("->") {
            let a = a.parse().map_err(|e| format!("{e}"))?;
            let b = b.parse().map_err(|e| format!("{e}"))?;
            Ok(Instr::Replace(a, b))
        }
        else {
            Ok(Instr::Append(inner.parse().map_err(|e| format!("{e}"))?))
        }
    }

    /// Applies the instruction to the given number
    fn apply(&self, n: u32) -> u32 {
        match self {
            Instr::Backspace => n / 10,
            Instr::Octal => format!("{:o}", n).parse().expect("Error with octal instr"),
            Instr::Append(k) => n * 10 + k,
            Instr::Mult(k) => n * k,
            Instr::Div(k) => n / k,
            Instr::Replace(a, b) =>
                n.to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("Error with replace instr"),
        }
    }

    /// Applies the instruction to the given number, with the 4 digits limit (part2): if the
    /// instruction would make the number grow more than 4 digits, it instead does nothing.
    fn apply_2(&self, n: u32) -> u32 {
        let potential_res = self.apply(n);

        if potential_res < 10_000 {  // 4 digits in base 10
            potential_res
        }
        else {
            n
        }
    }
}


/// Represents a sequence of instructions
struct InstrSeq {
    i: Vec<Instr>,
}

impl InstrSeq {
    fn new() -> Self {
        InstrSeq { i: Vec::new() }
    }

    fn len(&self) -> usize {
        self.i.len()
    }

    fn push(&mut self, instr: Instr) {
        self.i.push(instr);
    }

    /// Creates a new `InstrSeq` by deep-copying the contents of an existing `InstrSeq`.
    fn clone(&self) -> Self {
        InstrSeq { i: self.i.clone() }
    }

    // /// Runs the instructions sequence and return the result
    // fn apply(&self) -> u32 {
    //     let mut res = 0;
    //
    //     for instr in &self.i {
    //         res = instr.apply(res);
    //     }
    //
    //     res
    // }
}
