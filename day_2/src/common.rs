pub const PROG_CHARS: &'static str = "roygbv";

/// Simulates the robot and counts the distance made
pub fn run_prog(prog: &str) -> usize {
    let mut current_idx = 0;

    for c in prog.chars() {
        if c == '\n' {
            continue;
        }

        let current_idx_mod = current_idx % PROG_CHARS.len();
        let idx = PROG_CHARS.find(c).expect("Invalid program input");

        if current_idx_mod < idx {
            current_idx += idx - current_idx_mod;
        }
        else {
            current_idx += idx + PROG_CHARS.len() - current_idx_mod;
        }
    }

    current_idx
}

