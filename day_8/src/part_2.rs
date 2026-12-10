use std::fs;

use crate::common;

// After a bit of maths:
//
// let s_n be the length of the generated work after step n.
// We have s_0 fixed (the length of the seed), and s_n = s_(n - 1) + n.
//
// We can therefore proove that forall n > 0,
//      s_n = s_0 + n(n + 1)/2
//
// We note r_n the 'inverse' function: r_n is the step at which we have a word of size n.
// We can proove that
//      r_n = sqrt(1 + 8(n - s_0))/2 - 1/2
// 
// (and that r_n is equivalent to sqrt(2n) when n -> inf).
//
// Before step k:
//      u = u_1 ... u_k ... u_(2k - 1) ... u_(s_(k - 1))
//
// At step k, we add the reverse of
//      u_k ... u_(2k - 1)
//
// After step k:
//      u = u_1 ... u_k ... u_(2k - 1) ... u_(s_(k - 1)) u_(2k - 1) ... u_k
//
// So
//      u[s_k] = u[k]
//      Forall i in [|1, k|], u[s_(k - 1) + i] = u[2k - i]
//
//
// Algo to get u[N]:
//
// let k = floor(r_(N - 1)) + 1 (min number of steps to get a word of length N).
//
// If s_k == N, then we have
//  u[N] = u[s_k] = u[k]
//
// Else,
// let i = N - s_(k - 1)   in [|1, k|]
//
// So
//      u[N] = u[s_(k - 1) + i] = u[2k - i]
// 
// And repeat while index is still too large.


/// Calculates `s_n` (with above notations)
fn s_n(n: usize, s0: usize) -> usize {
    s0 + n * (n + 1) / 2
}

/// Calculates `floor(r_n)` (with above notations)
fn r_n(n: usize, s0: usize) -> usize {
    (
        ((8. * ((n as f64) - (s0 as f64)) + 1.).sqrt() / 2.) - 1. / 2.
    ).floor() as usize
}

/// Applies the algorithm described above to reduce the index `n` below `max`.
/// /!\ Those indexes start from 1 (input, and output) /!\
fn reduce_index(n: usize, seed_len: usize, max: usize) -> usize {
    let mut n = n;

    while n >= max {
        let k = r_n(n - 1, seed_len) + 1;
        let s_k = s_n(k, seed_len);
        let s_k_minus_1 = s_n(k - 1, seed_len);

        // println!("n: {n}, k: {k}, s_k: {s_k}, s_(k - 1): {s_k_minus_1}");

        if s_k == n {
            n = k;
        }
        else if s_k_minus_1 == n {
            n = k - 1;
        }
        else {
            let i = n - s_k_minus_1;

            n = 2 * k - i;
        }
    }

    n
}

/// Return the indexes for the password, all smaller than `seed_len`.
/// Those indexes start from 0.
fn find_pwd_indexes(pwd_start: usize, pwd_len: usize, seed_len: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = Vec::new();

    for n in pwd_start..(pwd_start + pwd_len) {
        let i_from_1 = reduce_index(n, seed_len, seed_len);
        idx.push((i_from_1 + seed_len - 1) % seed_len);
    }

    idx
}

pub fn sol(filename: &str) -> String {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let Some(pwd) = common::Pwd::from_str(&file_content) else {
        return "Error while parsing file".to_string();
    };

    let incr: usize = 100000000000000;
    let (pwd_start, pwd_len) = pwd.get_params();
    let seed_len = pwd.len();

    // let n = reduce_index(65, seed_len, seed_len);
    // let n = reduce_index(incr + pwd_start, seed_len, seed_len);

    let idx = find_pwd_indexes(incr + pwd_start, pwd_len, seed_len);

    pwd.make_word_from_idx(idx)
}
