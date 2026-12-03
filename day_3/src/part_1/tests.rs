use std::fs;
use super::*;

fn generic_square_test(expected_nb_squares: u32) {
    let dir_path = format!("data/examples/{}/", expected_nb_squares);

    for entry in fs::read_dir(dir_path)
        .expect("directory not found") {
        let path = entry
            .expect("Error while reading file entry")
            .path();

        if path.is_file() {
            let filename = path
                .to_str()
                .expect("Error while reading filename");

            println!("\nTesting file {}", filename);
            let nb_squares = sol(filename);

            assert_eq!(nb_squares, expected_nb_squares);
        }
    }
}

#[test]
fn one_square() {
    generic_square_test(1);
}

#[test]
fn two_squares() {
    generic_square_test(2);
}

#[test]
fn five_squares() {
    generic_square_test(5);
}

#[test]
fn thirty_squares() {
    generic_square_test(30);
}
